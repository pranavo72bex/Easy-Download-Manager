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

#[cfg(test)]
mod tests {
    use super::percent_of;

    #[test]
    fn no_size_means_no_percentage_and_more_than_the_size_is_a_hundred() {
        assert_eq!(percent_of(5, None), None);
        assert_eq!(percent_of(5, Some(0)), None);
        assert_eq!(percent_of(370, Some(1_000)), Some(37));
        assert_eq!(percent_of(2_000, Some(1_000)), Some(100));
        assert_eq!(percent_of(u64::MAX, Some(1)), Some(100));
    }
}
