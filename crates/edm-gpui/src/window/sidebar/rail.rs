// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The side panel shut: a rail of the places' pictures alone, each named on hover, the chosen
//! one lit, Options' gear at its foot (the maintainer, 2026-12-14: "Sidebar should show icon by
//! default and when click on side menu toggle it shows the full").

use super::*;

/// The rail's width, in points: a 36-point button with its margins.
pub(crate) const RAIL: f32 = 52.0;

/// A rail button's side, in points.
const BUTTON: f32 = 36.0;

/// The hairline parting two groups: its length and its thickness, in points.
const PART: f32 = 24.0;
const HAIRLINE: f32 = 1.0;

/// A rail button's corner and picture, in points.
const CORNER: f32 = 8.0;
const PICTURE: f32 = 18.0;

/// The side panel shut to its pictures.
pub fn rail(
    view: &Downloads,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> impl IntoElement {
    let chosen = view.list.place.clone();
    let mut buttons = Vec::new();
    // A picture is shown once: a place whose picture is already on the rail (a second queue, a
    // second category of the user's own) goes under one "More places" button, named in the panel.
    let mut seen = Vec::new();
    let mut folded_lit = false;
    let mut folded = 0;
    for (i, (heading, place, label)) in places(view).into_iter().enumerate() {
        let picture = picture(&place);
        if seen.contains(&picture) {
            folded += 1;
            folded_lit |= place == chosen;
            continue;
        }
        seen.push(picture);
        // A hairline where a group starts, as the panel's headings part them.
        if heading.is_some() && i > 0 {
            buttons.push(
                div()
                    .flex_none()
                    .w(px(PART))
                    .h(px(HAIRLINE))
                    .my(px(crate::widgets::space::XS))
                    .bg(theme.separator)
                    .into_any_element(),
            );
        }
        let lit = place == chosen;
        buttons.push(
            button(("rail-place", i), label.clone(), picture, lit, theme)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.choose(place.clone());
                    cx.notify();
                }))
                .into_any_element(),
        );
    }
    if folded > 0 {
        buttons.push(
            button(
                "rail-more-places",
                t("More places").into(),
                "icons/more.svg",
                folded_lit,
                theme,
            )
            .on_click(cx.listener(|_, _, window, cx| {
                window.dispatch_action(Box::new(Run(Command::ToggleCategories)), cx);
            }))
            .into_any_element(),
        );
    }
    div()
        .id("sidebar-rail")
        .w(px(RAIL))
        .flex_none()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .bg(crate::window::theme::frame(theme.sidebar))
        .map(|panel| {
            if crate::window::mirror::rtl() {
                panel.border_l_1()
            } else {
                panel.border_r_1()
            }
        })
        .border_color(theme.separator)
        .child(
            div()
                .id("rail-places")
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scroll()
                .py(px(crate::widgets::space::S))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(crate::widgets::space::XXS))
                .children(buttons),
        )
        .child(
            button(
                "rail-options",
                t("Options").into(),
                crate::window::toolbar::icon(Command::Options),
                false,
                theme,
            )
            .mb(px(crate::widgets::space::S))
            .on_click(cx.listener(|_, _, window, cx| {
                window.dispatch_action(Box::new(Run(Command::Options)), cx);
            })),
        )
        // Under Options here as in the open panel, so a second click at one place undoes the
        // first (the maintainer, 2026-12-24).
        .child(div().mb(px(crate::widgets::space::S)).child(screen.mark(
            t("Expand sidebar"),
            expand_button(theme).on_click(cx.listener(|_, _, window, cx| {
                window.dispatch_action(Box::new(Run(Command::ToggleCategories)), cx);
            })),
        )))
}

/// Expand sidebar, at the foot of the main window's rail and of Options'.
pub(crate) fn expand_button(theme: Theme) -> gpui::Stateful<gpui::Div> {
    button(
        "rail-switch",
        t("Expand sidebar").into(),
        crate::window::toolbar::icon(Command::ToggleCategories),
        false,
        theme,
    )
}

/// One of the rail's buttons: `picture`, lit where it is the place shown, `words` on hover.
pub(crate) fn button(
    id: impl Into<gpui::ElementId>,
    words: SharedString,
    picture: &'static str,
    lit: bool,
    theme: Theme,
) -> gpui::Stateful<gpui::Div> {
    let tip = words.clone();
    div()
        .id(id)
        .flex_none()
        .size(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(CORNER))
        .cursor_pointer()
        .when(lit, |b| b.bg(theme.chosen_soft()))
        .when(!lit, |b| b.hover(move |s| s.bg(theme.control)))
        .active(move |s| s.bg(theme.pressed_soft()))
        .tooltip(move |window, cx| {
            gpui_component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
        })
        .child(
            gpui::svg()
                .path(picture)
                .size(px(PICTURE))
                .text_color(if lit { theme.accent_text } else { theme.muted }),
        )
}
