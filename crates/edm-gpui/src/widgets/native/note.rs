// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A section's heading, words under a control, and a dialog's failure note that a screen
//! reader hears.

use gpui::{div, prelude::*, Div, FontWeight, SharedString, Stateful};

use super::SMALL_TEXT;
use crate::widgets::space;
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// Words said under a control, or of a warning: the small system size. Free to be narrower
/// than its one line, so beside a form's labels it wraps at the window's edge (Back up's
/// opening words ran off it).
pub fn note(words: impl Into<SharedString>, color: gpui::Rgba, screen: &Screen) -> Div {
    div()
        .min_w_0()
        .text_size(px(SMALL_TEXT))
        .text_color(color)
        .child(screen.label(words))
}

/// `note` held to a readable measure, about 75 letters of the small size (`better-typography`):
/// across a wide page (Options') a note ran to 110 and the eye lost its line. From the leading
/// edge, at the right where the window is mirrored. Not for a dialog's own warning, whose room
/// is kept for its one line (Add URL's, over its buttons).
pub fn measured(note: Div) -> Div {
    note.max_w(px(NOTE_MEASURE))
        .when(crate::window::mirror::rtl(), |n| n.ml_auto())
}

/// A note's widest, in points: about 75 letters of `SMALL_TEXT`.
pub const NOTE_MEASURE: f32 = 480.0;

/// How much nearer what it explains a hint stands than one row to the next, and the room it
/// leaves after itself: the row and its hint one unit, the next row apart from both.
pub const HINT_PULL: f32 = super::ROW_GAP - space::XXS;
pub(crate) const AFTER_HINT: f32 = space::XS;

/// What the row above it means, in the hint's colour, close under that row in a column whose
/// rows stand `ROW_GAP` apart (Options' pages, the Scheduler's hours): at a row's gap a hint stood
/// midway between what it explains and the next row. Under a field in a form, `hint_under`.
pub fn hint(words: impl Into<SharedString>, theme: Theme, screen: &Screen) -> Div {
    measured(note(words, theme.muted, screen))
        .mt(px(-HINT_PULL))
        .mb(px(AFTER_HINT))
}

/// A dialog's failure note, said to a screen reader as it appears: a polite
/// live region that is always there, nameless and of no room while there is nothing to say,
/// so the system hears its name change rather than a node arrive. Pressing OK on a dialog that
/// refused made no sound.
pub fn says(
    id: impl Into<gpui::ElementId>,
    words: Option<SharedString>,
    theme: Theme,
    screen: &Screen,
) -> Stateful<Div> {
    said(id, words, theme.warning, screen)
}

/// [`says`] in `color`, for a dialog that has good news to say too.
pub fn said(
    id: impl Into<gpui::ElementId>,
    words: Option<SharedString>,
    color: gpui::Rgba,
    screen: &Screen,
) -> Stateful<Div> {
    let region = div().id(id);
    match words {
        Some(words) => region.child(note(words, color, screen)),
        // Out of the flow, so a column's gap is not put beside it.
        None => region.absolute().size(px(1.0)),
    }
}

/// A section's heading, one kind in every dialog and page, on a phone as on a
/// computer: semibold in the text's colour, one gap above it. Options, Statistics, the
/// Scheduler, Save to and the playlist each drew their own, with four top gaps among them; and
/// a phone's was smaller and in the accent's shade, which marks only the default button, what is
/// chosen and progress, so a phone's page read as another design.
pub fn heading(words: impl Into<SharedString>, theme: Theme, screen: &Screen) -> Div {
    div()
        // Its section a group of its own: twice a row's gap and more above it, and nearer the
        // first row under it than the rows are to each other (`better-layout`: a group apart
        // by space). At 10 above and the column's 8 below it stood midway between sections.
        // A phone's rows stand further apart already (`ROW_GAP`), so less is added above it.
        .mt(px(super::on_a_phone(space::XL, space::XXL)))
        .mb(px(-space::XS))
        .font_weight(FontWeight::SEMIBOLD)
        // On a phone a heading is set apart by its size and colour, as the drawer's
        // "Categories" is: Android's font draws no semibold, and "Appearance" stood as one more
        // setting among its own (unslop review on the emulator, 2026-11-27).
        .when(crate::platform::ON_A_PHONE, |h| {
            h.text_size(px(super::SMALL_TEXT))
        })
        .text_color(if crate::platform::ON_A_PHONE {
            theme.muted
        } else {
            theme.text
        })
        .child(screen.label(words))
}

/// `words` on one line, cut where they do not fit (in the middle for a path or an address,
/// `middle`, so its ending stays), and read whole on hover, as the list's cells are: a cut name or
/// path had no way to be read.
pub fn cut(
    id: impl Into<gpui::ElementId>,
    words: impl Into<SharedString>,
    middle: bool,
    screen: &Screen,
) -> Stateful<Div> {
    let words: SharedString = words.into();
    let whole = words.clone();
    div()
        .id(id)
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .map(|d| {
            if middle {
                d.text_ellipsis_middle()
            } else {
                d.text_ellipsis()
            }
        })
        .tooltip(move |window, cx| {
            gpui_component::tooltip::Tooltip::new(whole.clone()).build(window, cx)
        })
        .child(screen.label(words))
}
