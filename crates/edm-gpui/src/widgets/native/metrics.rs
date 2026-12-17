// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A control's sizes in one table, keyed by the pointer (a finger or a mouse) and the width
//! class. The constants of `native` (`CONTROL`, `TEXT`, `MARGIN` and the rest)
//! are read from it at the build's pointer, so there is one place a size is set and a test
//! holds the others to it; a control that must follow the pointer or the width while the
//! window runs asks [`Metrics::of`] with what it sees (a window's width, `last_input_was_touch`)
//! rather than a build-time switch.

use super::pick;
use crate::widgets::space;

/// What points at the window: a finger reads its text at arm's length and needs a target of
/// 48 points; a mouse points finely.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    /// A mouse, a pen or a touchpad.
    Mouse,
    /// A finger.
    Finger,
}

/// How much width a window has (a phone's under 600 points, a computer's wider).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Width {
    /// A phone held upright: under 600 points.
    Compact,
    /// A computer's window.
    Expanded,
}

/// The sizes of one pointer in one width class, in points at 100%.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// The body text.
    pub text: f32,
    /// What is said under a control.
    pub small_text: f32,
    /// A check box's tick.
    pub tick_text: f32,
    /// A regular control's height: a field, a push button, a pop-up.
    pub control: f32,
    /// From the window's edges to what it holds.
    pub margin: f32,
    /// Between one row of a form and the next.
    pub row_gap: f32,
    /// A push button's narrowest.
    pub button_min: f32,
    /// A control's corners.
    pub radius: f32,
    /// A phone's picture on a card or a sheet's line.
    pub icon_large: f32,
}

impl Metrics {
    /// The sizes for `pointer` in a window of class `width`. A mouse's are each system's own
    /// (`pick`); the width class changes none of them yet, and is in the key so one that has to
    /// (a tablet's wider margin) is a row here and not a new switch.
    #[must_use]
    pub const fn of(pointer: Pointer, _width: Width) -> Metrics {
        match pointer {
            Pointer::Finger => Metrics {
                // Material's body and supporting text (the maintainer, 2026-12-17: "make
                // fontsize proper for mobile").
                text: 14.0,
                small_text: 12.0,
                tick_text: 15.0,
                control: space::TOUCH,
                margin: 16.0,
                row_gap: 14.0,
                button_min: 64.0,
                radius: 10.0,
                icon_large: 24.0,
            },
            Pointer::Mouse => Metrics {
                text: pick(13.0, 14.0, 14.0),
                small_text: pick(11.0, 12.0, 12.0),
                tick_text: 10.0,
                control: pick(24.0, 32.0, 34.0),
                margin: pick(20.0, 24.0, 18.0),
                row_gap: pick(8.0, 8.0, 10.0),
                button_min: pick(80.0, 120.0, 80.0),
                radius: pick(5.0, 4.0, 6.0),
                icon_large: 20.0,
            },
        }
    }

    /// The sizes this build is made for: a finger's on a phone, a mouse's elsewhere. What
    /// `native`'s constants are read from.
    #[must_use]
    pub const fn built() -> Metrics {
        if crate::platform::ON_A_PHONE {
            Metrics::of(Pointer::Finger, Width::Compact)
        } else {
            Metrics::of(Pointer::Mouse, Width::Expanded)
        }
    }

    /// The pointer a window's last input says: a finger where it was a touch.
    #[must_use]
    pub fn pointer_of(window: &gpui::Window) -> Pointer {
        if crate::platform::ON_A_PHONE || window.last_input_was_touch() {
            Pointer::Finger
        } else {
            Pointer::Mouse
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The constants everything is drawn with are the table's row for this build.
    #[test]
    fn the_constants_are_the_tables_row() {
        let built = Metrics::built();
        assert_eq!(super::super::TEXT, built.text);
        assert_eq!(super::super::SMALL_TEXT, built.small_text);
        assert_eq!(super::super::CONTROL, built.control);
        assert_eq!(super::super::MARGIN, built.margin);
        assert_eq!(super::super::ROW_GAP, built.row_gap);
        assert_eq!(super::super::BUTTON_MIN, built.button_min);
        assert_eq!(super::super::RADIUS, built.radius);
    }

    /// A finger's controls are never smaller than a finger's least target, and never smaller
    /// than a mouse's, in any width class.
    #[test]
    fn a_fingers_controls_are_a_fingers_size() {
        for width in [Width::Compact, Width::Expanded] {
            let finger = Metrics::of(Pointer::Finger, width);
            let mouse = Metrics::of(Pointer::Mouse, width);
            assert!(finger.control >= space::TOUCH, "{width:?}");
            assert!(finger.control >= mouse.control, "{width:?}");
            assert!(finger.text >= mouse.text, "{width:?}");
            assert!(finger.button_min <= mouse.button_min || finger.control >= 44.0);
        }
    }
}
