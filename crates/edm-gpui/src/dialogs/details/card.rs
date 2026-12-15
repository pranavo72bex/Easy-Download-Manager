// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Download details as a card over EDM's window (gaps row D15).

use super::*;

/// Download details' card's width over EDM's window (gaps row D15).
pub(crate) const DETAILS_CARD: f32 = 600.0;

impl Details {
    /// The dialog as a card over EDM's window (the design spec, gaps row D15): its fields
    /// scrolling under its heading where the window is short, its buttons in the card's foot.
    pub(super) fn card(
        &mut self,
        body: gpui::Div,
        foot: gpui::Div,
        theme: Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let screen = self.screen.clone();
        let tall = f32::from(window.viewport_size().height) / crate::window::zoom::factor();
        let body = div()
            .id("details-fields")
            .max_h(px((tall - 200.0).max(160.0)))
            .overflow_y_scroll()
            .child(body);
        crate::window::overlay::card_frame(
            "download-details",
            t("Download details").into(),
            body,
            foot,
            (theme, &screen),
            cx,
            |this: &mut Self, window, cx| this.cancel(window, cx),
        )
        .track_focus(&self.focus)
        .on_action(cx.listener(|this, pick: &Pick, window, cx| this.pick(pick, window, cx)))
        .on_action(
            cx.listener(|this, _: &crate::window::menus::Dismiss, window, cx| {
                if !crate::widgets::popup::close_picking_in(window, cx) {
                    this.cancel(window, cx);
                }
            }),
        )
        .on_action(
            cx.listener(|this, _: &crate::window::menus::Confirm, window, cx| {
                if crate::widgets::native::return_is_default(window, Some(&this.focus), cx) {
                    this.add(false, window, cx);
                }
            }),
        )
    }
}
