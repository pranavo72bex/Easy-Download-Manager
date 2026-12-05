// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The layout swept over the shapes a phone's window takes besides upright (gaps rows V14, V11,
//! N31): on its side, in split screen, a tablet either way up, a folded phone's two screens;
//! and each dialog at a phone's width, where it opens at a desktop's.

use super::*;

/// (width, height) in points: a phone on its side, split screen with another app above, a
/// tablet upright and on its side, a phone upright, a folding phone open.
const SHAPES: [(f32, f32); 6] = [
    (915.0, 412.0),
    (412.0, 400.0),
    (800.0, 1280.0),
    (1280.0, 800.0),
    (360.0, 720.0),
    (884.0, 740.0),
];

/// The dialogs a phone shows, as the command opens each and words that show once it is open.
const PHONE_DIALOGS: [(&str, &str); 6] = [
    ("downloads.options", "Language"),
    ("downloads.scheduler", "Stop at"),
    (
        "downloads.speed_limiter.settings",
        "Slower between set hours",
    ),
    ("program.add_url", "Address"),
    ("help.about", "EDM"),
    ("program.site_files", "Start page"),
];

/// No word of the main window is cut unseen in any of the shapes, at 100% and 200% text.
#[test]
fn the_main_window_keeps_its_words_in_every_shape() {
    // The text size is the process's.
    let _file = settings_file();
    let mut found = Vec::new();
    for size in [1.0, 2.0] {
        let world = world();
        let mut settings = world.settings();
        settings.text_size = size;
        let mut h = world.harness_with(settings);
        h.act(|_, cx| crate::window::zoom::start(size, cx));
        h.call(
            "downloads.add",
            serde_json::json!({ "urls": [world.url("file.zip")] }),
        )
        .unwrap();
        h.until("the download to complete", |h| {
            h.rows()
                .iter()
                .any(|r| r.state == edm_core::State::Completed)
        });
        for (width, height) in SHAPES
            .into_iter()
            .filter(|(w, _)| *w >= crate::window::narrow::LEAST_WIDTH * size)
        {
            h.resize(width, height);
            for (text, laid, seen) in h.words_cut() {
                found.push(format!(
                    "{width}x{height} at {size}: {text:?} laid {laid:?} seen {seen:?}"
                ));
            }
        }
        h.act(|_, cx| crate::window::zoom::start(1.0, cx));
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// Each dialog narrowed to a phone's width keeps every word inside its window (N31's "laid out
/// at its desktop width"), at 100% text and, at twice the width, 200%.
#[test]
fn every_dialog_keeps_its_words_inside_at_a_phones_width() {
    // The text size is the process's.
    let _file = settings_file();
    let mut found = Vec::new();
    for (size, width) in [(1.0, 360.0), (2.0, 720.0)] {
        for (command, shown) in PHONE_DIALOGS {
            let world = world();
            let mut settings = world.settings();
            settings.text_size = size;
            let mut h = world.harness_with(settings);
            h.act(|_, cx| crate::window::zoom::start(size, cx));
            h.command(command);
            h.until_shown(shown);
            h.resize_front_dialog(width, 800.0);
            for past in h.words_past_the_edges() {
                found.push(format!("{command} at {width} wide, text {size}: {past}"));
            }
            h.act(|_, cx| crate::window::zoom::start(1.0, cx));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
