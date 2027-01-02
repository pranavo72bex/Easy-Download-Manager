// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! How large each window beside the main one was left, for the next time it opens, after a
//! restart too. Only the windows whose size is the person's: one as tall as what it holds
//! (`widgets::fit`) sizes itself. Kept in points of EDM's design, so a change of text size
//! does not count as a change of window size.

use std::collections::BTreeMap;
use std::path::Path;

use gpui::{px, App, DisplayId, Entity, Global, Pixels, Point, Size, Window, WindowBounds};

use crate::window::zoom;

/// The small progress window's name here.
pub const COMPACT: &str = "Download progress";

/// The windows kept by their title, as `screen::open_window` opens them.
const COMPLETE: &str = "Download complete";
const TITLED: [&str; 5] = [
    "Options",
    COMPLETE,
    "Statistics",
    "Activity from scripts",
    "What EDM connected to",
];

/// The fewest points a window without a minimum of its own opens at.
const LEAST: Size<Pixels> = Size {
    width: px(240.0),
    height: px(160.0),
};

/// The file's format number (`edm_core::saved`).
const FORMAT: u32 = 1;

#[derive(Debug, Default, PartialEq)]
struct Kept {
    sizes: BTreeMap<String, (f32, f32)>,
    /// Screen x and y, and the display ID when the platform provides one.
    complete_position: Option<(f32, f32, Option<u64>)>,
    /// Whether the small progress window is held above every other.
    compact_on_top: bool,
}

impl Global for Kept {}

impl Kept {
    fn read(home: &Path) -> Self {
        let file: serde_json::Value = std::fs::read(home.join(edm_core::paths::WINDOW_SIZES))
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        Kept {
            sizes: serde_json::from_value(file["sizes"].clone()).unwrap_or_default(),
            complete_position: serde_json::from_value(file["complete_position"].clone())
                .ok()
                .flatten(),
            compact_on_top: file["compact_on_top"].as_bool().unwrap_or_default(),
        }
    }

    fn write(&self, home: &Path) {
        let json = serde_json::json!({
            "format": FORMAT,
            "sizes": self.sizes,
            "complete_position": self.complete_position,
            "compact_on_top": self.compact_on_top,
        });
        let _ = std::fs::create_dir_all(home);
        let file = home.join(edm_core::paths::WINDOW_SIZES);
        let _ = edm_core::write_atomic(&file, json.to_string().as_bytes());
    }

    /// `name`'s window is `now`, having opened at `opened`: kept once the person changed it.
    fn saw(&mut self, name: &str, opened: (f32, f32), now: (f32, f32)) {
        let moved = (opened.0 - now.0).abs() > 1.0 || (opened.1 - now.1).abs() > 1.0;
        if moved || self.sizes.contains_key(name) {
            self.sizes.insert(name.to_string(), now);
        }
    }
}

fn all(cx: &mut App) -> &mut Kept {
    if !cx.has_global::<Kept>() {
        cx.set_global(Kept::read(&edm_shell::settings::home()));
    }
    cx.global_mut::<Kept>()
}

/// The name `title`'s window is kept by, if it is.
pub fn named(title: &str) -> Option<&'static str> {
    TITLED
        .into_iter()
        .find(|name| edm_desktop_base::i18n::t(name) == title)
}

/// How large `name`'s window was left, no smaller than `least`; None where it never changed.
pub fn left(name: &str, least: Option<Size<Pixels>>, cx: &mut App) -> Option<Size<Pixels>> {
    let (width, height) = *all(cx).sizes.get(name)?;
    let wanted = gpui::size(zoom::px(width), zoom::px(height));
    Some(wanted.max(&least.unwrap_or(LEAST)))
}

/// The last position of the completion window and the display it was on.
pub fn position(name: &str, cx: &mut App) -> Option<(Point<Pixels>, Option<DisplayId>)> {
    if name != COMPLETE || crate::platform::ON_A_PHONE {
        return None;
    }
    let (x, y, display) = all(cx).complete_position?;
    Some((gpui::point(px(x), px(y)), display.map(DisplayId::from)))
}

/// Keeps the size of `name`'s window as the person changes it from `opened`.
pub fn watch<V: 'static>(
    name: &'static str,
    opened: Size<Pixels>,
    view: &Entity<V>,
    window: &mut Window,
    cx: &mut App,
) {
    // A phone's fills the screen.
    if crate::platform::ON_A_PHONE {
        return;
    }
    let points = |size: Size<Pixels>| {
        let one = zoom::of(1.0);
        (f32::from(size.width) / one, f32::from(size.height) / one)
    };
    let opened = points(opened);
    view.update(cx, |_, cx| {
        cx.observe_window_bounds(window, move |_, window, cx| {
            if let WindowBounds::Windowed(now) = window.window_bounds() {
                // macOS's has the system's title bar in it, which the size a window is opened
                // at leaves out: kept, each opening was a title bar taller (issue 423).
                let size = if cfg!(target_os = "macos") {
                    window.viewport_size()
                } else {
                    now.size
                };
                let position = (name == COMPLETE).then(|| {
                    (
                        f32::from(now.origin.x),
                        f32::from(now.origin.y),
                        window.display(cx).map(|display| display.id().into()),
                    )
                });
                let kept = all(cx);
                kept.saw(name, opened, points(size));
                if let Some(position) = position {
                    kept.complete_position = Some(position);
                }
            }
        })
        .detach();
    });
}

/// Whether the small progress window is held above every other: known once it was opened.
pub fn compact_on_top(cx: &App) -> bool {
    cx.try_global::<Kept>().is_some_and(|k| k.compact_on_top)
}

/// Holds the small progress window above every other from now on, or no longer.
pub fn set_compact_on_top(above: bool, cx: &mut App) {
    all(cx).compact_on_top = above;
}

/// Writes them for the next start, where a window was opened or kept.
pub fn keep(cx: &App) {
    if let Some(kept) = cx.try_global::<Kept>() {
        kept.write(&edm_shell::settings::home());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_keeps_the_size_it_was_given_and_an_untouched_one_keeps_none() {
        let home = tempfile::tempdir().unwrap();
        let mut kept = Kept::read(home.path());
        kept.saw("Options", (760.0, 560.0), (760.4, 560.0));
        assert!(kept.sizes.is_empty(), "opening it is no change");

        kept.saw("Options", (760.0, 560.0), (900.0, 700.0));
        kept.complete_position = Some((80.0, 120.0, Some(2)));
        kept.write(home.path());
        assert_eq!(Kept::read(home.path()), kept);

        // Put back to what it opened at: that is the choice now.
        kept.saw("Options", (760.0, 560.0), (760.0, 560.0));
        assert_eq!(kept.sizes["Options"], (760.0, 560.0));

        std::fs::write(home.path().join(edm_core::paths::WINDOW_SIZES), "{").unwrap();
        assert_eq!(Kept::read(home.path()), Kept::default());
    }
}
