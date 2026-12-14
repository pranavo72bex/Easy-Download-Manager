// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A dialog drawn inside EDM's window over its content, not as a window of its own: a card
//! centred over a dimmed window (the maintainer's design spec, 2026-12-14; Add URL first, gaps
//! row D6). The window behind takes no click while it is open; Escape and the card's own
//! buttons close it. The port reads and clicks its words as a dialog's
//! (`Screens::overlay_open`).

use gpui::{div, prelude::*, AnyView, Context, SharedString, Window};

use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The card's width, in points (the design spec's 480).
pub(crate) const CARD_WIDTH: f32 = 480.0;

/// The card's corners, in points (the design spec's 12).
const CARD_CORNER: f32 = 12.0;

/// The window behind dimmed: black at 35% (the design spec's backdrop).
const DIM: u32 = 0x0000_0059;

/// A dialog drawn in the window: its view, its title and the record of its words.
pub(crate) struct Overlay {
    pub(crate) view: AnyView,
    pub(crate) title: SharedString,
    pub(crate) screen: Screen,
    /// What had the keys before it opened, given them back as it closes.
    pub(crate) opener: Option<gpui::FocusHandle>,
}

impl Downloads {
    /// `overlay` drawn over the window, in front of what was there.
    pub(crate) fn open_overlay(
        &mut self,
        overlay: Overlay,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(was) = self.layout.overlay.take() {
            Screens::overlay_closed(&was.screen, cx);
        }
        window.activate_window();
        Screens::overlay_open(
            window.window_handle(),
            overlay.screen.clone(),
            overlay.title.clone(),
            cx,
        );
        self.layout.overlay = Some(overlay);
        cx.notify();
    }

    /// The dialog drawn over the window gone, and the keys back with the list.
    pub(crate) fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let opener = self.layout.overlay.take().and_then(|was| {
            Screens::overlay_closed(&was.screen, cx);
            was.opener
        });
        window.focus(opener.as_ref().unwrap_or(&self.focus), cx);
        cx.notify();
    }

    /// The dimmed layer and its card, where a dialog is drawn over the window.
    pub(crate) fn overlay_layer(&self, theme: Theme) -> Option<gpui::Stateful<gpui::Div>> {
        let overlay = self.layout.overlay.as_ref()?;
        Some(
            div()
                .id("overlay")
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                // Nothing behind takes a click or the pointer's hover.
                .occlude()
                .bg(gpui::rgba(DIM))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(CARD_WIDTH))
                        .max_w_full()
                        .max_h_full()
                        .rounded(px(CARD_CORNER))
                        .border_1()
                        .border_color(theme.separator)
                        .bg(theme.window)
                        .overflow_hidden()
                        .child(overlay.view.clone()),
                ),
        )
    }
}
