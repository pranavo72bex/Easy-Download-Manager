// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::{Each, WindowSize};

/// Each window's row, as each system had it before the table: a move
/// of the numbers, not a change to any.
#[test]
fn window_sizes_are_as_they_were() {
    let rows = [
        (
            WindowSize::Main,
            (900.0, 600.0),
            (840.0, 520.0),
            (900.0, 600.0),
        ),
        (
            WindowSize::Options,
            (880.0, 600.0),
            (820.0, 520.0),
            (880.0, 600.0),
        ),
        (
            WindowSize::Grabber,
            (640.0, 560.0),
            (600.0, 480.0),
            (640.0, 560.0),
        ),
        (
            WindowSize::Links,
            (760.0, 560.0),
            (680.0, 480.0),
            (760.0, 560.0),
        ),
        (
            WindowSize::ClipboardLinks,
            (520.0, 300.0),
            (520.0, 300.0),
            (520.0, 300.0),
        ),
        (
            WindowSize::AddUrl,
            (520.0, 220.0),
            (520.0, 220.0),
            (520.0, 220.0),
        ),
        (
            WindowSize::Series,
            (520.0, 300.0),
            (520.0, 300.0),
            (520.0, 300.0),
        ),
        (
            WindowSize::Playlist,
            (560.0, 420.0),
            (560.0, 420.0),
            (560.0, 420.0),
        ),
        (
            WindowSize::Complete,
            (560.0, 220.0),
            (560.0, 220.0),
            (560.0, 220.0),
        ),
        (
            WindowSize::Progress,
            (480.0, 320.0),
            (480.0, 320.0),
            (480.0, 320.0),
        ),
        (
            WindowSize::Properties,
            (560.0, 420.0),
            (560.0, 420.0),
            (560.0, 420.0),
        ),
        (
            WindowSize::Scheduler,
            (720.0, 520.0),
            (720.0, 520.0),
            (720.0, 520.0),
        ),
        (
            WindowSize::Welcome,
            (480.0, 300.0),
            (480.0, 300.0),
            (480.0, 300.0),
        ),
        (
            WindowSize::Statistics,
            (560.0, 560.0),
            (560.0, 560.0),
            (560.0, 560.0),
        ),
    ];
    for (window, macos, windows, gnome) in rows {
        assert_eq!(
            window.each(),
            Each {
                macos,
                windows,
                gnome
            },
            "{window:?}"
        );
        let here = if cfg!(target_os = "macos") {
            macos
        } else if cfg!(windows) {
            windows
        } else {
            gnome
        };
        assert_eq!(window.here(), here, "{window:?}");
    }
}

/// The measured words stop at their cap: a thousand rows of distinct names, again and again, do
/// not grow the cache past it (gaps row Z40).
#[test]
fn the_measured_words_stop_at_their_cap() {
    use super::measure::{keep_measured, MEASURED_KEPT};
    let mut kept = std::collections::HashMap::new();
    for i in 0..MEASURED_KEPT * 3 {
        keep_measured(&mut kept, &format!("file {i}.bin"), 13.0, 40.0);
        assert!(kept.len() <= MEASURED_KEPT, "{} kept", kept.len());
    }
    assert!(!kept.is_empty());
    // The same words at another size are another entry.
    let mut kept = std::collections::HashMap::new();
    keep_measured(&mut kept, "Name", 13.0, 30.0);
    keep_measured(&mut kept, "Name", 11.0, 25.0);
    assert_eq!(kept.len(), 2);
}
