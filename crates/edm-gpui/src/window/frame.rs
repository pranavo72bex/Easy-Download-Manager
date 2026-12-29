// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The main window comes back where and as large as it was left, zoomed if
//! it was, as a Mac's windows do. The frame is kept in `window.json` in
//! EDM's home, so a run on a home of its own (`EDM_HOME`: a test, a check) keeps its own and
//! starts as a fresh install does. The frame is kept with the display it
//! was on, since macOS counts a window's frame from its own display's
//! corner, and the window opens on that display again; one unplugged
//! since, or a frame no longer on it, is not used: the window opens in
//! the middle of the main display.
//!
//! On Linux the desktop places the window, so only its size and whether it
//! was zoomed come back (`DESKTOP_PLACES_IT`): Wayland tells a program no
//! position, and on X11 the one GPUI has is its drawing area's (or counted
//! from the desktop's frame round it), which, asked for again, puts the
//! frame there and the window a title bar lower at each start.

use std::path::Path;

use edm_desktop_base::frame as file;
use gpui::{point, px, size, Bounds, Pixels, Size, WindowBounds};

/// The frame kept at the last quit, and the display it was on, if there is
/// one that reads.
pub fn kept(home: &Path) -> Option<(WindowBounds, Option<u64>)> {
    let kept = file::kept(home)?;
    let bounds = Bounds::new(
        point(px(kept.x), px(kept.y)),
        size(px(kept.width), px(kept.height)),
    );
    let bounds = if kept.zoomed {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    };
    Some((bounds, kept.display))
}

/// Keeps `bounds` on `display` for the next start.
pub fn keep(home: &Path, bounds: WindowBounds, display: Option<u64>) {
    // Full screen comes back as the window it was in, not full screen
    // at once: a Space of its own at launch surprised more than it
    // helped.
    let frame = bounds.get_bounds();
    file::keep(
        home,
        &file::Frame {
            x: f32::from(frame.origin.x),
            y: f32::from(frame.origin.y),
            width: f32::from(frame.size.width),
            height: f32::from(frame.size.height),
            zoomed: matches!(bounds, WindowBounds::Maximized(_)),
            display,
        },
    );
}

/// Whether the desktop, not EDM, says where the window opens: Linux's.
pub const DESKTOP_PLACES_IT: bool = cfg!(not(any(target_os = "macos", windows)));

/// `kept` as large as it was, zoomed if it was, in the middle of `display`:
/// where the desktop places windows. None where it is smaller than `least`.
pub fn sized(
    kept: WindowBounds,
    display: Bounds<Pixels>,
    least: Size<Pixels>,
) -> Option<WindowBounds> {
    let frame = kept.get_bounds();
    if frame.size.width < least.width || frame.size.height < least.height {
        return None;
    }
    let middle = Bounds::centered_at(display.center(), frame.size);
    Some(match kept {
        WindowBounds::Maximized(_) => WindowBounds::Maximized(middle),
        WindowBounds::Windowed(_) | WindowBounds::Fullscreen(_) => WindowBounds::Windowed(middle),
    })
}

/// `kept`, where its title bar is still on the display it was on (of
/// `displays`, each its id and bounds; the first where none was kept) and
/// it is at least `least` in size; none otherwise.
pub fn on_a_display(
    kept: WindowBounds,
    display: Option<u64>,
    displays: &[(u64, Bounds<Pixels>)],
    least: Size<Pixels>,
) -> Option<WindowBounds> {
    let on = match display {
        Some(id) => displays.iter().find(|(d, _)| *d == id)?.1,
        None => displays.first()?.1,
    };
    let frame = kept.get_bounds();
    if frame.size.width < least.width || frame.size.height < least.height {
        return None;
    }
    // The middle of its title bar, where a person takes hold of it.
    let grip = point(
        frame.origin.x + frame.size.width / 2.0,
        frame.origin.y + px(12.0),
    );
    on.contains(&grip).then_some(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    #[test]
    fn a_frame_off_every_display_or_too_small_is_not_used() {
        let screens = [
            (1, frame(0.0, 0.0, 1440.0, 900.0)),
            (2, frame(0.0, 0.0, 2560.0, 1440.0)),
        ];
        let least = size(px(640.0), px(400.0));
        let here = WindowBounds::Windowed(frame(100.0, 100.0, 900.0, 600.0));
        assert_eq!(on_a_display(here, Some(1), &screens, least), Some(here));
        // Far along the big display: kept there, not on the laptop's.
        let far = WindowBounds::Windowed(frame(1800.0, 100.0, 700.0, 600.0));
        assert_eq!(on_a_display(far, Some(2), &screens, least), Some(far));
        assert_eq!(on_a_display(far, Some(1), &screens, least), None);
        // A display unplugged since.
        assert_eq!(on_a_display(here, Some(9), &screens, least), None);
        let small = WindowBounds::Windowed(frame(100.0, 100.0, 300.0, 200.0));
        assert_eq!(on_a_display(small, Some(1), &screens, least), None);
    }

    #[test]
    fn where_the_desktop_places_it_only_the_size_and_zoom_come_back() {
        let display = frame(0.0, 0.0, 1920.0, 1080.0);
        let least = size(px(640.0), px(400.0));
        // A position counted from the desktop's frame, or its drawing area's:
        // not asked for again.
        let left = WindowBounds::Windowed(frame(3.0, 37.0, 900.0, 600.0));
        assert_eq!(
            sized(left, display, least),
            Some(WindowBounds::Windowed(frame(510.0, 240.0, 900.0, 600.0)))
        );
        let zoomed = WindowBounds::Maximized(frame(0.0, 0.0, 1000.0, 800.0));
        assert_eq!(
            sized(zoomed, display, least),
            Some(WindowBounds::Maximized(frame(460.0, 140.0, 1000.0, 800.0)))
        );
        let small = WindowBounds::Windowed(frame(0.0, 0.0, 300.0, 200.0));
        assert_eq!(sized(small, display, least), None);
    }

    /// A run with a home of its own (`EDM_HOME`) keeps its frame there, and
    /// another home starts as a fresh install does.
    #[test]
    fn a_run_with_its_own_home_keeps_its_window_frame_there() {
        let (home, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let windowed = WindowBounds::Windowed(frame(120.0, 80.0, 900.0, 600.0));
        keep(home.path(), windowed, Some(3));
        assert_eq!(kept(home.path()), Some((windowed, Some(3))));
        let zoomed = WindowBounds::Maximized(frame(0.0, 25.0, 1440.0, 875.0));
        keep(home.path(), zoomed, None);
        assert_eq!(kept(home.path()), Some((zoomed, None)));
        let full = WindowBounds::Fullscreen(frame(120.0, 80.0, 900.0, 600.0));
        keep(home.path(), full, None);
        assert_eq!(kept(home.path()), Some((windowed, None)));
        assert_eq!(kept(other.path()), None);
    }
}
