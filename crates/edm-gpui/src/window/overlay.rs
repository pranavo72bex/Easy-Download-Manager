// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A dialog drawn inside EDM's window over its content, not as a window of its own: a card
//! centred over a dimmed window (the maintainer's design spec, 2026-12-14; Add URL first). The
//! window behind takes no click while it is open; Escape and the card's own
//! buttons close it. The port reads and clicks its words as a dialog's
//! (`Screens::overlay_open`). On a phone the card is a bottom sheet instead: across the screen's
//! foot, its top corners rounded and a handle over its title.

use gpui::{div, prelude::*, AnyView, App, Context, Entity, SharedString, WeakEntity, Window};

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
    /// The card's width, in points.
    pub(crate) width: f32,
}

impl Downloads {
    /// `overlay` drawn over the window, in front of what was there.
    pub(crate) fn open_overlay(
        &mut self,
        overlay: Overlay,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // One already open waits under it, its words still on record.
        if let Some(was) = self.layout.overlay.take() {
            self.layout.overlays_under.push(was);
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
        self.layout.overlay = self.layout.overlays_under.pop();
        window.focus(opener.as_ref().unwrap_or(&self.focus), cx);
        cx.notify();
    }

    /// The dimmed layer and its card, where a dialog is drawn over the window.
    pub(crate) fn overlay_layer(
        &self,
        theme: Theme,
        window: &Window,
    ) -> Option<gpui::Stateful<gpui::Div>> {
        let overlay = self.layout.overlay.as_ref()?;
        if crate::platform::ON_A_PHONE {
            return Some(sheet_layer(overlay, theme, window));
        }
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
                .p(px(CARD_PAD))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(overlay.width))
                        // Never wider than the window, less the layer's margin.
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

/// The card's header and footer heights and its sides' padding (the design spec: 48, 56, 20).
const CARD_HEAD: f32 = 48.0;
const CARD_FOOT: f32 = 56.0;
pub(crate) const CARD_PAD: f32 = 20.0;

/// A card's frame: its title and ✕ over `body`, the buttons (`foot`) in a quiet footer under a
/// hairline. `close` is what ✕ does (the dialog's Cancel).
pub(crate) fn card_frame<V: 'static>(
    id: &'static str,
    title: SharedString,
    body: impl IntoElement,
    foot: impl IntoElement,
    (theme, screen): (Theme, &Screen),
    cx: &mut Context<V>,
    close: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .map(crate::window::mirror::text)
        .flex()
        .flex_col()
        .w_full()
        .text_color(theme.text)
        .child(
            div()
                .h(px(CARD_HEAD))
                .px(px(CARD_PAD))
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(theme.separator)
                .child(
                    div()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(screen.label(title)),
                )
                .child(
                    div()
                        .id("card-close")
                        .p(px(crate::widgets::space::XS))
                        .rounded(px(crate::widgets::space::CORNER_S))
                        .hover(move |s| s.bg(theme.control))
                        .child(
                            gpui::svg()
                                .path("icons/close.svg")
                                .size(px(crate::widgets::native::ICON))
                                .text_color(theme.muted),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| close(this, window, cx))),
                ),
        )
        // The body is `native::body`, its own margin all round: a pad here doubled it.
        .child(body)
        .child(
            div()
                .min_h(px(CARD_FOOT))
                .px(px(CARD_PAD))
                // Room under stacked buttons (a narrow card's): the last sat on the card's edge.
                .py(px(crate::widgets::space::M))
                .flex()
                .items_center()
                .bg(theme.sidebar)
                .border_t_1()
                .border_color(theme.separator)
                .child(div().w_full().child(foot)),
        )
}

/// Opens a dialog as a card `width` points wide over EDM's main window: `build` makes its view
/// in that window, given whether it is drawn there (always here) and the record of its words.
pub(crate) fn open_card<V: Render + 'static>(
    view: WeakEntity<Downloads>,
    title: SharedString,
    width: f32,
    cx: &mut App,
    build: impl FnOnce(Screen, &mut Window, &mut App) -> Entity<V> + 'static,
) {
    let Some(downloads) = view.upgrade() else {
        return;
    };
    let list = downloads.clone();
    crate::window::list::bring_back(&downloads, cx, move |cx| {
        let main = list.read(cx).main_window();
        let _ = main.update(cx, |_, window, cx| {
            let opener = window.focused(cx);
            let screen = Screen::default();
            let made = build(screen.clone(), window, cx);
            let _ = view.update(cx, |downloads, cx| {
                downloads.open_overlay(
                    Overlay {
                        view: made.into(),
                        title,
                        screen,
                        opener,
                        width,
                    },
                    window,
                    cx,
                )
            });
        });
    });
}

/// The width a card `width` points wide lays its words out in, inside `window`: its own, or
/// the window's less the layer's margins where the window is narrower, less its padding.
pub(crate) fn inside_width(width: f32, window: &Window) -> f32 {
    let screen = f32::from(window.viewport_size().width) / crate::window::zoom::factor();
    // A phone's sheet is the screen's width, the card the window's less its margins.
    if crate::platform::ON_A_PHONE {
        return screen - 2.0 * CARD_PAD;
    }
    let room = screen - 2.0 * CARD_PAD;
    width.min(room) - 2.0 * CARD_PAD
}

/// A phone's sheet's top corners, in points (as the menus' sheets have them).
const SHEET_CORNER: f32 = crate::widgets::space::CORNER_L * 2.0;

/// On a phone, the dimmed layer with the dialog as a sheet up from the screen's foot, a handle
/// at its top, never above the top bar and clear of the system's bars.
fn sheet_layer(overlay: &Overlay, theme: Theme, window: &Window) -> gpui::Stateful<gpui::Div> {
    let safe = crate::window::safe::edges(window);
    let top = crate::window::titlebar::narrow_height() + f32::from(safe.top);
    div()
        .id("overlay")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .bg(gpui::rgba(DIM))
        .child(
            div()
                .id("overlay-sheet")
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .max_h(window.viewport_size().height - gpui::px(top))
                .pb(safe.bottom)
                .pl(safe.left)
                .pr(safe.right)
                .flex()
                .flex_col()
                .rounded_t(px(SHEET_CORNER))
                .border_t_1()
                .border_color(theme.separator)
                .bg(theme.window)
                .overflow_y_scroll()
                .child(
                    div()
                        .w_full()
                        .h(px(crate::widgets::bottomsheet::HANDLE_STRIP))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .items_center()
                        .child(
                            div()
                                .w(px(36.0))
                                .h(px(4.0))
                                .rounded_full()
                                .bg(theme.separator),
                        ),
                )
                .child(overlay.view.clone()),
        )
}
