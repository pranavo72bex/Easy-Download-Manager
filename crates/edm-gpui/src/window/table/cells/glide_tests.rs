// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

const OVER: std::time::Duration = std::time::Duration::from_millis(500);

/// A square glides from where it last stood to its new level, and stands still where its level
/// has not changed.
#[test]
fn a_square_glides_from_its_last_level_to_its_new_one() {
    let glide = |id| GLIDES.with(|g| g.borrow().get(&id).map(|&(from, to, _)| (from, to)));
    let _ = level(7_000_001, 0.2, OVER);
    assert_eq!(glide(7_000_001), Some((0.2, 0.2)), "a first level stands");
    let _ = level(7_000_001, 0.5, OVER);
    assert_eq!(glide(7_000_001), Some((0.2, 0.5)));
    // Drawn again with the same level (a hover, a read with no news): the same glide.
    let _ = level(7_000_001, 0.5, OVER);
    assert_eq!(glide(7_000_001), Some((0.2, 0.5)));
    // A new level at once: from where it stands (hardly moved), not from 0.5.
    let _ = level(7_000_001, 0.9, OVER);
    let (from, to) = glide(7_000_001).unwrap();
    assert!((0.2..0.3).contains(&from) && to == 0.9, "{from} to {to}");
}

/// A glide moves at an even pace the whole time between reads, never easing to a stop
/// (the maintainer, 2026-12-17: "animation smooth").
#[test]
fn a_glide_moves_evenly_until_the_next_read() {
    use std::time::Duration;
    assert_eq!(level_at(0.2, 0.6, Duration::ZERO, OVER), 0.2);
    assert!((level_at(0.2, 0.6, OVER / 2, OVER) - 0.4).abs() < 1e-6);
    assert_eq!(level_at(0.2, 0.6, OVER, OVER), 0.6);
    assert_eq!(level_at(0.2, 0.6, OVER * 3, OVER), 0.6);
    assert!(LEAVING_FOR < ARRIVING, "an exit is shorter than its enter");
}

/// A row fades in only where a read of the list added it, and only for a moment: one the window
/// opened with, one scrolled or searched into sight later, and one drawn again does not (K7).
#[test]
fn only_a_row_just_added_fades_in() {
    let (a, b, c) = (8_000_001, 8_000_002, 8_000_003);
    assert!(!list_known());
    list_read([a, b].into_iter());
    assert!(list_known());
    assert!(arrived(a).is_none(), "a row the window opened with");
    // Read again with the same rows, as a search or a scroll does: nothing is added.
    list_read([a, b].into_iter());
    assert!(
        arrived(a).is_none() && arrived(b).is_none(),
        "the same rows read again"
    );
    // A row that was not in the last read is added.
    list_read([a, b, c].into_iter());
    assert!(arrived(c).is_some(), "a row added since");
    assert!(arrived(a).is_none(), "the others are as they were");
    // A row that comes back into the list after it left is added again, as Undo puts one back.
    list_read([a, c].into_iter());
    list_read([a, b, c].into_iter());
    assert!(arrived(b).is_some());
    std::thread::sleep(ARRIVING + std::time::Duration::from_millis(50));
    assert!(arrived(c).is_none(), "once it has faded in");
}

/// A long list read whole, then read again with rows brought into sight, adds none, and what the
/// map keeps is only the rows added and still fading (not every row ever drawn).
#[test]
fn scrolling_a_long_list_fades_nothing_and_the_map_is_pruned() {
    let ids = || (9_200_000..9_200_200u64).collect::<Vec<_>>();
    list_read(ids().into_iter());
    list_read(ids().into_iter());
    assert!(ids().into_iter().all(|id| arrived(id).is_none()));
    assert!(ARRIVED.with(|a| a.borrow().at.is_empty()));
    list_read(ids().into_iter().chain([9_200_999]));
    assert!(arrived(9_200_999).is_some());
    // The row's removal prunes its entry.
    list_read(ids().into_iter());
    assert!(
        ARRIVED.with(|a| a.borrow().at.is_empty()),
        "an entry of a row gone is dropped"
    );
}

/// Rows taken off the list fade out for a moment, and the list is read again after it
/// (K7); others are as they were.
#[test]
fn rows_taken_off_fade_out_for_a_moment() {
    let began = std::time::Instant::now();
    let until = leave(&[9_100_001]);
    assert!(until >= began + LEAVING_FOR);
    assert!(left(9_100_001).is_some_and(|done| done < 1.0));
    assert_eq!(left(9_100_002), None);
    std::thread::sleep(LEAVING_FOR);
    assert_eq!(left(9_100_001), Some(1.0));
    // Read off the list, then put back by Undo: seen again.
    gone(&[9_100_001]);
    assert_eq!(left(9_100_001), None);
}

/// A bar settles only where its download was seen running and has just finished: not one
/// finished when first seen, nor one stopped, nor once it has faded (K7).
#[test]
fn only_a_download_seen_finishing_settles() {
    assert!(
        !settling(9_000_001, false, true),
        "finished when first seen"
    );
    assert!(!settling(9_000_002, true, false), "running");
    assert!(settling(9_000_002, false, true), "seen finishing");
    assert!(
        settling(9_000_002, false, true),
        "drawn again while it settles"
    );
    assert!(!settling(9_000_003, true, false));
    assert!(!settling(9_000_003, false, false), "stopped, not finished");
    std::thread::sleep(SETTLE + std::time::Duration::from_millis(50));
    assert!(!settling(9_000_002, false, true), "once it has faded");
}

/// A download run, finished and settled leaves no state of its bar behind, its glide's nor
/// its settle's: the maps kept every download ever drawn.
#[test]
fn settled_bars_leave_no_state() {
    let id = 9_000_101;
    let _ = level(id, 0.4, OVER);
    assert!(!settling(id, true, false));
    let _ = level(id, 0.6, OVER);
    assert!(settling(id, false, true), "seen finishing");
    assert!(
        !GLIDES.with(|g| g.borrow().contains_key(&id)),
        "a glide kept once stopped"
    );
    std::thread::sleep(SETTLE + std::time::Duration::from_millis(50));
    assert!(!settling(id, false, true), "once it has faded");
    assert!(
        !SETTLING.with(|s| s.borrow().contains_key(&id)),
        "its settle kept"
    );
    // Neither running nor finished: nothing kept either.
    assert!(!settling(id + 1, false, false));
    assert!(!SETTLING.with(|s| s.borrow().contains_key(&(id + 1))));
}

/// A glide is drawn 60 times a second, and is on its way mid-glide.
#[test]
fn a_glide_is_drawn_sixty_times_a_second() {
    assert_eq!(GLIDE_FRAME, std::time::Duration::from_millis(16));
    let id = 7_000_101;
    let _ = level(id, 0.1, OVER);
    let _ = level(id, 0.9, OVER);
    std::thread::sleep(OVER / 2);
    let (here, frame) = level(id, 0.9, OVER);
    assert!(here > 0.1 && here < 0.9 && frame.is_some(), "{here}");
    std::thread::sleep(OVER);
    let (here, frame) = level(id, 0.9, OVER);
    assert!(here == 0.9 && frame.is_none(), "done by the next read");
}

/// Where the processor draws the window, a glide asks for one frame, at its end.
#[test]
fn a_glide_with_no_graphics_card_asks_for_one_frame() {
    let gpu = |is_software_emulated| gpui::GpuSpecs {
        is_software_emulated,
        device_name: String::new(),
        driver_name: String::new(),
        driver_info: String::new(),
    };
    assert!(glide_frame(Some(gpu(true))) >= OVER);
    assert_eq!(glide_frame(Some(gpu(false))), GLIDE_FRAME);
    assert_eq!(glide_frame(None), GLIDE_FRAME, "macOS says nothing");
}
