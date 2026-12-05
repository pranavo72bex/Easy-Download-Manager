// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The tests of the figures (speed, time left) of the progress dialog.

use super::*;

fn row(state: State, speed: f64, eta: Option<u64>) -> edm_core::Entry {
    serde_json::from_value(serde_json::json!({
        "id": 1,
        "url": "http://e.com/f",
        "state": serde_json::to_value(state).unwrap(),
        "progress": {
            "downloaded": 70, "total": 1000, "speed": speed,
            "eta": eta.map(|s| serde_json::json!({"secs": s, "nanos": 0})),
        },
        "filename": "f",
    }))
    .unwrap()
}

/// The one figure the progress window and View › Details lead with: how far, how fast and
/// how long while it runs; its status while its parts are joined or it is not running
/// (gaps rows E8, E9).
#[test]
fn the_figure_says_how_far_how_fast_and_how_long() {
    let running = row(State::Running, 389_120.0, Some(120));
    let said = figure_words(&running, false);
    // KB is this computer's: 1024 bytes on Windows, 1000 elsewhere (gaps row U34).
    let speed = format::rate(389_120.0);
    assert_eq!(said, format!("7% · {speed} · 2m 0s left"));
    assert!(said.ends_with("left"), "{said}");
    let joining = figure_words(&running, true);
    assert!(!joining.contains("left"), "{joining}");
    let paused = figure_words(&row(State::Paused, 0.0, None), false);
    assert!(paused.starts_with("7% · "), "{paused}");
    assert!(!paused.contains("left"), "{paused}");
}
