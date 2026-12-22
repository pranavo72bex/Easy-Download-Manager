// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

#[test]
fn auto_slices_grow_with_the_file() {
    const MB: u64 = 1024 * 1024;
    assert_eq!(slices_for(5 * MB), 2);
    assert_eq!(slices_for(100 * MB), 32);
    assert_eq!(slices_for(4096 * MB), 32);
}

#[test]
fn a_recorded_plan_reads_back_as_it_was_written() {
    let dir = tempfile::tempdir().unwrap();
    let planned = plan(Some(80 * MIN_SEGMENT), 8, true);
    record(
        dir.path(),
        Some(80 * MIN_SEGMENT),
        true,
        Some("\"v1\""),
        &planned,
    )
    .unwrap();
    let back = recorded(dir.path()).expect("the plan was not recorded");
    assert_eq!(back.segments(), planned);
    assert_eq!(back.size, Some(80 * MIN_SEGMENT));
    assert!(back.resumable);
    let written = std::fs::read(record_path(dir.path())).unwrap();
    assert_eq!(crate::saved::format_of(&written), FORMAT);
    // A plan from before the numbers reads the same.
    let mut fields: serde_json::Value = serde_json::from_slice(&written).unwrap();
    fields.as_object_mut().unwrap().remove("format");
    std::fs::write(record_path(dir.path()), fields.to_string()).unwrap();
    assert_eq!(recorded(dir.path()), Some(back));
}

/// A plan file whose ranges do not cover the file once is no plan: its parts would be
/// joined with bytes missing, or written over each other.
#[test]
fn a_plan_that_does_not_cover_its_file_once_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let read = |size: Option<u64>, ranges: &[(u64, u64)]| {
        let body = serde_json::json!({"size": size, "resumable": true, "ranges": ranges});
        std::fs::write(record_path(dir.path()), body.to_string()).unwrap();
        recorded(dir.path()).is_some()
    };
    let most = u64::MAX;
    // A split puts the back half last.
    assert!(read(Some(100), &[(0, 24), (50, 99), (25, 49)]));
    assert!(read(Some(0), &[(0, 0)]));
    assert!(read(None, &[(0, most)]));
    assert!(!read(Some(100), &[]), "no range");
    assert!(!read(Some(100), &[(0, 49), (51, 99)]), "a byte missed");
    assert!(!read(Some(100), &[(0, 50), (50, 99)]), "a byte twice");
    assert!(!read(Some(100), &[(0, 98)]), "too short");
    assert!(!read(Some(100), &[(0, 100)]), "too long");
    assert!(!read(Some(100), &[(9, 3), (0, 99)]), "backwards");
    assert!(!read(Some(100), &[(0, most), (0, 99)]), "past counting");
    assert!(!read(None, &[(0, 9)]), "an end where none is known");
}

#[test]
fn splits_into_the_asked_for_number() {
    let s = plan(Some(80 * MIN_SEGMENT), 8, true);
    assert_eq!(s.len(), 8);
    assert_eq!(s[0].start, 0);
    // Contiguous, with no byte in two ranges and none in none.
    for pair in s.windows(2) {
        assert_eq!(pair[1].start, pair[0].end + 1);
    }
    assert_eq!(s.last().unwrap().end, 80 * MIN_SEGMENT - 1);
}

#[test]
fn covers_every_byte_when_the_size_does_not_divide_evenly() {
    let size = 10 * MIN_SEGMENT + 7;
    let s = plan(Some(size), 8, true);
    let covered: u64 = s.iter().map(|x| x.span()).sum();
    assert_eq!(covered, size, "the plan lost or duplicated bytes");
}

#[test]
fn a_small_file_is_not_split_into_slivers() {
    // Eight connections over half a megabyte is eight setups and no gain.
    assert_eq!(plan(Some(MIN_SEGMENT / 2), 8, true).len(), 1);
}

#[test]
fn a_server_without_ranges_gets_one_connection() {
    assert_eq!(plan(Some(100 * MIN_SEGMENT), 8, false).len(), 1);
}

#[test]
fn an_unknown_length_is_streamed_whole() {
    let s = plan(None, 8, true);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].end, u64::MAX);
}

#[test]
fn an_empty_file_still_has_something_to_do() {
    assert_eq!(plan(Some(0), 8, true).len(), 1);
}
