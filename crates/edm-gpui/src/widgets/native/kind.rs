// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a text field holds (gaps row V19): text, an address, a number, a password or a search.
//! A phone shows the keyboard that matches (a number pad for a number, an address keyboard with
//! its slash and ".com" for an address); a computer uses the same kind to say whether what is typed can
//! be what the field holds.

use std::sync::Mutex;

/// What a field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind {
    /// Words: a name, a description.
    #[default]
    Text,
    /// A web address or a folder's path.
    Address,
    /// A whole number: a count, a size, a limit.
    Number,
    /// A password or a secret: not echoed, no suggestions.
    Password,
    /// What to look for.
    Search,
}

/// The keyboard a phone shows, by what the field asks (its names are the Java side's six).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyboard {
    /// Letters.
    Letters,
    /// Letters with the address keys.
    Address,
    /// Digits alone.
    Digits,
}

impl Kind {
    /// The keyboard a phone shows for this kind.
    #[must_use]
    pub const fn keyboard(self) -> Keyboard {
        match self {
            Kind::Text | Kind::Password | Kind::Search => Keyboard::Letters,
            Kind::Address => Keyboard::Address,
            Kind::Number => Keyboard::Digits,
        }
    }

    /// Whether `typed` can be what this kind of field holds: a number is digits alone (and
    /// nothing, while it is being typed), an address has no space or line break inside it, a
    /// password and the rest take anything but a line break.
    #[must_use]
    pub fn accepts(self, typed: &str) -> bool {
        if typed.contains(['\n', '\r']) {
            return false;
        }
        match self {
            Kind::Number => typed.chars().all(|c| c.is_ascii_digit()),
            Kind::Address => !typed.trim().contains(char::is_whitespace),
            Kind::Text | Kind::Password | Kind::Search => true,
        }
    }

    /// Whether a person may see what is typed.
    #[must_use]
    pub const fn echoed(self) -> bool {
        !matches!(self, Kind::Password)
    }

    /// Whether a Paste button belongs beside the field while it is empty: an address is
    /// usually copied from another place.
    #[must_use]
    pub const fn offers_paste(self) -> bool {
        matches!(self, Kind::Address)
    }
}

/// What a platform does to show a keyboard for a kind: the phone's service sets it at start
/// (`edm-android`, through JNI); a computer has none.
type Requester = fn(Keyboard);

static REQUESTER: Mutex<Option<Requester>> = Mutex::new(None);
thread_local! {
    /// The field that has the keys and the kind asked for it, so a field is asked for once: the
    /// window's thread's, as the window is drawn on one.
    static ASKED: std::cell::Cell<Option<(u64, Kind)>> = const { std::cell::Cell::new(None) };
}

/// Sets what shows the keyboard of a kind (a phone's, once at start).
pub fn set_requester(requester: Requester) {
    *REQUESTER.lock().unwrap_or_else(|e| e.into_inner()) = Some(requester);
}

/// The field `owner` of `kind` has the keys: asks the platform for its keyboard once, until
/// another field has them or [`lost`] says it let them go. Called as a field is drawn, so a field
/// reached by Tab asks as one tapped does.
pub fn wanted(owner: u64, kind: Kind) {
    if ASKED.with(|asked| asked.replace(Some((owner, kind)))) == Some((owner, kind)) {
        return;
    }
    if let Some(request) = *REQUESTER.lock().unwrap_or_else(|e| e.into_inner()) {
        request(kind.keyboard());
    }
}

/// A canvas, no room of its own, that asks the platform for `kind`'s keyboard while `input`
/// has the keys and lets them go when it has not (gaps row V19). Drawn with the field, so a
/// field reached by Tab or by a tap asks the same way.
pub fn keyboard_canvas(
    input: &gpui::Entity<gpui_component::input::InputState>,
    kind: Kind,
) -> impl gpui::IntoElement {
    use gpui::{Focusable as _, Styled as _};
    let input = input.clone();
    let owner = input.entity_id().as_u64();
    gpui::canvas(
        move |_, window, cx| {
            if input.read(cx).focus_handle(cx).is_focused(window) {
                wanted(owner, kind);
            } else {
                lost(owner);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}

/// The field `owner` does not have the keys: the next one to have them asks again. Another
/// field's own ask is left, whatever the order the fields are drawn in.
pub fn lost(owner: u64) {
    ASKED.with(|asked| {
        if asked.get().is_some_and(|(by, _)| by == owner) {
            asked.set(None);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_asks_for_its_keyboard_and_its_enter_key() {
        assert_eq!(Kind::Number.keyboard(), Keyboard::Digits);
        assert_eq!(Kind::Address.keyboard(), Keyboard::Address);
        assert_eq!(Kind::Password.keyboard(), Keyboard::Letters);
        assert!(!Kind::Password.echoed());
        assert!(Kind::Address.offers_paste());
        assert!(!Kind::Number.offers_paste());
    }

    #[test]
    fn a_kind_checks_what_is_typed() {
        assert!(Kind::Number.accepts("") && Kind::Number.accepts("0042"));
        assert!(!Kind::Number.accepts("4x") && !Kind::Number.accepts("-1"));
        assert!(Kind::Address.accepts("https://example.com/a?b=c"));
        assert!(Kind::Address.accepts("  https://example.com  "));
        assert!(!Kind::Address.accepts("https://example.com /a"));
        assert!(Kind::Text.accepts("two words"));
        assert!(!Kind::Text.accepts("two\nlines"));
    }

    /// A field asks for its keyboard once while it keeps the keys, and again after it lets
    /// them go or another has had them; a field that never had them lets nothing go.
    #[test]
    fn a_keyboard_is_asked_for_once_while_a_field_keeps_the_keys() {
        thread_local! {
            static ASKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }
        set_requester(|_| ASKS.with(|n| n.set(n.get() + 1)));
        lost(1);
        let asks = || ASKS.with(std::cell::Cell::get);
        wanted(1, Kind::Number);
        wanted(1, Kind::Number);
        assert_eq!(asks(), 1);
        // Another field drawn without the keys does not make this one ask again.
        lost(2);
        wanted(1, Kind::Number);
        assert_eq!(asks(), 1);
        wanted(2, Kind::Address);
        assert_eq!(asks(), 2);
        lost(2);
        wanted(2, Kind::Address);
        assert_eq!(asks(), 3);
        lost(2);
    }
}
