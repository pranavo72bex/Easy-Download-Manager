// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window comes back where and as large as it was left (`edm_desktop_base::frame`). Blood
//! counts a Mac window from its bottom-left corner, upwards from the bottom of the main display;
//! `window.json` counts from the top-left corner of the window's own display.

use std::sync::Mutex;

use edm_desktop_base::frame::{self, Frame};

/// As the Rust window's least size (`edm-gpui`'s `where_it_opens`).
const LEAST: (f32, f32) = (360.0, 400.0);

/// A display: its number, and its left, top, width and height, the main one's corner being 0, 0.
type Display = (u64, [f32; 4]);

/// The window as it last stood, not in full screen.
static STOOD: Mutex<Option<Frame>> = Mutex::new(None);

/// Writes where the window was left into `out`: x, y, width and height, as Blood counts them.
/// Returns 0 for nothing to use, 1 for the size alone, 2 for the place too.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_frame_read(out: *mut f32, room: usize) -> i32 {
    let result = std::panic::catch_unwind(|| {
        if out.is_null() || room < 4 {
            return 0;
        }
        let Some(kept) = frame::kept(&edm_shell::settings::home()) else {
            return 0;
        };
        let Some((at, size)) = to_blood(&kept, displays().as_deref()) else {
            return 0;
        };
        let (x, y) = at.unwrap_or_default();
        let said = [x, y, size.0, size.1];
        // SAFETY: `out` is not null and has room for the four, by the check above.
        unsafe { std::ptr::copy_nonoverlapping(said.as_ptr(), out, said.len()) };
        if at.is_some() {
            2
        } else {
            1
        }
    });
    result.unwrap_or(0)
}

/// Remembers where the window stands, as Blood counts it. Written as the window closes.
#[no_mangle]
pub extern "C" fn edm_window_frame_stands(x: f32, y: f32, width: f32, height: f32) {
    let _ = std::panic::catch_unwind(|| {
        if let Some(stands) = from_blood([x, y, width, height], displays().as_deref()) {
            *edm_core::lock(&STOOD) = Some(stands);
        }
    });
}

/// Keeps where the window last stood. One not moved keeps the file as it is, with the zoom that
/// Blood does not know of.
pub(crate) fn keep() {
    let Some(stood) = edm_core::lock(&STOOD).take() else {
        return;
    };
    let home = edm_shell::settings::home();
    let same = frame::kept(&home).is_some_and(|kept| {
        kept.display == stood.display
            && [
                (kept.x, stood.x),
                (kept.y, stood.y),
                (kept.width, stood.width),
                (kept.height, stood.height),
            ]
            .iter()
            .all(|(a, b)| (a - b).abs() < 1.0)
    });
    if !same {
        frame::keep(&home, &stood);
    }
}

type Placed = (Option<(f32, f32)>, (f32, f32));

/// `kept` as Blood counts it. `displays` is None where the system does not number them for EDM.
fn to_blood(kept: &Frame, displays: Option<&[Display]>) -> Option<Placed> {
    let size = (kept.width, kept.height);
    if size.0 < LEAST.0 || size.1 < LEAST.1 {
        return None;
    }
    let Some(displays) = displays else {
        // Linux's desktop places the window.
        return Some((cfg!(windows).then_some((kept.x, kept.y)), size));
    };
    let main = displays.first()?;
    let (_, [left, top, width, height]) = match kept.display {
        Some(id) => displays.iter().find(|(d, _)| *d == id)?,
        None => main,
    };
    // The middle of its title bar, where a person takes hold of it.
    let (grip_x, grip_y) = (kept.x + kept.width / 2.0, kept.y + 12.0);
    if !(0.0..*width).contains(&grip_x) || !(0.0..*height).contains(&grip_y) {
        return None;
    }
    let up = main.1[3] - (top + kept.y + kept.height);
    Some((Some((left + kept.x, up)), size))
}

/// Where the window stands as `window.json` counts it; None in full screen.
fn from_blood([x, y, width, height]: [f32; 4], displays: Option<&[Display]>) -> Option<Frame> {
    if ![x, y, width, height].iter().all(|n| n.is_finite()) {
        return None;
    }
    let mut frame = Frame {
        x,
        y,
        width,
        height,
        zoomed: false,
        display: None,
    };
    let Some(displays) = displays else {
        return Some(frame);
    };
    let main = displays.first()?;
    let from_top = main.1[3] - (y + height);
    let (grip_x, grip_y) = (x + width / 2.0, from_top + 12.0);
    let (id, [left, top, wide, high]) = displays
        .iter()
        .find(|(_, [l, t, w, h])| (*l..l + w).contains(&grip_x) && (*t..t + h).contains(&grip_y))
        .unwrap_or(main);
    if width >= *wide && height >= *high {
        return None;
    }
    frame.x = x - left;
    frame.y = from_top - top;
    frame.display = Some(*id);
    Some(frame)
}

/// The Mac's displays, the main one first.
#[cfg(target_os = "macos")]
fn displays() -> Option<Vec<Display>> {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGGetActiveDisplayList(room: u32, ids: *mut u32, count: *mut u32) -> i32;
        fn CGDisplayBounds(id: u32) -> Rect;
    }
    let (mut ids, mut count) = ([0u32; 16], 0u32);
    // SAFETY: `ids` has room for the 16 asked for, and both outlive the call.
    if unsafe { CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut count) } != 0 {
        return Some(Vec::new());
    }
    Some(
        ids.iter()
            .take(count as usize)
            .map(|id| {
                // SAFETY: takes any number, and answers an empty rectangle for one unplugged.
                let b = unsafe { CGDisplayBounds(*id) };
                let sides = [b.x, b.y, b.width, b.height].map(|side| side as f32);
                (u64::from(*id), sides)
            })
            .collect(),
    )
}

#[cfg(not(target_os = "macos"))]
fn displays() -> Option<Vec<Display>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A laptop's display, and a larger one to its right that stands 200 higher.
    const TWO: &[Display] = &[
        (1, [0.0, 0.0, 1440.0, 900.0]),
        (2, [1440.0, -200.0, 2560.0, 1440.0]),
    ];

    fn frame(x: f32, y: f32, display: u64) -> Frame {
        Frame {
            x,
            y,
            width: 900.0,
            height: 600.0,
            zoomed: false,
            display: Some(display),
        }
    }

    #[test]
    fn a_frame_is_counted_from_the_other_corner_and_back() {
        // 100 from the top and 600 high on 900: its bottom is 200 up.
        let here = frame(120.0, 100.0, 1);
        let there = frame(1500.0, 100.0, 2);
        for (kept, at) in [(here, (120.0, 200.0)), (there, (2940.0, 400.0))] {
            let size = (900.0, 600.0);
            assert_eq!(to_blood(&kept, Some(TWO)), Some((Some(at), size)));
            assert_eq!(
                from_blood([at.0, at.1, size.0, size.1], Some(TWO)),
                Some(kept)
            );
        }
    }

    #[test]
    fn a_frame_off_its_display_or_too_small_is_not_used() {
        assert_eq!(to_blood(&frame(1500.0, 100.0, 1), Some(TWO)), None);
        assert_eq!(to_blood(&frame(100.0, 100.0, 9), Some(TWO)), None);
        let small = Frame {
            width: 300.0,
            ..frame(0.0, 0.0, 1)
        };
        assert_eq!(to_blood(&small, Some(TWO)), None);
        // Full screen is not a place to come back to.
        assert_eq!(from_blood([0.0, 0.0, 1440.0, 900.0], Some(TWO)), None);
    }
}
