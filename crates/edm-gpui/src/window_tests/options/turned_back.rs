// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A change in Options undone before it closes.

use super::{kept, open_options};
use crate::harness::settings_file;
use crate::harness::world::world;

/// A switch turned and turned back with Options still open is back in force.
#[test]
fn a_switch_turned_back_before_options_closes_is_turned_back_in_force() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    let before = kept(&mut h).general.compact_progress;
    h.reveal("Show progress when a download starts");
    for wanted in [!before, before, !before] {
        h.click("Show progress when a download starts");
        h.until("the change in force", |h| {
            kept(h).general.compact_progress == wanted
        });
    }
}

/// A setting changed elsewhere while Options is open does not keep a later change here from it.
#[test]
fn a_switch_turned_again_after_a_change_elsewhere_is_in_force() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    let switch = "Show progress when a download starts";
    h.reveal(switch);
    h.click(switch);
    h.until("on", |h| kept(h).general.compact_progress);
    h.settings_to(|s| s.general.compact_progress = false);
    h.step();
    h.click(switch);
    h.step();
    assert!(!kept(&mut h).general.compact_progress);
    h.click(switch);
    h.until("on again", |h| kept(h).general.compact_progress);
}
