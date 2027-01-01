// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The small progress window (issue 416): when it opens, what it follows and when it goes.

use edm_core::State;

use crate::harness::world::world;
use crate::harness::Harness;
use crate::window::sizes;

/// Its title has the percentage and the status too.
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

/// The button to the next, pressed, has the keys; gone with the second download, it gives them
/// back, so Escape still closes the window.
#[test]
fn escape_closes_the_progress_window_after_its_next_button_has_gone() {
    let world = world();
    let mut h = world.harness_with(world.settings_with(|s| s.general.compact_progress = true));
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    h.until("the window", |h| h.shows_in_dialog("ranges-stall.bin"));
    h.add_url(&world.url("stalled.bin"), "Start now");
    h.until("the first of two", |h| h.shows_in_dialog("1 / 2 ›"));
    h.click("1 / 2 ›");
    h.until("the second", |h| h.shows_in_dialog("stalled.bin"));
    let id = h.row("stalled.bin").id;
    h.update(|view, cx| view.later_then_read(move |b| b.remove(id), cx));
    h.until("the first again", |h| {
        h.shows_in_dialog("ranges-stall.bin")
            && !["1 / 2 ›", "2 / 2 ›", "›"]
                .iter()
                .any(|button| h.shows_in_dialog(button))
    });
    h.key("escape", &[]);
    h.until("it closed", |h| !open(h));
}

/// One that failed is forgotten, so Retry opens the window again.
#[test]
fn the_progress_window_forgets_a_failed_download() {
    let world = world();
    let mut h = world.harness_with(world.settings_with(|s| s.general.compact_progress = true));
    h.add_url(&world.url("missing.bin"), "Start now");
    h.until("the failure", |h| {
        matches!(state(h, "missing.bin"), State::Failed(_))
    });
    let id = h.row("missing.bin").id;
    // As if seen running: a 404 can come before the window looks.
    h.update(|view, cx| {
        view.windows.compact_told.insert(id);
        view.follow_compact(cx);
        assert!(!view.windows.compact_told.contains(&id));
    });
}

/// With one at a time, none runs between two: the window waits on the one in line.
#[test]
fn the_progress_window_stays_between_two_downloads() {
    let world = world();
    let mut h = world.harness_with(world.settings_with(|s| {
        s.general.compact_progress = true;
        s.downloads.concurrency = 1;
    }));
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    h.until("the window", open);
    h.add_url(&world.url("stalled.bin"), "Start now");
    h.until("it in line", |h| {
        h.rows().len() == 2 && state(h, "stalled.bin") == State::Queued
    });
    let next = h.row("stalled.bin").id;
    // The moment after the first is over and before the next begins.
    h.update(|view, cx| {
        let first = view.windows.compact_id.take();
        let busy = std::mem::take(&mut view.known.busy);
        view.rows.retain(|r| Some(r.id) != first);
        view.follow_compact(cx);
        assert_eq!(view.windows.compact_id, Some(next));
        assert!(view.windows.compact_window.is_some());
        // Another begins before the one in line: the window goes to it.
        view.known.busy = busy;
        view.follow_compact(cx);
        assert_eq!(view.windows.compact_id, first);
        // One in line the person opened stays shown.
        view.show_compact(next, cx);
        view.follow_compact(cx);
        assert_eq!(view.windows.compact_id, Some(next));
    });
}

/// Issue 416: a browser's download opened the main window beside the small one.
#[test]
fn a_browsers_download_brings_the_main_window_forward_only_without_the_progress_window() {
    for compact in [true, false] {
        let world = world();
        let mut h =
            world.harness_with(world.settings_with(|s| s.general.compact_progress = compact));
        let request = edm_shell::host::Request {
            url: world.url("ranges-stall.bin"),
            caught: true,
            ..Default::default()
        };
        // Looked at before the window's next step takes the flag.
        let asked = h.update(|view, cx| {
            view.backend.handed.lock().unwrap().push_back(request);
            view.take_handed(cx);
            view.port
                .show_asked
                .load(std::sync::atomic::Ordering::Relaxed)
        });
        assert_eq!(asked, !compact, "with the progress window {compact}");
        h.until("it listed", |h| h.rows().len() == 1);
    }
}

/// Download details is a card in the main window, and links added for later open no window:
/// with EDM in the tray, neither was seen.
#[test]
fn a_hand_off_only_the_main_window_shows_brings_it_forward_beside_the_progress_window() {
    for links in [false, true] {
        let world = world();
        let mut h = world.harness_with(world.settings_with(|s| {
            s.general.compact_progress = true;
            s.general.ask_caught_downloads = true;
            s.general.ask_panel_downloads = false;
        }));
        let url = world.url("ranges-stall.bin");
        let request = edm_shell::host::Request {
            links: if links { vec![url.clone()] } else { Vec::new() },
            caught: !links,
            url,
            ..Default::default()
        };
        let asked = h.update(|view, cx| {
            view.backend.handed.lock().unwrap().push_back(request);
            view.take_handed(cx);
            view.port
                .show_asked
                .load(std::sync::atomic::Ordering::Relaxed)
        });
        assert!(asked, "links {links}");
    }
}

#[test]
fn the_progress_window_says_its_status_and_keeps_its_size_and_pin() {
    let world = world();
    let mut h = world.harness_with(world.settings_with(|s| s.general.compact_progress = true));
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    let titled = |h: &mut Harness, word: &str| {
        h.dialogs()
            .iter()
            .any(|d| d.ends_with(&format!("Download progress — {word}")))
    };
    h.until("Downloading", |h| titled(h, "Downloading"));
    h.click("Stop");
    h.until("Stopped", |h| titled(h, "Stopped"));

    h.click("Always on top");
    h.until("it on top", |h| h.update(|_, cx| sizes::compact_on_top(cx)));

    let wanted = gpui::size(gpui::px(520.0), gpui::px(360.0));
    h.update(|view, cx| {
        let window = view.windows.compact_window.expect("open");
        window
            .update(cx, |_, window, _| window.resize(wanted))
            .unwrap()
    });
    h.until("its size seen", |h| {
        h.update(|_, cx| sizes::left(sizes::COMPACT, None, cx)) == Some(wanted)
    });
    h.close_dialogs();
    let id = h.row("ranges-stall.bin").id;
    h.update(|view, cx| view.show_compact(id, cx));
    h.until("it again", open);
    let now = h.update(|view, cx| {
        let window = view.windows.compact_window.expect("open");
        window
            .update(cx, |_, window, _| window.window_bounds().get_bounds().size)
            .unwrap()
    });
    assert_eq!(now, wanted);
    assert!(h.update(|_, cx| sizes::compact_on_top(cx)));
}

#[test]
fn a_window_opens_again_at_the_size_it_was_left() {
    let world = world();
    let mut h = world.harness();
    let size_of = |h: &mut Harness, to: Option<gpui::Size<gpui::Pixels>>| {
        h.until("Statistics", |h| {
            h.dialogs().iter().any(|d| d == "Statistics")
        });
        h.update(|_, cx| {
            let (window, _, _) = crate::window::screen::Screens::all(cx)
                .into_iter()
                .find(|(_, _, dialog)| *dialog)
                .expect("open");
            window
                .update(cx, |_, window, _| {
                    if let Some(to) = to {
                        window.resize(to);
                    }
                    window.window_bounds().get_bounds().size
                })
                .unwrap()
        })
    };
    let open = |h: &mut Harness| h.update(|view, cx| view.open_statistics(cx));
    open(&mut h);
    let first = size_of(&mut h, None);
    let wanted = first + gpui::size(gpui::px(80.0), gpui::px(60.0));
    size_of(&mut h, Some(wanted));
    h.until("its size seen", |h| {
        h.update(|_, cx| sizes::left("Statistics", None, cx)) == Some(wanted)
    });
    h.close_dialogs();
    open(&mut h);
    assert_eq!(size_of(&mut h, None), wanted);
}
