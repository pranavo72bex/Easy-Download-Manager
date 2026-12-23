// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

/// What a setting is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Tag {
    /// On or off.
    Bool,
    /// A text.
    String,
    /// A text that is never shown or written in a log.
    Secret,
    /// A whole number.
    Int,
    /// One of a list of options.
    Select,
}

/// What was given for it, as JSON has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Given {
    /// `true` or `false`.
    Bool,
    /// A string.
    Text,
    /// A whole number.
    Int,
    /// `null`, or left out.
    Nothing,
    /// Anything else: a list, an object, a fraction.
    Other,
}

/// Why a value cannot be the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrong {
    /// Nothing was given.
    Missing,
    /// It is another kind of value.
    Kind,
    /// It is outside its range or its options.
    Range,
}

/// Whether what was given can be the setting: `fits` is whether it is in its range, its length or
/// its options.
#[cfg_attr(kani, kani::ensures(|got: &Result<Tag, Wrong>| match got {
    Ok(tag) => *tag == want && fits && matches!((want, given),
        (Tag::Bool, Given::Bool) | (Tag::Int, Given::Int)
        | (Tag::String | Tag::Secret | Tag::Select, Given::Text)),
    Err(Wrong::Missing) => given == Given::Nothing,
    Err(Wrong::Range) => !fits,
    Err(Wrong::Kind) => given != Given::Nothing,
}))]
pub fn check(want: Tag, given: Given, fits: bool) -> Result<Tag, Wrong> {
    match (want, given) {
        (_, Given::Nothing) => Err(Wrong::Missing),
        (Tag::Bool, Given::Bool)
        | (Tag::Int, Given::Int)
        | (Tag::String | Tag::Secret | Tag::Select, Given::Text) => {
            if fits {
                Ok(want)
            } else {
                Err(Wrong::Range)
            }
        }
        _ => Err(Wrong::Kind),
    }
}

/// How a setting's value may be written in a log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// As it is.
    Value,
    /// As dots.
    Hidden,
}

/// A secret is never written; nor is a text, which a person may have pasted one into.
#[cfg_attr(kani, kani::ensures(|got: &Shown|
    !matches!(tag, Tag::Secret | Tag::String) || *got == Shown::Hidden))]
pub fn redact_for_log(tag: Tag) -> Shown {
    match tag {
        Tag::Bool | Tag::Int | Tag::Select => Shown::Value,
        Tag::Secret | Tag::String => Shown::Hidden,
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof_for_contract(check)]
    fn verify_check() {
        let got = check(kani::any(), kani::any(), kani::any());
        kani::cover!(got == Ok(Tag::Secret), "a secret passes");
        kani::cover!(got == Err(Wrong::Kind), "a wrong kind is refused");
        kani::cover!(got == Err(Wrong::Range), "one out of range is refused");
    }

    #[kani::proof_for_contract(redact_for_log)]
    fn verify_redact_for_log() {
        let shown = redact_for_log(kani::any());
        kani::cover!(shown == Shown::Hidden, "hidden");
        kani::cover!(shown == Shown::Value, "shown");
    }
}
