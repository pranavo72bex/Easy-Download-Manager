// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.
//! A phone's settings, and what they change in its other sheets.

use crate::harness::world::world;
use crate::harness::Harness;

/// Add URL on a phone offers "Send to computer" only once a computer is paired in Options, and a
/// link the computer does not answer for stays in its field, and says so.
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
