// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The keyboard a text field asks for (gaps row V19): the digits' pad for a number, the address
//! keys for an address. The letters' keyboard is what GPUI shows as a field takes the keys, so
//! it is asked for only to take another one back. What to ask is worked out here, apart from
//! the phone's calls, so a computer's tests hold it.

/// What a field that has just taken the keys wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// Letters.
    Letters,
    /// Letters with the address keys.
    Address,
    /// Digits alone.
    Digits,
}

/// What to ask the phone for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// The default keyboard, to take another back.
    Default,
    /// The address keyboard.
    Url,
    /// The number pad.
    NumberPad,
}

/// What to ask for when `wanted` is, given whether another keyboard than the letters' is up:
/// `None` where nothing is to be asked.
pub(crate) fn to_ask(wanted: Wanted, special_up: bool) -> Option<Ask> {
    match wanted {
        Wanted::Letters => special_up.then_some(Ask::Default),
        Wanted::Address => Some(Ask::Url),
        Wanted::Digits => Some(Ask::NumberPad),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_asks_for_its_keyboard_and_the_letters_only_to_take_another_back() {
        assert_eq!(to_ask(Wanted::Letters, false), None);
        assert_eq!(to_ask(Wanted::Letters, true), Some(Ask::Default));
        assert_eq!(to_ask(Wanted::Digits, false), Some(Ask::NumberPad));
        assert_eq!(to_ask(Wanted::Address, true), Some(Ask::Url));
    }
}
