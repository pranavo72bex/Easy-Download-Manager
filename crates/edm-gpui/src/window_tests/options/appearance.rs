// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::{kept, ok, open_options, settings_file, world};

/// Appearance's text size (the slider's stops) is put in force at once and kept, as View ›
/// Larger and Smaller are; the theme is a choice kept on OK. (GPUI's test platform draws no
/// look of its own to read, so the look shown before OK is not checked here.)
#[test]
fn appearance_sets_the_theme_and_the_size_of_text_for_the_whole_window() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    open_options(&mut h);
    h.reveal("Appearance & Language");
    assert_eq!(kept(&mut h).text_size, 1.0);
    // 100% is the design; the stops either side scale everything.
    h.reveal("120%");
    h.click("120%");
    h.until("120%", |h| (kept(h).text_size - 1.2).abs() < 0.001);
    h.reveal("80%");
    h.click("80%");
    h.until("80%", |h| (kept(h).text_size - 0.8).abs() < 0.001);
    h.reveal("100%");
    h.click("100%");
    h.until("100%", |h| (kept(h).text_size - 1.0).abs() < 0.001);
    // The theme, picked from its pop-up, shown on it, and in force at once.
    h.reveal("Auto");
    h.click("Auto");
    assert!(!h.shows("Classic"));
    h.click("Light");
    h.until_shown("Light");
    h.click("Light");
    h.click("Dark");
    h.until_shown("Dark");
    h.until("the theme in force", |h| kept(h).general.theme == "dark");
    h.click("Dark");
    h.click("AMOLED Black");
    h.until("AMOLED Black in force", |h| {
        kept(h).general.theme == "amoled_black"
    });
    ok(&mut h);
    assert_eq!(kept(&mut h).general.theme, "amoled_black");
}
