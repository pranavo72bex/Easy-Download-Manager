// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The text field with its parts (gaps row V18): a label (beside it with a mouse's room, above
//! it with a finger's or a narrow window's), a hint under it, a short error line under that, a
//! clear button at its end once it holds text, and Paste there while an address field is empty.
//! The field itself is [`field_if`]'s; the parts are drawn round it by one function, so a form
//! that wants them does not lay each out again.

use gpui::{div, prelude::*, Div, Entity, Role, SharedString};
use gpui_component::input::InputState;

use super::kind::Kind;
use super::{field_kind, row, says, CONTROL, RADIUS};
use crate::widgets::space;
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// What goes with a field.
#[derive(Clone, Default)]
pub struct Parts {
    /// What the field holds.
    pub kind: Kind,
    /// Its label, in the language in force.
    pub label: Option<SharedString>,
    /// The width of the form's column of labels.
    pub label_width: f32,
    /// What it means, in a line under it.
    pub hint: Option<SharedString>,
    /// Why what is typed is refused, in a short line under the hint, in the error colour.
    pub error: Option<SharedString>,
}

/// What the button at a field's end does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndButton {
    /// Empties the field.
    Clear,
    /// Puts what the clipboard holds in the field.
    Paste,
}

/// The button a field of `kind` holding `typed` has at its end, if any: Clear once it holds
/// text (never a password, whose eye is at that end), Paste while an address is empty.
#[must_use]
pub fn end_button(kind: Kind, typed: &str, on: bool) -> Option<EndButton> {
    match () {
        _ if !on => None,
        _ if !typed.is_empty() && kind.echoed() => Some(EndButton::Clear),
        _ if typed.is_empty() && kind.offers_paste() => Some(EndButton::Paste),
        _ => None,
    }
}

/// `input`, named `name` to a screen reader, taking no typing while `on` is false, with `parts`
/// round it: the label first, the field and its end button, the hint and then the error.
pub fn labelled_field(
    input: &Entity<InputState>,
    name: &'static str,
    parts: &Parts,
    on: bool,
    theme: Theme,
    screen: &Screen,
    cx: &gpui::App,
) -> Div {
    let typed = input.read(cx).value().to_string();
    let end = end_button(parts.kind, &typed, on);
    // What is typed cannot be what the kind holds: the field's edge in the error colour, beside
    // the error line's words (never colour alone).
    let refused = !parts.kind.accepts(&typed);
    let field = field_kind(input, name, on, parts.kind, theme)
        .rounded(px(RADIUS))
        .border_1()
        .border_color(if refused {
            theme.warning
        } else {
            gpui::transparent_black().into()
        })
        .when_some(end, |field, button| {
            field.child(end_button_view(input, button, theme, screen))
        });
    let column = div()
        .flex()
        .flex_col()
        .gap(px(space::XXS))
        .w_full()
        .child(field)
        .when_some(parts.hint.clone(), |c, hint| {
            c.child(super::note(hint, theme.muted, screen))
        })
        .child(says(
            ("field-error", input.entity_id()),
            parts.error.clone(),
            theme,
            screen,
        ));
    row(parts.label.as_deref(), parts.label_width, screen, column)
}

/// The clear or paste button at a field's trailing end, a finger's width.
fn end_button_view(
    input: &Entity<InputState>,
    button: EndButton,
    theme: Theme,
    screen: &Screen,
) -> gpui::Stateful<Div> {
    let (words, id) = match button {
        EndButton::Clear => (edm_desktop_base::i18n::t("Clear"), "field-clear"),
        EndButton::Paste => (edm_desktop_base::i18n::t("Paste"), "field-paste"),
    };
    let input = input.clone();
    let shown = div()
        .id((id, input.entity_id()))
        .role(Role::Button)
        .aria_label(words)
        .tab_index(0)
        .focus_visible(move |s| s.border_2().border_color(theme.ring(false)))
        .absolute()
        .top_0()
        .bottom_0()
        .right(px(space::XXS))
        .min_w(px(CONTROL))
        .px(px(space::XS))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS))
        .text_color(theme.muted)
        .hover(move |s| s.bg(theme.answering(theme.field, crate::window::theme::HOVERED)))
        .on_click(move |_, window, cx| {
            let text = match button {
                EndButton::Clear => String::new(),
                EndButton::Paste => cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .map(|text| text.trim().to_string())
                    .unwrap_or_default(),
            };
            input.update(cx, |state, cx| state.set_value(text, window, cx));
            let focus = gpui::Focusable::focus_handle(input.read(cx), cx);
            window.focus(&focus, cx);
        });
    match button {
        EndButton::Clear => shown.child(super::icon(
            "icons/close.svg",
            super::ICON_SMALL,
            theme.muted,
        )),
        EndButton::Paste => shown.child(
            div()
                .text_size(px(super::SMALL_TEXT))
                .child(screen.label(words)),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_has_the_end_button_its_kind_and_content_ask_for() {
        // Clear once it holds text; Paste while an address is empty; never on one that is off.
        assert_eq!(end_button(Kind::Text, "a", true), Some(EndButton::Clear));
        assert_eq!(end_button(Kind::Text, "", true), None);
        assert_eq!(end_button(Kind::Address, "", true), Some(EndButton::Paste));
        assert_eq!(end_button(Kind::Address, "x", true), Some(EndButton::Clear));
        assert_eq!(end_button(Kind::Address, "x", false), None);
        // A password has its eye at that end, and is never cleared by one press.
        assert_eq!(end_button(Kind::Password, "secret", true), None);
        assert_eq!(end_button(Kind::Number, "", true), None);
    }
}
