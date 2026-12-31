// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Connectors page: a connector is switched and moved, and that is kept.

use edm_desktop_base::options::Tab;
use serde_json::json;

use super::ok;
use crate::harness::world::world;
use crate::harness::{settings_file, Harness};
use crate::options::Options;

fn open(h: &mut Harness) {
    h.update(|view, cx| view.open_options_at(Tab::Connectors, cx));
    h.until("Options", |h| h.dialog_open("Options"));
    h.until_shown("BitTorrent");
    // Under EDM's own two: on Windows below the window's edge.
    h.reveal("First site");
}

/// Which connector gets a magnet link.
fn taker(h: &mut Harness) -> Option<String> {
    let queue = h.view(|view| view.backend.queue.clone());
    queue.connectors().and_then(|all| all.route("magnet:?xt=1"))
}

/// The home with `connectors` in it, each a folder's name and a manifest, all switched on, and
/// EDM's own BitTorrent off, which would take their magnet links; it is as it was once this is
/// dropped.
struct Own(std::path::PathBuf);

impl Own {
    fn new(h: &mut Harness, connectors: &[(&str, serde_json::Value)]) -> Self {
        let own = Self(edm_shell::settings::home());
        let mut on = serde_json::Map::new();
        on.insert("edm.torrent".into(), json!({"enabled": false}));
        for (id, manifest) in connectors {
            let folder = own.0.join("connectors").join(id);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("a.py"), "").unwrap();
            std::fs::write(folder.join("manifest.json"), manifest.to_string()).unwrap();
            on.insert((*id).into(), json!({"enabled": true}));
        }
        let on = json!({"connectors": on}).to_string();
        std::fs::write(own.choices(), on).unwrap();
        let started = h.view(|view| {
            edm_shell::connectors::start(&view.backend.settings(), &view.backend.queue)
        });
        assert_eq!(started, None);
        own
    }

    fn choices(&self) -> std::path::PathBuf {
        self.0.join("connectors.json")
    }

    fn kept(&self) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(self.choices()).unwrap()).unwrap()
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.join("connectors"));
        let _ = std::fs::remove_file(self.choices());
    }
}

fn site(name: &str, settings: serde_json::Value) -> serde_json::Value {
    json!({"name": name, "entrypoint": "a.py", "matchers": {"schemes": ["magnet"]},
           "settings_schema": settings})
}

/// Whoever opens Options finds the page, with nothing set in EDM's environment.
#[test]
fn the_page_is_in_the_list() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    super::open_options(&mut h);
    super::tab(&mut h, "Connectors");
    h.until_shown("Video pages");
    h.until_shown("BitTorrent");
    assert!(!h.shows("Remove…"), "it comes with EDM");
    h.reveal("Add from a folder…");
    ok(&mut h);
}

#[test]
fn one_is_switched_off_and_stays_off() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let first = site("First site", json!([]));
    let second = site("Second site", json!([]));
    let own = Own::new(&mut h, &[("a.first", first), ("b.second", second)]);
    assert_eq!(taker(&mut h).as_deref(), Some("a.first"));

    open(&mut h);
    // The last one drawn, the second's: on Linux it begins below the window's edge.
    h.reveal("Second site");
    h.click("Move up");
    h.until("the second to be asked first", |h| {
        taker(h).as_deref() == Some("b.second")
    });
    h.reveal("Second site");
    h.click("Second site");
    h.until("the second to be off", |h| {
        taker(h).as_deref() == Some("a.first")
    });
    h.until_shown("1 · Added by you · Off · magnet links");
    ok(&mut h);

    open(&mut h);
    h.until_shown("1 · Added by you · Off · magnet links");
    ok(&mut h);
    let kept = own.kept();
    assert_eq!(kept["connectors"]["b.second"]["enabled"], false);
    assert_eq!(
        kept["order"],
        json!(["edm.torrent", "edm.video", "b.second", "a.first"])
    );
}

/// Two changes whose answers are both there before the window turns to either: the page shows
/// what the second left, not the first's older list over it.
#[test]
fn of_two_changes_close_together_the_last_is_shown() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let _own = Own::new(&mut h, &[("a.first", site("First site", json!([])))]);
    open(&mut h);
    h.until_shown("1 · Added by you · Active · magnet links");
    let change = |o: &mut Options,
                  on: bool,
                  wait: Option<std::sync::mpsc::Receiver<()>>,
                  cx: &mut gpui::Context<Options>| {
        let alter = move |all: &mut edm_shell::connectors::Choices| {
            if let Some(wait) = wait {
                let _ = wait.recv();
            }
            all.connectors.get_mut("a.first").unwrap().enabled = on;
        };
        o.change_connectors(Some(Box::new(alter)), cx);
    };
    let (go, wait) = std::sync::mpsc::channel();
    h.dialog(move |o: &mut Options, _, cx| change(o, true, Some(wait), cx));
    let backend = h.view(|view| view.backend.clone());
    let runtime = world.runtime.handle().clone();
    h.dialog(move |o: &mut Options, _, cx| {
        change(o, false, None, cx);
        // Once the second is asked for, and before the window goes on: both are answered.
        cx.defer(move |_| {
            go.send(()).unwrap();
            runtime.block_on(backend.later(|_| ()));
        });
    });
    h.until_shown("1 · Added by you · Off · magnet links");
    ok(&mut h);
}

#[test]
fn each_kind_of_setting_is_drawn_and_saved() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let settings = json!([
        {"key": "wait", "type": "bool", "label": "Wait for it", "default": false},
        {"key": "nick", "type": "string", "label": "Nickname", "default": "me"},
        {"key": "many", "type": "int", "label": "How many", "min": 1, "max": 9, "default": 2},
        {"key": "size", "type": "select", "label": "Which size", "default": "s",
         "description": "The smaller is faster.",
         "options": [{"value": "s", "label": "Small"}, {"value": "l", "label": "Large"}]}
    ]);
    let own = Own::new(&mut h, &[("a.first", site("First site", settings))]);
    open(&mut h);
    h.click("Configure");
    h.until_shown("Wait for it");
    for words in ["me", "2", "Small", "The smaller is faster."] {
        h.reveal(words);
    }

    h.reveal("Wait for it");
    h.click("Wait for it");
    h.fill("Nickname", "you");
    h.fill("How many", "12");
    h.until_shown("From 1 to 9");
    h.dialog(|o: &mut Options, _, cx| {
        let (field, item, index) = ("connector", 3, 1);
        crate::options::pages::pick(o, &crate::widgets::popup::Pick { field, item, index });
        cx.notify();
    });
    h.until_shown("Large");
    h.reveal("Save");
    h.click("Save");
    let kept = |own: &Own| own.kept()["connectors"]["a.first"]["settings"].clone();
    let fits = json!({"wait": true, "nick": "you", "size": "l"});
    h.until("what fits to be saved", |_| kept(&own) == fits);
    // What does not fit is still there to put right.
    h.fill("How many", "8");
    h.reveal("Save");
    h.click("Save");
    h.until("the number to be saved", |_| kept(&own)["many"] == 8);
    h.until("the form to close", |h| !h.shows_part("Nickname"));
    ok(&mut h);
}

#[test]
fn a_saved_secret_is_not_shown() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let settings = json!([{"key": "api_key", "type": "secret", "label": "Its key"}]);
    let own = Own::new(&mut h, &[("a.first", site("First site", settings))]);
    open(&mut h);
    h.click("Configure");
    h.until_shown("Its key");
    h.fill("Its key", "xyzzy-7");
    assert!(!h.shows_part("xyzzy"));
    h.reveal("Save");
    h.click("Save");
    // A test has no store for passwords: it is said, and the key is not in the file.
    h.until("the refusal", |h| h.shows_part("\"Its key\" was not saved"));
    assert!(!own.kept().to_string().contains("xyzzy"));

    // One that is kept: its box is empty and says so, and saving leaves it alone.
    h.click("Configure");
    h.until_shown("Its key");
    h.dialog(|o: &mut Options, window, cx| {
        o.secret_is_kept("api_key");
        let field = o.field("connector.api_key", |_| String::new(), true, window, cx);
        assert_eq!(field.read(cx).value(), "");
        assert_eq!(o.connector_hint("connector.api_key"), Some("Saved"));
    });
    ok(&mut h);
}

#[test]
fn cookies_go_only_where_a_person_allowed_them() {
    given_only_when_allowed(
        "cookies",
        "Give First site my sign-in to the site of each link it takes",
        "The program can then act as you on that site.",
    );
}

#[test]
fn finished_downloads_are_told_only_where_a_person_allowed_it() {
    given_only_when_allowed(
        "finished",
        "Tell First site about each finished download",
        "The program is given its name, place, size and link.",
    );
}

/// What a manifest `wants` starts off, and only a person's own click under Configure allows it.
fn given_only_when_allowed(want: &str, label: &str, hint: &str) {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let mut wants = site("First site", json!([]));
    wants["wants"] = json!([want]);
    let own = Own::new(&mut h, &[("a.first", wants)]);
    let allowed = |own: &Own| own.kept()["connectors"]["a.first"][want] == true;
    open(&mut h);
    h.click("Configure");
    h.reveal(hint);
    assert!(!h.shows_part("Save"), "it has nothing else to set");

    h.click(label);
    h.until("refused", |h| h.shows_part("Not switched on: a script"));
    assert!(!allowed(&own), "a script does not allow it");
    h.view(|view| view.port.scripted = Default::default());
    h.person_click(label, 1);
    h.until("allowed", |_| allowed(&own));
    // Again until the page shows the yes; a script's click cannot give it back.
    h.until("taken back", |h| {
        h.click(label);
        !allowed(&own)
    });
    ok(&mut h);
}

#[test]
fn a_new_one_starts_off() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let own = Own::new(&mut h, &[("a.first", site("First site", json!([])))]);
    open(&mut h);
    let from = own.0.join("downloaded");
    std::fs::create_dir_all(&from).unwrap();
    std::fs::write(from.join("a.py"), "").unwrap();
    let mut manifest = site("Second site", json!([]));
    manifest["id"] = json!("b.second");
    std::fs::write(from.join("manifest.json"), manifest.to_string()).unwrap();

    let add = from.clone();
    h.dialog(move |o: &mut Options, _, cx| o.add_connector(add, cx));
    h.until("the new one", |h| {
        h.dialog(|o: &mut Options, _, _| o.connectors.as_ref().is_some_and(|all| all.len() == 4))
    });
    h.reveal("Second site");
    assert!(own.kept()["connectors"]["b.second"].is_null(), "it is off");
    std::fs::remove_dir_all(&from).unwrap();

    // The one that is on goes, so that the new one alone could take the link.
    h.click("First site");
    h.until("off", |h| taker(h).is_none());
    h.reveal("Second site");
    h.click("Second site");
    h.until("asked", |h| {
        h.shows_part("This program runs with your rights.")
    });
    assert_eq!(taker(&mut h), None, "asked first");
    h.click("Cancel");
    h.click("Second site");
    h.until("asked", |h| {
        h.shows_part("This program runs with your rights.")
    });
    h.click("Switch on");
    h.until("refused", |h| h.shows_part("Not switched on: a script"));
    assert_eq!(taker(&mut h), None, "a script does not switch it on");
    h.click("Second site");
    h.until("asked", |h| {
        h.shows_part("This program runs with your rights.")
    });
    h.view(|view| view.port.scripted = Default::default());
    h.person_click("Switch on", 1);
    h.until("on", |h| taker(h).as_deref() == Some("b.second"));

    h.click("Remove…");
    h.until("asked", |h| h.shows_part("Its folder is deleted"));
    assert!(own.0.join("connectors/b.second").is_dir(), "asked first");
    h.click("Remove");
    h.until("gone", |h| !h.shows_part("Second site"));
    assert_eq!(taker(&mut h), None);
    assert!(!own.0.join("connectors/b.second").exists());
    assert!(own.kept()["connectors"]["b.second"].is_null());
}

#[test]
fn one_is_begun_with_a_name_and_a_site() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let own = Own::new(&mut h, &[("a.first", site("First site", json!([])))]);
    open(&mut h);
    h.reveal("New connector…");
    h.click("New connector…");
    h.fill("Name", "Holiday films");
    h.fill("Site", "two words");
    h.click("Create");
    h.until("refused", |h| h.shows_part("Not created: "));
    h.fill("Site", "https://www.films.example/new");
    h.click("Create");
    h.until("made", |h| !h.shows_part("Create"));
    h.until_shown("Holiday films");
    assert!(!h.shows_part("Not created: "));
    let folder = own.0.join("connectors").join("my.holiday-films");
    let opened = h.fake.opened.lock().unwrap().clone();
    assert_eq!(opened, [folder.to_string_lossy()]);
    assert!(folder.join("connector.py").is_file());
    assert!(
        own.kept()["connectors"]["my.holiday-films"].is_null(),
        "off"
    );
}

/// The connector test.stand-in, which answers, under the first one.
fn with_stand_in(h: &mut Harness) -> (Own, std::path::PathBuf) {
    let file = format!("a{}", std::env::consts::EXE_SUFFIX);
    let manifest = json!({"name": "Stand-in", "entrypoint": file, "stays": true,
                          "matchers": {"domains": ["a.example"]}});
    let folder = edm_shell::settings::home().join("connectors/test.stand-in");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(edm_test_support::connector_stand_in(), folder.join(file)).unwrap();
    let first = site("First site", json!([]));
    let own = Own::new(h, &[("a.first", first), ("test.stand-in", manifest)]);
    (own, folder)
}

#[test]
fn trying_downloads_nothing() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let _own = with_stand_in(&mut h);
    open(&mut h);
    h.reveal("Stand-in");
    h.click("Stand-in");
    h.until_shown("1 · Added by you · Off · a.example");
    h.click("Try it…");
    h.until("asked", |h| {
        h.shows_part("This program runs with your rights.")
    });
    h.click("Go on");
    h.until("refused", |h| h.shows_part("Not tried: a script"));
    h.click("Try it…");
    h.until_shown("Go on");
    h.view(|view| view.port.scripted = Default::default());
    h.person_click("Go on", 1);
    h.until_shown("Address");
    h.fill("Address", "http://a.example/chatty");
    h.click("Try it");
    h.until_shown("It answered:");
    assert!(h.shows_part("Its log ends with:"));
    assert!(!h.shows_part("Its manifest does not take"));
    h.fill("Address", "http://b.example/end");
    h.click("Try it");
    h.until("said", |h| {
        h.shows_part("Its manifest does not take this link")
    });
    h.until("why", |h| h.shows_part("Stand-in stopped"));
    assert!(h.rows().is_empty(), "a row was added");
    assert!(
        h.shows_part("1 · Added by you · Off · a.example"),
        "still off"
    );
}

#[test]
fn a_bad_manifest_names_its_field() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let (_own, folder) = with_stand_in(&mut h);
    open(&mut h);
    h.reveal("Stand-in");
    h.click("Try it…");
    h.until_shown("Address");
    h.fill("Address", "http://a.example/1");
    let bad = json!({"name": "Stand-in", "entrypoint": "a", "matchers": {"domains": 5}});
    std::fs::write(folder.join("manifest.json"), bad.to_string()).unwrap();
    h.click("Try it");
    h.until("named", |h| h.shows_part("\"matchers\": write lists"));
    assert!(h.rows().is_empty());
}

/// Add URL says which connector takes an address and offers its choices, having asked it once,
/// after the typing; the one picked is the download's.
#[test]
fn a_connectors_choices_are_offered() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let _own = with_stand_in(&mut h);
    h.click("Add URL");
    h.until_shown("Address");
    h.type_text("http://a.example/pick");
    h.until_shown("The Stand-in connector takes this link");
    h.until_shown("Small");
    h.click("Large, ask 1");
    h.click("Download");
    h.until("added as picked", |h| {
        let picked = |row: &edm_core::Entry| row.quality.as_deref() == Some("large");
        h.rows().iter().any(picked)
    });
}

/// The settings only videos or torrents have stand under their connector alone, and Configure
/// opens and closes them.
#[test]
fn a_connectors_own_settings_stand_under_it() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let _own = Own::new(&mut h, &[]);
    let of = [
        (0, "Video quality", Tab::Downloads),
        (1, "Keep sharing a finished torrent", Tab::Advanced),
    ];
    h.update(|view, cx| view.open_options_at(Tab::Connectors, cx));
    h.until("Options", |h| h.dialog_open("Options"));
    h.until_shown("BitTorrent");
    let configure = |h: &mut Harness, nth: usize| {
        h.call("ui.click", json!({"text": "Configure", "nth": nth}))
            .unwrap();
    };
    for (nth, words, was) in of {
        assert!(!h.shows(words), "{words} before Configure");
        configure(&mut h, nth);
        h.until("its settings", |h| {
            h.dialog(|o: &mut Options, _, _| o.form.is_some())
        });
        if nth == 0 {
            // The first of them: brought on screen by Configure itself, however low it stood.
            h.until_shown(words);
        }
        h.reveal(words);
        h.dialog(|o: &mut Options, _, cx| o.show(was, cx));
        h.until("the other page", |h| !h.shows("Configure"));
        assert!(!h.shows(words), "{words} on its old page");
        h.dialog(|o: &mut Options, _, cx| o.show(Tab::Connectors, cx));
        h.until_shown("BitTorrent");
        if nth == 0 {
            configure(&mut h, nth);
            h.until("its settings closed", |h| !h.shows(words));
        }
    }
}
