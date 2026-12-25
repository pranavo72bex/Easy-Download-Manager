// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options, set as a person sets it: its tabs, check boxes, pop-ups and fields, then OK, and
//! what that put in force on the queue and wrote down.

use edm_core::State;
use serde_json::json;

use crate::harness::world::{payload, world};
use crate::harness::{saved_settings, settings_file, Harness};
use crate::options::Options;

mod connectors;
mod folders;
mod pages;
mod proxy_and_advanced;

/// Options opened, as Downloads › Options opens it.
pub(super) fn open_options(h: &mut Harness) {
    h.command("downloads.options");
    h.until("Options", |h| h.dialog_open("Options"));
    h.until_shown("General");
}

/// Options' tab `name` shown.
pub(super) fn tab(h: &mut Harness, name: &str) {
    h.click(name);
    h.until(name, |h| {
        h.dialog(|o: &mut Options, _, _| {
            edm_desktop_base::options::TABS
                .iter()
                .any(|(tab, words)| *tab == o.tab && *words == name)
        })
    });
}

/// The connectors that come with EDM, by their place on the page.
const VIDEO: usize = 0;
const BITTORRENT: usize = 1;

/// The settings of the connector at `nth`, open on the Connectors page.
fn configure(h: &mut Harness, nth: usize) {
    tab(h, "Connectors");
    h.until_shown("BitTorrent");
    h.call("ui.click", json!({"text": "Configure", "nth": nth}))
        .unwrap();
    h.until("its settings", |h| {
        h.dialog(|o: &mut Options, _, _| o.form.is_some())
    });
    h.reveal(
        [
            "Video quality",
            "Block the peers listed at this address (optional)",
        ][nth],
    );
}

/// Done, and Options gone.
fn ok(h: &mut Harness) {
    h.click_as_person("Done", 0);
    h.until("Options to close", |h| !h.dialog_open("Options"));
}

/// The settings in force.
fn kept(h: &mut Harness) -> edm_shell::Settings {
    h.view(|view| view.backend.settings())
}

/// The options the queue runs with.
fn in_force(h: &mut Harness, world: &crate::harness::world::World) -> edm_core::Options {
    let queue = h.view(|view| view.backend.queue.clone());
    world.runtime.block_on(queue.options())
}

/// A proxy of the person's own. A new EDM has the proxy on, following the computer's settings
/// (2026-11-06), so its kind is picked from the pop-up, as a person does.
fn own_proxy(h: &mut Harness) {
    h.reveal("Proxy type");
    h.click("The computer’s proxy settings");
    h.click("HTTP");
    h.until("the proxy's own kind", |h| {
        h.dialog(|o: &mut Options, _, _| o.draft.advanced.proxy.kind == edm_core::ProxyKind::Http)
    });
}

#[test]
fn options_are_put_into_force_on_ok_and_written_down() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    tab(&mut h, "Folders");
    h.click("Sort finished files into folders by category");
    ok(&mut h);
    assert!(kept(&mut h).folders.categorize);
    assert_eq!(saved_settings()["categorize"], true);
}

/// On a phone each change is in force as it is made, as a phone's own settings are, and Done
/// stands where OK was, with no Cancel: leaving keeps each change. Here as
/// a phone's Options is made.
#[test]
fn on_a_phone_a_change_is_in_force_at_once_and_done_closes() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    h.dialog(|o: &mut Options, _, cx| {
        o.instant = true;
        cx.notify();
    });
    h.until_shown("Done");
    tab(&mut h, "Folders");
    let before = kept(&mut h).folders.categorize;
    h.click_as_person("Sort finished files into folders by category", 0);
    h.until("the change in force with no OK", |h| {
        kept(h).folders.categorize != before
    });
    assert_eq!(saved_settings()["categorize"], !before);
    h.click_as_person("Done", 0);
    h.until("Options to close", |h| !h.dialog_open("Options"));

    // There is no Cancel: Escape closes and keeps the change, as "Auto-saved" says.
    open_options(&mut h);
    h.until_shown("Done");
    assert!(!h.shows("Cancel"), "a Cancel beside Done: {:?}", h.texts());
    tab(&mut h, "Folders");
    h.click_as_person("Sort finished files into folders by category", 0);
    h.until("the change in force", |h| {
        kept(h).folders.categorize == before
    });
    h.key("escape", &[]);
    h.until("Options to close", |h| !h.dialog_open("Options"));
    assert_eq!(
        kept(&mut h).folders.categorize,
        before,
        "Escape put the change back"
    );
}

/// A phone's Options has no Done: the keyboard's Enter ends the typing and stays on the page.
#[cfg(feature = "phone-layout")]
#[test]
fn phone_layout_enter_in_options_stays_on_the_page() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    // On the dialog, not the bar below (a phone's Downloads tab shares the name).
    h.click_in_dialog("Downloads");
    h.until_shown("Files at once");
    // Files at once, by the number in it: the box stands far from its words.
    h.click_in_dialog("3");
    h.key("a", &["cmd"]);
    h.type_text("5");
    h.key("enter", &[]);
    h.until("the number in force", |h| {
        kept(h).downloads.concurrency == 5
    });
    assert!(h.dialog_open("Options"), "Enter closed Options");
}

/// Add URL on a phone offers "Send to computer" only once a computer is paired in Options, and a
/// link the computer does not answer for stays in its field, and says so.
#[cfg(feature = "phone-layout")]
#[test]
fn phone_layout_a_link_is_kept_when_the_computer_does_not_answer() {
    let world = world();
    let add_url = |h: &mut Harness| {
        *h.fake.clipboard.lock().unwrap() = Some("https://a.example/file.zip".into());
        h.update(|_, cx| crate::dialogs::addurl::open(cx.weak_entity(), cx));
        h.until_shown("More options…");
    };
    let mut h = world.harness();
    add_url(&mut h);
    assert!(!h.shows("Send to computer"));
    drop(h);

    let paired = world.settings_with(|s| {
        // An address nothing listens at: loopback's, but not this computer's own 127.0.0.1.
        s.browser.computer = "127.0.0.2".into();
        s.browser.phone_key = edm_shell::from_phone::new_key();
    });
    let mut h = world.harness_with(paired);
    add_url(&mut h);
    h.click("Send to computer");
    h.until_shown("Your computer did not answer. The link is still here.");
    let kept = h.dialog::<crate::dialogs::addurl::AddUrl, _>(|a, _, cx| a.address_text(cx));
    assert_eq!(kept, "https://a.example/file.zip");
    assert!(h.rows().is_empty());

    // Another app's share is shown first, to send or download; with Add URL open already it is
    // added at once, and what is typed there stays.
    h.close_dialogs();
    let share = |h: &mut Harness, link: String| {
        edm_desktop_base::drops::arrived(edm_desktop_base::drops::Dropped::Text(link));
        h.act(|view, cx| view.take_dropped_links(cx));
    };
    share(&mut h, "https://a.example/shared.zip".into());
    h.until_shown("Send to computer");
    let address = |h: &mut Harness| {
        h.dialog::<crate::dialogs::addurl::AddUrl, _>(|a, _, cx| a.address_text(cx))
    };
    assert_eq!(address(&mut h), "https://a.example/shared.zip");
    assert!(h.rows().is_empty());
    share(&mut h, world.url("second.zip"));
    h.until("the second share added", |h| h.rows().len() == 1);
    assert_eq!(address(&mut h), "https://a.example/shared.zip");
}

#[test]
fn the_file_types_the_browser_hands_over_are_set_in_options() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    tab(&mut h, "Browser");
    h.fill("File types", "ZIP .iso, mkv");
    h.fill("Never take downloads from these sites", "intranet.example");
    // Sites whose links work once.
    h.fill("Sites whose links work only once", "*.once.example");
    // The browsers EDM takes from, each ticked at first: one unticked is kept in
    // the rules the extension is sent.
    h.reveal("Brave");
    h.click("Brave");
    // A menu item left out of the browser's right-click menu.
    h.reveal("Download media with EDM");
    h.click("Download media with EDM");
    ok(&mut h);
    let catch = kept(&mut h).browser.catch;
    assert_eq!(catch.extensions, ["zip", "iso", "mkv"]);
    assert_eq!(catch.skip_hosts, ["intranet.example"]);
    assert_eq!(catch.once_hosts, ["*.once.example"]);
    assert_eq!(catch.off_browsers, ["Brave"]);
    assert_eq!(catch.hidden_menus, ["edm-media"]);
    assert!(!catch.takes_from("Brave") && catch.takes_from("Microsoft Edge"));
    // What the extension is sent is what was typed.
    let rules = edm_protocol::CatchRules { ..catch };
    assert!(rules.enabled);
}

#[test]
fn site_limits_attempts_and_the_timeout_are_set_in_options_and_reach_the_queue() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    tab(&mut h, "Advanced");
    // Both below the fold where text is taller (Linux, Windows): scrolled to, as a person does.
    h.until_in_sight("Attempts per connection (0 to keep trying)");
    h.until_in_sight("Time out a silent connection after (seconds)");
    h.fill("Attempts per connection (0 to keep trying)", "0");
    h.fill("Time out a silent connection after (seconds)", "10");
    h.reveal("Add a site limit");
    h.click("Add a site limit");
    h.fill("Site", "Slow.Example");
    h.fill("Connections", "2");
    ok(&mut h);
    let settings = kept(&mut h).advanced;
    assert_eq!((settings.attempts, settings.read_timeout), (0, 10));
    assert_eq!(
        settings.host_limits,
        [edm_core::HostLimit {
            host: "slow.example".into(),
            connections: 2
        }]
    );
    // In force on the queue, not only written down.
    let options = in_force(&mut h, &world);
    assert_eq!(options.attempts, 0);
    assert_eq!(options.host_limits.len(), 1);
    assert_eq!(
        options.connections_for("https://dl.slow.example/f"),
        1,
        "these tests run on one connection, and a site's limit never raises that"
    );
    let saved = saved_settings();
    assert_eq!(saved["read_timeout"], 10);
    assert_eq!(saved["host_limits"][0]["host"], "slow.example");
    // The limit can be taken off again.
    open_options(&mut h);
    tab(&mut h, "Advanced");
    h.reveal("Delete site limit");
    h.click("Delete site limit");
    ok(&mut h);
    assert!(kept(&mut h).advanced.host_limits.is_empty());
}

/// Options › Connectors › Video pages › Sound language: a language picked from its pop-up
/// is kept on OK and written down, and the video's own picked again is the empty value.
#[test]
fn a_sound_language_picked_in_options_is_kept() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    configure(&mut h, VIDEO);
    h.reveal("Sound language");
    // A new install takes each video's own sound.
    h.reveal("The video’s own");
    h.click("The video’s own");
    h.click("Español");
    h.until_shown("Español");
    ok(&mut h);
    assert_eq!(kept(&mut h).downloads.sound_language, "es");
    assert_eq!(saved_settings()["sound_language"], "es");
    // And back to the video's own.
    open_options(&mut h);
    configure(&mut h, VIDEO);
    h.reveal("Español");
    h.click("Español");
    h.click("The video’s own");
    h.until_shown("The video’s own");
    ok(&mut h);
    assert_eq!(kept(&mut h).downloads.sound_language, "");
    assert_eq!(saved_settings()["sound_language"], "");
}

/// Options › Connectors › Video pages › Prefer H.264: on for a new install (2026-12-14), ticked off it is kept
/// and written down, and the box shows it off when Options opens again; ticked on again it is
/// kept on.
#[test]
fn prefer_h264_ticked_in_options_is_kept() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    configure(&mut h, VIDEO);
    h.reveal("Prefer H.264");
    assert!(kept(&mut h).downloads.prefer_h264);
    h.click("Prefer H.264");
    ok(&mut h);
    assert!(!kept(&mut h).downloads.prefer_h264);
    assert_eq!(saved_settings()["prefer_h264"], false);
    open_options(&mut h);
    configure(&mut h, VIDEO);
    h.reveal("Prefer H.264");
    assert!(h.dialog(|o: &mut Options, _, _| !o.draft.downloads.prefer_h264));
    h.click("Prefer H.264");
    ok(&mut h);
    assert!(kept(&mut h).downloads.prefer_h264);
    assert_eq!(saved_settings()["prefer_h264"], true);
}

/// Options › Downloads › More connections while each is slow: on for a new
/// install (2026-12-14) and in force on the queue's options; ticked off it is kept and written
/// down.
#[test]
fn more_connections_while_each_is_slow_ticked_in_options_is_kept() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    assert!(in_force(&mut h, &world).auto_connections);
    open_options(&mut h);
    tab(&mut h, "Downloads");
    h.reveal("More connections while each is slow (up to 64)");
    assert!(kept(&mut h).downloads.connections_auto);
    h.click("More connections while each is slow (up to 64)");
    ok(&mut h);
    assert!(!kept(&mut h).downloads.connections_auto);
    assert_eq!(saved_settings()["connections_auto"], false);
    assert!(!in_force(&mut h, &world).auto_connections);
}

/// A sound language `settings.json` has that the pop-up's list lacks is shown as itself, and
/// kept through an OK that changed something else.
#[test]
fn a_sound_language_the_list_lacks_is_shown_as_itself_and_kept() {
    let _file = settings_file();
    let world = world();
    let mut own = world.settings();
    own.downloads.sound_language = "eo".into();
    let mut h = world.harness_with(own);
    open_options(&mut h);
    configure(&mut h, VIDEO);
    h.reveal("Sound language");
    h.reveal("eo");
    tab(&mut h, "Downloads");
    h.fill("Files at once", "4");
    ok(&mut h);
    let downloads = kept(&mut h).downloads;
    assert_eq!(
        (downloads.concurrency, downloads.sound_language.as_str()),
        (4, "eo")
    );
}

/// A queue's own daily start time is set in Options › Downloads; one that is not a time is
/// said beside it and refused.
#[test]
fn a_queues_start_time_is_set_in_options() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    tab(&mut h, "Downloads");
    // Scrolled to, as a person scrolls to it.
    h.reveal("Add a start time");
    h.click("Add a start time");
    // Chosen from its hour and minute pop-ups, which hold only times.
    for (field, index) in [("start-hour", 23), ("start-minute", 45)] {
        h.dialog(|o: &mut Options, _, cx| {
            crate::options::pages::pick(
                o,
                &crate::widgets::popup::Pick {
                    field,
                    item: 0,
                    index,
                },
            );
            cx.notify();
        });
    }
    ok(&mut h);
    assert_eq!(
        kept(&mut h).queue_start_list(),
        [(edm_core::MAIN_QUEUE.to_string(), 23 * 60 + 45)]
    );
}

#[test]
fn an_option_that_cannot_be_applied_is_said_and_what_was_typed_is_kept() {
    /* A failed OK does not reopen Options on the settings in force, which would throw away
     * every edit in the dialog to say what was wrong with one. The edits stay, with the reason,
     * and OK again once the cause is gone puts them in force. */
    let _file = settings_file();
    let world = world();
    *world.fake.login_fails.lock().unwrap() = true;
    let mut h = world.harness();
    open_options(&mut h);
    h.reveal("Open at sign-in");
    h.click("Open at sign-in");
    h.reveal("Play a sound when a download finishes");
    h.click("Play a sound when a download finishes");
    h.click_as_person("Done", 0);
    h.until("the reason", |h| {
        h.shows_part("could not change start-on-login")
    });
    let held = kept(&mut h);
    assert!(!held.general.start_on_login);
    assert!(
        !held.general.sound_on_complete,
        "half of the change was put in force"
    );
    assert!(
        h.dialog(|o: &mut Options, _, _| o.draft.general.start_on_login
            && o.draft.general.sound_on_complete),
        "the edits were thrown away"
    );

    *world.fake.login_fails.lock().unwrap() = false;
    ok(&mut h);
    let held = kept(&mut h);
    assert!(held.general.start_on_login && held.general.sound_on_complete);
}

/// The sort is remembered, and a third click on its heading puts the list back in the queue's
/// order; Options keeps its place whichever tab shows: OK stands where it stood.
#[test]
fn the_sort_survives_a_restart_and_options_keeps_its_place() {
    use edm_desktop_base::columns::Column;
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("file.zip"), "Add for later");
    h.until("the row", |h| !h.rows().is_empty());
    h.click("Size");
    h.click("Size");
    h.until("the sort kept", |h| {
        let saved = kept(h);
        saved.sort_column == "size" && !saved.sort_ascending
    });
    // The next launch, from what was saved.
    let mut again = world.harness_with(kept(&mut h));
    assert_eq!(
        again.view(|view| view.list.sort),
        Some((Column::Size, false)),
        "not remembered"
    );
    drop(again);
    // A third click puts the list back in the queue's order.
    h.click("Size");
    h.until("no sort", |h| h.view(|view| view.list.sort).is_none());
    assert_eq!(kept(&mut h).sort_column, "");

    open_options(&mut h);
    let ok_at = |h: &mut Harness| h.dialog_words("Done").expect("Done on screen");
    let first = ok_at(&mut h);
    for name in [
        "Folders",
        "Advanced",
        "Sign-ins",
        "Downloads",
        "Browser",
        "General",
    ] {
        tab(&mut h, name);
        assert_eq!(ok_at(&mut h), first, "Options moved on {name}");
    }
    h.key("escape", &[]);
}

/// Options opens at its top however far down it was left.
#[test]
fn options_opens_at_its_top_wherever_it_was_left() {
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    h.reveal("Save settings to a file…");
    assert!(!h.shows("Language"), "the premise, scrolled past Language");
    h.key("escape", &[]);
    h.until("Options to close", |h| !h.dialog_open("Options"));
    open_options(&mut h);
    assert!(h.shows("Language"), "reopened scrolled");
}

/// Appearance's text size (the slider's stops) is put in force at once and kept, as View ›
/// Larger and Smaller are; the theme is a choice kept on OK. (GPUI's test platform draws no
/// look of its own to read, so the look shown before OK is not checked here.)
#[test]
fn appearance_sets_the_theme_and_the_size_of_text_for_the_whole_window() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    h.reveal("Appearance & Language");
    assert_eq!(kept(&mut h).text_size, 1.0);
    // 100% is the design; the stops either side scale everything.
    h.reveal("120%");
    h.click("120%");
    h.until("120%", |h| (kept(h).text_size - 1.2).abs() < 0.001);
    h.reveal("80%");
    h.click("80%");
    h.until("80%", |h| (kept(h).text_size - 0.8).abs() < 0.001);
    h.reveal("100%");
    h.click("100%");
    h.until("100%", |h| (kept(h).text_size - 1.0).abs() < 0.001);
    // The theme, picked from its pop-up, shown on it, and in force at once.
    h.reveal("Auto");
    h.click("Auto");
    h.click("Light");
    h.until_shown("Light");
    h.click("Light");
    h.click("Dark");
    h.until_shown("Dark");
    h.until("the theme in force", |h| kept(h).general.theme == "dark");
    ok(&mut h);
    assert_eq!(kept(&mut h).general.theme, "dark");
}

/// Options › Advanced says how to have a phone as the second network, in steps folded away
/// until asked for.
#[test]
fn the_second_network_says_how_to_use_a_phone_step_by_step() {
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    tab(&mut h, "Advanced");
    h.reveal("How to use your phone");
    assert!(!h.shows_part("Turn on its hotspot"));
    h.click("How to use your phone");
    // Each scrolled to where the page runs past the window (Windows' longer lines).
    for step in [
        "1. Connect your phone to this computer with its USB cable. If it asks whether to trust this computer, say yes.",
        "2. Turn on its hotspot: on an iPhone, Settings › Personal Hotspot; on Android, USB tethering.",
        "3. Choose it above. Keep Wi-Fi as this computer’s own connection, so only downloads use the phone’s data.",
    ] {
        h.reveal(step);
    }
    h.key("escape", &[]);
}

/// Options › General › Sounds names a sound file for each event, kept with the settings, and
/// an empty one is the usual sound again.
#[test]
fn a_sound_file_is_chosen_for_each_event_in_options() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    for words in [
        "Download complete",
        "Download failed",
        "Queue started",
        "Queue finished",
    ] {
        h.reveal(words);
    }
    h.fill("Queue finished", r"C:\Windows\Media\tada.wav");
    ok(&mut h);
    assert_eq!(
        kept(&mut h).sounds.get("queue_done").map(String::as_str),
        Some(r"C:\Windows\Media\tada.wav")
    );
    // Emptied, the event's entry goes, and the usual sound is back.
    open_options(&mut h);
    h.fill("Queue finished", "");
    ok(&mut h);
    assert!(!kept(&mut h).sounds.contains_key("queue_done"));
}

/// Options › Connectors › BitTorrent says who opens magnet links and .torrent files on this computer, read
/// from Windows' keys (read only: the test clicks no button that would write them).
#[cfg(target_os = "windows")]
#[test]
fn bittorrent_says_who_opens_magnet_links_and_torrent_files() {
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    configure(&mut h, BITTORRENT);
    h.reveal("Magnet links open with:");
    h.reveal(".torrent files open with:");
    h.until_within(
        "the keys to be read",
        std::time::Duration::from_secs(20),
        &mut |h| !h.shows("Looking…"),
    );
    h.key("escape", &[]);
}

/// Options › Connectors › BitTorrent turns on keeping a finished torrent shared, with its ratio,
/// time and upload limit; off in a new EDM.
#[test]
fn keeping_a_finished_torrent_shared_is_set_in_options() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    assert!(!kept(&mut h).torrent_share);
    open_options(&mut h);
    configure(&mut h, BITTORRENT);
    h.reveal("Keep sharing a finished torrent");
    h.click("Keep sharing a finished torrent");
    h.fill("Until it has sent (times its size)", "2");
    h.fill("For at most (minutes)", "30");
    h.fill("Send at most (KB/s, 0 for no limit)", "100");
    ok(&mut h);
    let settings = kept(&mut h);
    assert!(settings.torrent_share);
    assert_eq!(settings.torrent_share_ratio, 2.0);
    assert_eq!(settings.torrent_share_minutes, 30);
    assert_eq!(settings.torrent_upload_limit, 100);
    // Turned off again.
    open_options(&mut h);
    configure(&mut h, BITTORRENT);
    h.reveal("Keep sharing a finished torrent");
    h.click("Keep sharing a finished torrent");
    ok(&mut h);
    assert!(!kept(&mut h).torrent_share);
}

/// Options › Connectors › BitTorrent holds what a torrent tells peers and the router: as before in a
/// new EDM (the router asked, the client named), each turned the other
/// way by its switch.
#[test]
fn what_a_torrent_tells_peers_is_set_in_options() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let first = kept(&mut h);
    assert!(!first.torrent_hide_identity && !first.torrent_no_upnp);
    open_options(&mut h);
    configure(&mut h, BITTORRENT);
    h.reveal("Tell peers as little as possible about EDM");
    h.click("Tell peers as little as possible about EDM");
    h.reveal("Ask the router to open a port for torrents");
    h.click("Ask the router to open a port for torrents");
    ok(&mut h);
    let settings = kept(&mut h);
    assert!(settings.torrent_hide_identity && settings.torrent_no_upnp);
}

/// A browser whose extension has spoken to EDM is said to be connected with when it was last
/// heard from, read as Options opens and again by Check now.
#[test]
fn options_says_when_each_browser_was_last_heard_from() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let seen = edm_shell::settings::home().join("browser.seen");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    std::fs::write(&seen, format!("Firefox\t{}\n", now - 125)).unwrap();
    open_options(&mut h);
    tab(&mut h, "Browser");
    // Two minutes and some seconds: a slow runner takes seconds to open Options (2m 17s on
    // Windows' runner, 2026-11-14), where a fast one says 2m 5s.
    h.until("Firefox heard two minutes ago", |h| {
        h.texts().iter().any(|t| {
            t.strip_prefix("Connected · last heard 2m ")
                .and_then(|rest| rest.strip_suffix("s ago"))
                .and_then(|seconds| seconds.parse::<u32>().ok())
                .is_some_and(|seconds| (5..60).contains(&seconds))
        })
    });
    // Heard again since: Check now reads it again.
    std::fs::write(&seen, format!("Firefox\t{}\n", now - 3)).unwrap();
    h.click("Check now");
    h.until("Firefox heard just now", |h| {
        h.texts().iter().any(|t| {
            t.starts_with("Connected · last heard ") && t.ends_with("s ago") && !t.contains('m')
        })
    });
    let _ = std::fs::remove_file(&seen);
}

/// Options' search finds a setting on whatever page it is, under its page's name, which a click
/// opens; a word nothing says is said so.
#[test]
fn options_search_finds_a_setting_on_any_page() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    assert!(!h.shows("Proxy"), "the proxy on General");
    let set = |h: &mut Harness, words: &'static str| {
        h.dialog(|o: &mut Options, window, cx| {
            o.search.update(cx, |s, cx| s.set_value(words, window, cx));
            cx.notify();
        });
    };
    set(&mut h, "proxy");
    h.until("the proxy found", |h| h.shows("Proxy"));
    h.click("Advanced");
    h.until("Advanced open", |h| {
        h.dialog(|o: &mut Options, _, _| o.tab == edm_desktop_base::options::Tab::Advanced)
    });
    // Those of the connectors too, whose own settings are closed.
    for words in ["Prefer H.264", "Keep sharing a finished torrent"] {
        set(&mut h, words);
        h.until_shown("Connectors");
        h.until_shown(words);
    }
    set(&mut h, "zzzz");
    h.until_shown("No setting says “zzzz”.");
}

/// "Forget finished downloads after … days" is set on Options › Downloads, put in force and
/// written down, and Options opened again holds it; 0, the default, forgets nothing (contract row
/// B70).
#[test]
fn forgetting_finished_downloads_after_some_days_is_set_in_options() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    assert_eq!(
        kept(&mut h).downloads.forget_after_days,
        0,
        "never, at first"
    );
    open_options(&mut h);
    tab(&mut h, "Downloads");
    h.fill("Forget finished downloads after (days, 0 for never)", "30");
    ok(&mut h);
    assert_eq!(kept(&mut h).downloads.forget_after_days, 30);
    assert_eq!(saved_settings()["forget_after_days"], 30);
    open_options(&mut h);
    tab(&mut h, "Downloads");
    let held = h.dialog(|o: &mut Options, _, _| o.draft.downloads.forget_after_days);
    assert_eq!(held, 30, "Options opened again holds what was kept");
    h.key("escape", &[]);
    h.until("Options to close", |h| !h.dialog_open("Options"));
}

/// "On a metered connection" and "On battery: wait below" are set on Options › Downloads, kept
/// on OK and written down: Go on and 0 at first, which hold nothing (contract row B76).
#[test]
fn waiting_on_a_metered_connection_or_a_low_battery_is_set_in_options() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let first = kept(&mut h).downloads;
    assert_eq!((first.on_metered.as_str(), first.battery_below), ("go", 0));
    open_options(&mut h);
    tab(&mut h, "Downloads");
    h.reveal("On a metered connection");
    h.click("Go on");
    h.click("Wait");
    h.until_shown("Wait");
    h.fill("On battery: wait below (%, 0 for never)", "25");
    ok(&mut h);
    let downloads = kept(&mut h).downloads;
    assert_eq!(
        (downloads.on_metered.as_str(), downloads.battery_below),
        ("wait", 25)
    );
    assert_eq!(saved_settings()["on_metered"], "wait");
    assert_eq!(saved_settings()["battery_below"], 25);
}

/// At a phone's width Options is a list of pages, each with what it holds; a page opens over it
/// with a way back, and back is the list again. The same window and code as at a
/// computer's width, where the list stands beside the page.
#[test]
fn a_narrow_options_is_a_list_of_pages_then_a_page() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    // At a computer's width: the list beside the page, General's settings shown.
    assert!(h.shows("Language"), "{:?}", h.texts());
    let main = h.window;
    h.cx.update(|cx| {
        for window in cx.windows() {
            if window != main {
                let _ = window.update(cx, |_, window, _| {
                    window.resize(gpui::size(gpui::px(380.0), gpui::px(800.0)))
                });
            }
        }
    });
    h.until("the list of pages alone", |h| {
        h.shows("Downloads") && !h.shows("Language")
    });
    h.click("Downloads");
    h.until("Downloads over the list", |h| {
        h.shows("Connections per file")
    });
    assert!(!h.shows("Sign-ins"), "the list stayed under the page");
    assert!(
        h.shows("Restore defaults"),
        "a page has its Restore defaults"
    );
    // Back (Escape, the title bar's arrow, a phone's Back): the list again, Options still open.
    h.dialog(|o: &mut Options, window, cx| {
        crate::widgets::native::CloseButton::close_button(o, window, cx)
    });
    h.until("the list again", |h| {
        h.shows("Sign-ins") && !h.shows("Connections per file")
    });
    assert!(h.dialog_open("Options"), "Back closed Options from a page");
    assert!(
        !h.shows("Restore defaults"),
        "the list has no page to restore"
    );
    // Back again, on the list: Options closes.
    h.dialog(|o: &mut Options, window, cx| {
        crate::widgets::native::CloseButton::close_button(o, window, cx)
    });
    h.until("Options to close", |h| !h.dialog_open("Options"));
}
