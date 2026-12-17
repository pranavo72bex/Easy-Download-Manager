// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! One-line text fields, plain and secret, as tall as the other controls.

use gpui::{div, Div, Entity};
use gpui_component::input::{Input, InputState};

use super::*;

/// A one-line text field, as tall as the other controls, its text 6 points
/// in, as the system's.
pub fn field(input: &Entity<InputState>, name: &'static str, theme: Theme) -> Div {
    field_if(input, name, true, theme)
}
/// A field that takes no typing while `on` is false, greyed as the
/// system greys one.
pub fn field_if(input: &Entity<InputState>, name: &'static str, on: bool, theme: Theme) -> Div {
    field_kind(input, name, on, kind::Kind::Text, theme)
}

/// [`field_if`] for a field that holds `kind`: a phone shows that kind's
/// keyboard while it has the keys.
pub fn field_kind(
    input: &Entity<InputState>,
    name: &'static str,
    on: bool,
    kind: kind::Kind,
    theme: Theme,
) -> Div {
    let search = crate::platform::ON_A_PHONE && kind == kind::Kind::Search;
    field_with(input, name, on, true, theme, false, search)
        .child(kind::keyboard_canvas(input, kind))
}

/// A password's field (its state `masked`), with an eye at its end that shows what was typed
/// and hides it again: a long password typed blind was retyped whole for one
/// wrong letter.
pub fn secret_field(input: &Entity<InputState>, name: &'static str, theme: Theme) -> Div {
    secret_field_if(input, name, true, theme)
}

/// [`secret_field`] taking no typing while `on` is false.
pub fn secret_field_if(
    input: &Entity<InputState>,
    name: &'static str,
    on: bool,
    theme: Theme,
) -> Div {
    field_drawn(input, name, on, true, theme, true)
        .child(kind::keyboard_canvas(input, kind::Kind::Password))
}
/// `field_if`, with the field itself not drawn where `drawn` is false: it still takes the
/// keyboard and the pointer, and something laid over it shows in its place. Linux's renderer
/// painted the field's text over a box laid on it, so both were read at once (`path_field`).
pub(super) fn field_drawn(
    input: &Entity<InputState>,
    _name: &'static str,
    on: bool,
    drawn: bool,
    theme: Theme,
    secret: bool,
) -> Div {
    field_with(input, _name, on, drawn, theme, secret, false)
}

/// [`field_drawn`], on a phone's search a pill with a magnifier at its start (the maintainer's
/// reference, 2026-12-17).
fn field_with(
    input: &Entity<InputState>,
    _name: &'static str,
    on: bool,
    drawn: bool,
    theme: Theme,
    secret: bool,
    search: bool,
) -> Div {
    let field = Input::new(input)
        .disabled(!on)
        .when(secret, Input::mask_toggle)
        .when(search, |f| {
            f.prefix(icon("icons/search.svg", ICON, theme.muted))
        });
    let held = input.clone();
    let pressed = input.clone();
    // `Styled`'s, not the multi-line height `Input::h` sets.
    div()
        .relative()
        .w_full()
        // A press anywhere in the box takes the keyboard, as the system's
        // fields do: the field itself answers only inside its padding, and
        // a click near its left edge would type nowhere (an Options number,
        // on Linux with real input).
        .when(on, |d| {
            d.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                let focus = gpui::Focusable::focus_handle(pressed.read(cx), cx);
                window.focus(&focus, cx);
            })
        })
        .child(
            gpui::Styled::h(field, px(CONTROL))
                .text_size(px(TEXT))
                .px(px(space::S))
                .py(px(0.0))
                .rounded(px(RADIUS))
                .bg(theme.field)
                .border_color(theme.separator)
                .when(search, |f| {
                    f.rounded_full()
                        .px(px(space::M))
                        .bg(theme.stripe)
                        .border_color(theme.stripe)
                })
                .when(!drawn, |f| f.opacity(0.0)),
        )
        // What the field holds is on screen as a person reads it, for the
        // control port (`ui.texts`); a password's is not.
        .child(
            gpui::canvas(
                move |bounds, window, cx| {
                    let state = held.read(cx);
                    if !state.presentation().is_masked() {
                        crate::window::screen::Screens::record(
                            window,
                            cx,
                            state.value().to_string(),
                            bounds,
                        );
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
}
