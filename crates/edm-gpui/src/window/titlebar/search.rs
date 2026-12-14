// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The toolbar's search field (issue 366), narrowing the list as one types.

#[allow(clippy::wildcard_imports)]
use super::*;
/// The search box's height, as tall as the toolbar's buttons, and its width at the toolbar's
/// start (the maintainer's reference, 2026-12-14).
const BOX_HEIGHT: f32 = crate::widgets::space::PILL_HEIGHT;
pub(crate) const BOX_OPEN: f32 = 280.0;
/// Its corners (a bar button's, shut), its focus ring's distance outside it, and its clear
/// button's target.
const BOX_CORNER: f32 = BAR_CORNER;
const RING_OUT: f32 = space::XXS;
const CLEAR_TARGET: f32 = 24.0;

/// The search box, `width` points on screen wide, or the room it is given where none.
/// Whether the search box has the keyboard.
pub(crate) fn search_focused(view: &Downloads, window: &Window, cx: &Context<Downloads>) -> bool {
    gpui::Focusable::focus_handle(view.list.filter.read(cx), cx).contains_focused(window, cx)
}

pub(crate) fn search_box(
    view: &Downloads,
    width: Option<f32>,
    shut: bool,
    focused: bool,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> gpui::Stateful<gpui::Div> {
    let searching = !view.list.filter.read(cx).value().trim().is_empty();
    let shown = view.list.shown.len();
    div()
        .id("search")
        // Escape in the box clears it and gives the keyboard back to
        // the list.
        .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                // At a phone's width, the box closed as well (gaps row N7).
                view.layout.narrow.searching = false;
                view.clear_filter(window, cx);
                window.focus(&view.focus, cx);
                cx.stop_propagation();
            }
        }))
        .map(|d| match width {
            Some(width) => d.w(gpui::px(width)),
            None => d.flex_1().min_w_0(),
        })
        .h(px(BOX_HEIGHT))
        .relative()
        .flex()
        .items_center()
        .gap(px(if shut { 0.0 } else { space::S }))
        .px(px(space::M))
        .rounded(px(BOX_CORNER))
        .border_1()
        .border_color(theme.separator)
        .bg(theme.stripe)
        // Ringed while it has the keyboard, 2 points outside its edge as every control's ring is
        // (`native::ringed`), its corners following the box's (better-ui: outer = inner + gap):
        // the edge's colour alone, 1 point, barely said where the keys go.
        .when(focused, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(-RING_OUT))
                    .left(px(-RING_OUT))
                    .right(px(-RING_OUT))
                    .bottom(px(-RING_OUT))
                    .rounded(px(BOX_CORNER + RING_OUT))
                    .border_2()
                    .border_color(theme.ring(false)),
            )
        })
        // The magnifier at the left, as the system's search fields
        // and the editor's command centre draw it.
        .child(
            svg()
                .path("icons/search.svg")
                // A toolbar button's picture shut (the toolbar's own 18); open, a picture beside
                // body text (16, about the words' size: at 12 it was smaller than the letters
                // beside it, better-ui's 1 to 1.25 times).
                .size(px(if shut {
                    native::ICON_TOOL
                } else {
                    native::ICON
                }))
                .flex_none()
                // Shut, a button's picture in the text's colour as the toolbar's and the side
                // panel's switch: in the secondary colour it read as greyed. Open, the field's
                // hint in the secondary colour, as a search field's.
                .text_color(if shut { theme.text } else { theme.muted }),
        )
        .child(
            // Shut, the field takes no room and shows nothing: its words' first letter stood
            // beside the magnifier. It stays in the window, where Find gives it the keys.
            div()
                .flex_1()
                .min_w_0()
                .when(shut, |d| d.flex_none().w_0().invisible())
                .child(
                    gpui::Styled::h(
                        Input::new(&view.list.filter)
                            .appearance(false)
                            .aria_label(t("Filter")),
                        px(BOX_HEIGHT - 2.0),
                    )
                    .text_size(px(native::TEXT))
                    .px(px(0.0)),
                ),
        )
        // How many rows the words leave, and a way to clear them.
        .when(searching, |d| {
            d.child(
                div()
                    .flex_none()
                    .text_size(px(native::SMALL_TEXT))
                    .text_color(theme.muted)
                    .child(screen.label(tn("{} shown||{} shown", shown as u64, &[&shown]))),
            )
            .child(
                // Its target 24 points (WCAG 2.2, 2.5.8), the drawn circle 16 inside it: at 16
                // the whole target was the circle.
                div()
                    .id("clear-filter")
                    .role(Role::Button)
                    .aria_label(t("Clear"))
                    .flex_none()
                    .size(px(CLEAR_TARGET))
                    .mr(px(-space::XS))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(
                        div()
                            .size(px(native::ICON))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme.muted)
                            // A drawn mark named by what it does, not the font's "✕" (E41).
                            .child(screen.mark(
                                t("Clear"),
                                native::icon("icons/close.svg", native::MARK_TEXT, theme.window),
                            )),
                    )
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.clear_filter(window, cx);
                    })),
            )
        })
}
