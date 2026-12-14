// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The accent colour chosen in Options › General (the maintainer, 2026-12-14: "add colors as
//! well"): progress bars, switches, the chosen place and links take it, every window at once.

use std::sync::atomic::{AtomicU32, Ordering};

use gpui::Rgba;

use super::{rgb, words_on, Theme};

/// The colour chosen, or `NONE` for EDM's own.
static CHOSEN: AtomicU32 = AtomicU32::new(NONE);
const NONE: u32 = u32::MAX;

/// Puts the accent named `name` (`edm_shell::settings::ACCENTS`) in force; "" or an unknown
/// name, EDM's own.
pub fn choose(name: &str) {
    let colour = edm_shell::settings::ACCENTS
        .iter()
        .skip(1)
        .find(|(n, _, _)| *n == name)
        .map_or(NONE, |(_, _, colour)| *colour);
    CHOSEN.store(colour, Ordering::Relaxed);
}

/// `theme` with the accent chosen, where one is: the bars in it (a step lighter in the dark
/// look), and the words drawn in it at the first shade that reads at 4.5 to 1 on the window's
/// surfaces.
pub(super) fn tinted(theme: Theme, dark: bool) -> Theme {
    let colour = CHOSEN.load(Ordering::Relaxed);
    if colour == NONE || theme.high_contrast {
        return theme;
    }
    let base = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8];
    let palette = edm_desktop_base::accent::from_one(base);
    let shade = |c: [u8; 3]| rgb(u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2]));
    let steps = if dark {
        [palette.base, palette.light1, palette.light2, palette.light3]
    } else {
        [palette.base, palette.dark1, palette.dark2, palette.dark3]
    };
    let reads = |words: Rgba| {
        [theme.background, theme.window, theme.sidebar]
            .into_iter()
            .all(|surface| words_on(words, surface) >= 4.5)
    };
    let accent_text = steps
        .into_iter()
        .map(shade)
        .find(|words| reads(*words))
        .unwrap_or(theme.accent_text);
    // The filled controls too (the default button, ticks, radios, the slider), as macOS's
    // accent colours them: the first shade their words read on at 4.5 to 1, else EDM's own.
    let holds = |words: Rgba| move |fill: &Rgba| words_on(words, *fill) >= 4.5;
    let accent = steps
        .into_iter()
        .map(shade)
        .find(holds(theme.on_accent))
        .unwrap_or(theme.accent);
    let selection = steps
        .into_iter()
        .map(shade)
        .find(holds(theme.on_selection))
        .unwrap_or(theme.selection);
    Theme {
        bar: shade(if dark { palette.light1 } else { palette.base }),
        accent_text,
        accent,
        selection,
        ..theme
    }
}
