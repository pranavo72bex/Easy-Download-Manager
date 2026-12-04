// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

/// The system's own reading is asked where it can be (it may say nothing: a computer with no
/// desktop session, a container), and what each system says is turned into whole seconds.
#[test]
fn the_idle_time_is_read_where_the_system_tells_it() {
    // Whatever the system says, asking does not fail the program, and twice in a row does not
    // go backwards by more than the time between the two asks.
    let first = seconds_idle();
    let second = seconds_idle();
    if let (Some(a), Some(b)) = (first, second) {
        assert!(b + 5 >= a, "{a} then {b}");
    }

    assert_eq!(of_millis(0), 0);
    assert_eq!(of_millis(999), 0);
    assert_eq!(of_millis(61_500), 61);

    assert_eq!(of_seconds(0.4), Some(0));
    assert_eq!(of_seconds(300.9), Some(300));
    assert_eq!(of_seconds(-1.0), None);
    assert_eq!(of_seconds(f64::NAN), None);
    assert_eq!(of_seconds(f64::INFINITY), None);

    assert_eq!(ticks_between(10_000, 4_000), 6_000);
    // The tick count wrapped between the last input and now.
    assert_eq!(ticks_between(500, u32::MAX - 499), 1_000);
}
