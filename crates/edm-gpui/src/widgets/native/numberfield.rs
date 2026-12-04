// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A number field with minus and plus steppers beside it, each a finger's size (gaps row V20).

use gpui::{div, prelude::*, Div, Entity, Role, SharedString, Stateful};
use gpui_component::input::InputState;

use super::{enabled, field_kind, CONTROL, NUMBER_FIELD, RADIUS, TEXT};
use crate::widgets::space;
use crate::window::a11y::Told as _;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The room a number field's minus and plus steppers add beside it (gaps row V20).
pub const NUMBER_STEPPERS: f32 = 2.0 * (CONTROL + space::S);

/// One of a number field's steppers: square, `CONTROL` wide as it is tall, so it is a finger's
/// size on a phone as every other control is.
fn step_button(
    id: impl Into<gpui::ElementId>,
    glyph: &'static str,
    label: SharedString,
    theme: Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .off_where_greyed()
        .tab_index(0)
        .focus_visible(move |s| s.border_2().border_color(theme.ring(false)))
        .h(px(CONTROL))
        .w(px(CONTROL))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS))
        .text_size(px(TEXT))
        .bg(theme.control)
        .border_1()
        .border_color(theme.control_border)
        .hover(move |s| s.bg(theme.answering(theme.control, crate::window::theme::HOVERED)))
        .active(move |s| s.bg(theme.answering(theme.control, crate::window::theme::PRESSED)))
        .map(|b| crate::widgets::press::first(b, RADIUS, theme))
        .child(glyph)
}

/// [`number_field`] taking no typing, and no stepper presses, while `on` is false.
pub fn number_field_if(
    input: &Entity<InputState>,
    name: &'static str,
    on: bool,
    theme: Theme,
) -> Div {
    let step = {
        let input = input.clone();
        move |delta: i64, window: &mut gpui::Window, cx: &mut gpui::App| {
            input.update(cx, |state, cx| {
                let now: i64 = state.value().trim().parse().unwrap_or(0);
                state.set_value((now + delta).max(0).to_string(), window, cx);
            });
        }
    };
    let (minus, plus) = (step.clone(), step);
    // The field stays first, at the same place its words leave it (the test harness clicks
    // just under them to focus it, `dialog_fill.rs`): the steppers follow it, not around it.
    div()
        .flex()
        .items_center()
        .gap(px(space::S))
        .child(
            field_kind(input, name, on, super::kind::Kind::Number, theme)
                .w(px(NUMBER_FIELD))
                .flex_none(),
        )
        .child(enabled(
            on,
            step_button(
                ("number-minus", input.entity_id()),
                "−",
                edm_desktop_base::i18n::t("Decrease").into(),
                theme,
            )
            .on_click(move |_, window, cx| minus(-1, window, cx)),
        ))
        .child(enabled(
            on,
            step_button(
                ("number-plus", input.entity_id()),
                "+",
                edm_desktop_base::i18n::t("Increase").into(),
                theme,
            )
            .on_click(move |_, window, cx| plus(1, window, cx)),
        ))
}
