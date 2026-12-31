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
