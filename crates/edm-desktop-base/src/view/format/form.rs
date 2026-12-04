// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! One formatter for a row's times in two forms (gaps row V5): the full form a wide list
//! and the progress window show ("3m 4s", "3 Mar"), and the short form a card on a phone has
//! room for ("3m", "Yesterday"). A caller picks the form by the room its text has, never by
//! the system; both forms are made from the same words, so a language needs no more strings.

use std::time::Duration;

/// How much room a time has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Form {
    /// Every unit: "3m 4s", "5h 2m".
    #[default]
    Full,
    /// The largest unit alone: "3m", "5h".
    Short,
}

/// A length of time as [`super::span`] says it, in `form`.
///
/// The short form keeps the first of the full form's units, so it is in the language in force
/// without a string of its own; a language that writes no space between units keeps the full
/// form, which is still the right time.
#[must_use]
pub fn span_in(time: Duration, form: Form) -> String {
    let full = super::span(time);
    match form {
        Form::Full => full,
        Form::Short => match full.split_once(' ') {
            Some((first, _)) if !first.is_empty() => first.to_string(),
            _ => full,
        },
    }
}

/// When a row finished, as [`super::when`] says it, in `form`: the short form says "Yesterday"
/// for the day before today, where the full form gives its date.
#[must_use]
pub fn when_in(seconds: Option<u64>, form: Form) -> String {
    if form == Form::Short {
        if let Some(at) = seconds.and_then(|s| edm_core::clock::local_at(i64::try_from(s).ok()?)) {
            let today = edm_core::clock::local_now().date;
            if today.days_since_epoch() - at.date.days_since_epoch() == 1 {
                return crate::i18n::t("Yesterday").to_string();
            }
        }
    }
    super::when(seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_short_form_keeps_the_largest_unit() {
        crate::region::pin(None);
        let time = Duration::from_secs(3 * 60 + 4);
        assert_eq!(span_in(time, Form::Full), "3m 4s");
        assert_eq!(span_in(time, Form::Short), "3m");
        assert_eq!(
            span_in(Duration::from_secs(5 * 3600 + 120), Form::Short),
            "5h"
        );
        assert_eq!(
            span_in(Duration::from_secs(2 * 86_400 + 3600), Form::Short),
            "2d"
        );
        assert_eq!(span_in(Duration::from_secs(42), Form::Short), "42s");
        assert_eq!(span_in(Duration::ZERO, Form::Short), "");
    }

    #[test]
    fn a_short_date_says_yesterday_and_is_the_full_form_otherwise() {
        crate::region::pin(None);
        let now = u64::try_from(edm_core::clock::unix_now()).unwrap();
        let today = edm_core::clock::local_now().date.days_since_epoch();
        // An hour on the day before today, whatever the zone and the hour now.
        let yesterday = (1..=60u64)
            .map(|hours| now - hours * 3600)
            .find(|s| {
                let at = edm_core::clock::local_at(*s as i64).unwrap().date;
                today - at.days_since_epoch() == 1
            })
            .unwrap();
        assert_eq!(when_in(Some(yesterday), Form::Short), "Yesterday");
        assert_eq!(
            when_in(Some(yesterday), Form::Full),
            crate::format::when(Some(yesterday))
        );
        // Today and long ago are as the full form says them.
        assert_eq!(
            when_in(Some(now), Form::Short),
            crate::format::when(Some(now))
        );
        let old = now - 400 * 86_400;
        assert_eq!(
            when_in(Some(old), Form::Short),
            crate::format::when(Some(old))
        );
        assert_eq!(when_in(None, Form::Short), "");
    }
}
