// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Connectors page: a connector is switched and moved, and that is kept.

use edm_desktop_base::options::Tab;

use super::ok;
use crate::harness::world::world;
use crate::harness::{settings_file, Harness};

fn open(h: &mut Harness) {
    h.update(|view, cx| view.open_options_at(Tab::Connectors, cx));
    h.until("Options", |h| h.dialog_open("Options"));
    h.until_shown("First site");
}

/// Which connector gets a magnet link.
fn taker(h: &mut Harness) -> Option<String> {
    let queue = h.view(|view| view.backend.queue.clone());
    queue.connectors().and_then(|all| all.route("magnet:?xt=1"))
}

#[test]
fn one_is_switched_off_and_stays_off() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let home = edm_shell::settings::home();
    let (own, choices) = (home.join("connectors"), home.join("connectors.json"));
    for (id, name) in [("a.first", "First site"), ("b.second", "Second site")] {
        let folder = own.join(id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("a.py"), "").unwrap();
        let manifest = format!(
            r#"{{"name":"{name}","entrypoint":"a.py","matchers":{{"schemes":["magnet"]}}}}"#
        );
        std::fs::write(folder.join("manifest.json"), manifest).unwrap();
    }
    let on = r#"{"connectors":{"a.first":{"enabled":true},"b.second":{"enabled":true}}}"#;
    std::fs::write(&choices, on).unwrap();
    let started =
        h.view(|view| edm_shell::connectors::start(&view.backend.settings(), &view.backend.queue));
    assert_eq!(started, None);
    assert_eq!(taker(&mut h).as_deref(), Some("a.first"));

    open(&mut h);
    // The last one drawn, the second's.
    h.click("Move up");
    h.until("the second to be asked first", |h| {
        taker(h).as_deref() == Some("b.second")
    });
    h.click("Second site");
    h.until("the second to be off", |h| {
        taker(h).as_deref() == Some("a.first")
    });
    h.until_shown("1 · Added by you · Off · magnet links");
    ok(&mut h);

    open(&mut h);
    h.until_shown("1 · Added by you · Off · magnet links");
    ok(&mut h);
    let kept: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&choices).unwrap()).unwrap();
    assert_eq!(kept["connectors"]["b.second"]["enabled"], false);
    assert_eq!(kept["order"], serde_json::json!(["b.second", "a.first"]));

    std::fs::remove_dir_all(own).unwrap();
    std::fs::remove_file(choices).unwrap();
}
