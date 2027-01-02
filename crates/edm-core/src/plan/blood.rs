// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The planner of `blood/edm-core`, called through its C ABI (`abi/abi.blood`).

use super::{Segment, MAX_PIECES};

const RESUMABLE: u32 = 1;
const SIZE_KNOWN: u32 = 2;

#[repr(C)]
pub(super) struct Request {
    struct_size: u32,
    flags: u32,
    size: u64,
    connections: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct Range {
    struct_size: u32,
    start: u64,
    end: u64,
    done: u64,
}

type Cut = unsafe extern "C" fn(
    *const Request,
    *mut Range,
    usize,
    *mut u64,
    *mut u8,
    usize,
    *mut u64,
) -> u32;

extern "C" {
    pub(super) fn edm_plan(
        request: *const Request,
        ranges: *mut Range,
        slots: usize,
        count: *mut u64,
        why: *mut u8,
        why_len: usize,
        said: *mut u64,
    ) -> u32;
    pub(super) fn edm_pieces(
        request: *const Request,
        ranges: *mut Range,
        slots: usize,
        count: *mut u64,
        why: *mut u8,
        why_len: usize,
        said: *mut u64,
    ) -> u32;
}

pub(super) fn cut(
    with: Cut,
    size: Option<u64>,
    connections: usize,
    resumable: bool,
) -> Vec<Segment> {
    let request = Request {
        struct_size: size_of::<Request>() as u32,
        flags: if resumable { RESUMABLE } else { 0 } | if size.is_some() { SIZE_KNOWN } else { 0 },
        size: size.unwrap_or(0),
        connections: connections as u64,
    };
    let mut ranges = [Range::default(); MAX_PIECES as usize];
    let (mut count, mut said) = (0u64, 0u64);
    let mut why = [0u8; 128];
    // SAFETY: every pointer is to a live local, passed with its own length, and none overlap.
    let status = unsafe {
        with(
            &request,
            ranges.as_mut_ptr(),
            ranges.len(),
            &mut count,
            why.as_mut_ptr(),
            why.len(),
            &mut said,
        )
    };
    // Neither refusal can happen: the request is whole and MAX_PIECES slots always suffice.
    assert_eq!(status, 0, "the Blood planner refused");
    ranges[..count as usize]
        .iter()
        .map(|range| Segment {
            start: range.start,
            end: range.end,
            done: range.done,
        })
        .collect()
}
