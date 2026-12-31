// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The small progress window (issue 416): when it opens, what it follows and when it goes.

use edm_core::State;

use crate::harness::world::world;
use crate::harness::Harness;

/// Its title has the percentage and the name too.
fn open(h: &mut Harness) -> bool {
    h.dialogs().iter().any(|d| d.contains("Download progress"))
}

fn state(h: &mut Harness, name: &str) -> State {
    h.row(name).state
}

#[test]
fn no_progress_window_opens_unless_options_turns_it_on() {
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    h.until("it to run", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    for _ in 0..3 {
        h.step();
    }
    let id = h.rows()[0].id;
    h.update(|view, cx| view.double_click(id, cx));
    assert!(!open(&mut h));
    // Turned on, it opens for the one already running; off again, it goes.
    h.settings_to(|s| s.general.compact_progress = true);
    h.until("the window", open);
    h.settings_to(|s| s.general.compact_progress = false);
    h.until("it gone", |h| !open(h));
}

#[test]
fn the_progress_window_stops_resumes_goes_on_to_the_next_and_stays_closed() {
    let world = world();
    let mut h = world.harness_with(world.settings_with(|s| s.general.compact_progress = true));
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    h.until("the window", |h| {
        open(h) && h.shows_in_dialog("ranges-stall.bin")
    });
    h.click("Stop");
    h.until("stopped", |h| state(h, "ranges-stall.bin") == State::Paused);
    h.until("Resume", |h| h.shows_in_dialog("Resume"));
    h.click("Resume");
    h.until("going", |h| state(h, "ranges-stall.bin") == State::Running);

    h.add_url(&world.url("stalled.bin"), "Start now");
    h.until("the first of two", |h| h.shows_in_dialog("1 / 2 ›"));
    h.click("1 / 2 ›");
    h.until("the second", |h| h.shows_in_dialog("stalled.bin"));

    h.close_dialogs();
    for _ in 0..3 {
        h.step();
    }
    assert!(!open(&mut h), "it opened again by itself");
    let id = h.row("stalled.bin").id;
    h.update(|view, cx| view.double_click(id, cx));
    h.until("it on a double-click", |h| h.shows_in_dialog("stalled.bin"));

    // The one shown over, it moves on; the last over, it goes.
    for (name, next) in [("stalled.bin", true), ("ranges-stall.bin", false)] {
        let id = h.row(name).id;
        h.update(|view, cx| view.later_then_read(move |b| b.remove(id), cx));
        h.until("the next, or none", |h| {
            open(h) == next && (!next || h.shows_in_dialog("ranges-stall.bin"))
        });
    }
}
