// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! How far a download is, in whole percent (the taskbar button's progress).

/// How far a download is, in whole percent: none while its size is unknown.
pub fn percent_of(downloaded: u64, total: Option<u64>) -> Option<u64> {
    let total = total.filter(|total| *total > 0)?;
    Some((u128::from(downloaded) * 100 / u128::from(total)).min(100) as u64)
}

/// [`percent_of`] to one decimal, rounded down so 99.96 is not 100, in the computer's own mark:
/// "64.5%".
pub fn percent_text(downloaded: u64, total: Option<u64>) -> Option<String> {
    let total = total.filter(|total| *total > 0)?;
    let tenths = (u128::from(downloaded) * 1000 / u128::from(total)).min(1000);
    let mark = super::format::decimal_mark(crate::region::system().map(|r| r.decimal));
    Some(format!("{}{mark}{}%", tenths / 10, tenths % 10))
}

#[cfg(test)]
mod tests {
    use super::{percent_of, percent_text};

    #[test]
    fn a_percentage_has_one_decimal_and_reaches_a_hundred_only_when_whole() {
        let said = |done, total| percent_text(done, total).map(|s| s.replace(',', "."));
        assert_eq!(said(5, None), None);
        assert_eq!(said(645, Some(1_000)).as_deref(), Some("64.5%"));
        assert_eq!(said(9_999, Some(10_000)).as_deref(), Some("99.9%"));
        assert_eq!(said(2_000, Some(1_000)).as_deref(), Some("100.0%"));
    }

    #[test]
    fn no_size_means_no_percentage_and_more_than_the_size_is_a_hundred() {
        assert_eq!(percent_of(5, None), None);
        assert_eq!(percent_of(5, Some(0)), None);
        assert_eq!(percent_of(370, Some(1_000)), Some(37));
        assert_eq!(percent_of(2_000, Some(1_000)), Some(100));
        assert_eq!(percent_of(u64::MAX, Some(1)), Some(100));
    }
}
