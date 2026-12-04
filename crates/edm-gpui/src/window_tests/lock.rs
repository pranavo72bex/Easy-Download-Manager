// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Lock EDM (gaps row H19): on a phone with the setting on, the window is covered at its start
//! and the phone is asked for its screen lock; a computer is never covered. The phone is played
//! by `window::lock::TEST_PHONE`: the window takes itself for one and counts the asks.

use crate::harness::world::world;
use crate::harness::{settings_file, Harness};
use crate::window::lock::TEST_PHONE;

/// The phone's screen lock asked for so far, by this test's window.
fn asked() -> u32 {
    TEST_PHONE.get().1
}

/// A phone whose EDM opens with the setting `on`: the window has already looked while it was
/// neither, so its lock is made new, as one is when EDM starts.
fn phone_with_the_lock(h: &mut Harness, on: bool) {
    TEST_PHONE.set((true, 0));
    h.settings_to(|s| s.general.lock_edm = on);
    h.update(|view, _| view.layout.lock = edm_desktop_base::phone::lock::Lock::new());
    h.step();
}

/// With the lock on, the list is covered by "EDM is locked" and the phone is asked once;
/// the phone's yes shows the list, and it is not asked again.
#[test]
fn a_locked_edm_hides_the_list_until_the_phone_says_yes() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [world.url("secret.zip")], "later": true, "again": true }),
    )
    .unwrap();
    h.until_shown("secret.zip");
    phone_with_the_lock(&mut h, true);
    h.until_shown("EDM is locked");
    assert!(h.shows("Unlock"), "{:?}", h.texts());
    // The cover lies over the list (the words under it are still laid out, so the screen's record
    // cannot say it is hidden).
    assert!(h.view(|view| view.locked()));
    assert_eq!(asked(), 1);
    // Wake again: waiting for the phone, it is not asked a second time.
    h.step();
    assert_eq!(asked(), 1);
    // The person passes the lock.
    h.update(|view, _| view.layout.lock.answer(true));
    h.step();
    assert!(!h.view(|view| view.locked()));
    assert!(!h.shows("EDM is locked"), "{:?}", h.texts());
    assert!(h.shows("secret.zip"), "{:?}", h.texts());
    assert_eq!(asked(), 1);
    TEST_PHONE.set((false, 0));
}

/// A refusal leaves the cover on, and Unlock asks the phone again.
#[test]
fn unlock_asks_the_phone_again_after_a_refusal() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    phone_with_the_lock(&mut h, true);
    h.until_shown("EDM is locked");
    h.update(|view, _| view.layout.lock.answer(false));
    h.step();
    assert!(h.shows("EDM is locked"), "{:?}", h.texts());
    assert_eq!(asked(), 1);
    h.click("Unlock");
    h.step();
    assert_eq!(asked(), 2);
    TEST_PHONE.set((false, 0));
}

/// Off, or on a computer, nothing is covered and nothing is asked.
#[test]
fn without_a_phone_or_the_setting_nothing_is_covered() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    // The setting on, on a computer.
    TEST_PHONE.set((false, 0));
    h.settings_to(|s| s.general.lock_edm = true);
    h.step();
    assert!(!h.shows("EDM is locked"), "{:?}", h.texts());
    // A phone, with the setting off.
    phone_with_the_lock(&mut h, false);
    assert!(!h.shows("EDM is locked"), "{:?}", h.texts());
    assert_eq!(asked(), 0);
    TEST_PHONE.set((false, 0));
}
