// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The window's motion, one set of curves and lengths for every bar, panel and sheet (the
//! maintainer's animation reference, 2026-12-14): a fill glides out on a quick ease, a sheen
//! sweeps on the standard curve, a finished bar springs.

use std::time::Duration;

/// A cubic Bézier easing, as CSS's `cubic-bezier(x1, y1, x2, y2)`.
#[derive(Clone, Copy)]
pub struct Curve(pub f32, pub f32, pub f32, pub f32);

/// A fill and a panel's glide: `cubic-bezier(0.22, 1, 0.36, 1)`.
pub const OUT: Curve = Curve(0.22, 1.0, 0.36, 1.0);

/// How long the side panel takes to open from its rail or shut to it.
pub const PANEL: Duration = Duration::from_millis(240);

impl Curve {
    /// The curve's value `t` (0 to 1) of the way through its time.
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t == 0.0 || t == 1.0 {
            return t;
        }
        let Curve(x1, y1, x2, y2) = self;
        let bez = |a: f32, b: f32, s: f32| {
            let u = 1.0 - s;
            3.0 * u * u * s * a + 3.0 * u * s * s * b + s * s * s
        };
        let slope = |a: f32, b: f32, s: f32| {
            let u = 1.0 - s;
            3.0 * u * u * a + 6.0 * u * s * (b - a) + 3.0 * s * s * (1.0 - b)
        };
        // The curve's own parameter whose x is `t`: Newton's steps, then halving where the
        // slope is too flat for them.
        let mut s = t;
        for _ in 0..8 {
            let d = slope(x1, x2, s);
            if d.abs() < 1e-5 {
                break;
            }
            s = (s - (bez(x1, x2, s) - t) / d).clamp(0.0, 1.0);
        }
        if (bez(x1, x2, s) - t).abs() > 1e-3 {
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..30 {
                s = (lo + hi) / 2.0;
                if bez(x1, x2, s) < t {
                    lo = s;
                } else {
                    hi = s;
                }
            }
        }
        bez(y1, y2, s)
    }

    /// The curve's value `elapsed` into a motion `length` long.
    pub fn after(self, elapsed: Duration, length: Duration) -> f32 {
        self.at(elapsed.as_secs_f32() / length.as_secs_f32())
    }
}

/// A short motion's frames (a glide, a pop): 60 a second, for its quarter second alone.
pub const QUICK: Duration = Duration::from_millis(16);

/// Asks for the window to be drawn again `every` from now, for as long as this is drawn.
pub fn next_frame(every: Duration) -> impl gpui::IntoElement {
    use gpui::Styled;
    thread_local! {
        static DUE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    gpui::canvas(
        move |_, window, cx| {
            // One frame asked for however many things move.
            if DUE.get() {
                return;
            }
            DUE.set(true);
            // Asked for again however this ends: a window closed before the frame drops it.
            struct Due;
            impl Drop for Due {
                fn drop(&mut self) {
                    DUE.set(false);
                }
            }
            let due = Due;
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(every).await;
                    drop(due);
                    let _ = cx.update(|window, _| window.refresh());
                })
                .detach();
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curves_start_and_end_where_css_does() {
        assert_eq!(OUT.at(0.0), 0.0);
        assert_eq!(OUT.at(1.0), 1.0);
        // The quick ease is most of the way in its first third.
        assert!(OUT.at(0.3) > 0.75, "{}", OUT.at(0.3));
    }
}
