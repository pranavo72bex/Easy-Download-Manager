// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Rules answered by `blood/edm-core` through its C ABI (`abi/abi.blood`). The planner's
//! are in `plan/blood.rs`.

use crate::queue::State;
use std::borrow::Cow;

extern "C" {
    fn edm_state_settled(state: u32) -> u32;
    fn edm_state_clearable(state: u32) -> u32;
    fn edm_webdav_is_webdav(url: *const u8, url_len: usize) -> u32;
    fn edm_webdav_as_web(
        url: *const u8,
        url_len: usize,
        out: *mut u8,
        room: usize,
        out_len: *mut u64,
    ) -> u32;
}

fn kind(state: &State) -> u32 {
    match state {
        State::Queued => 0,
        State::Running => 1,
        State::Paused => 2,
        State::Completed => 3,
        State::Failed(_) => 4,
        State::Cancelled => 5,
    }
}

pub(crate) fn settled(state: &State) -> bool {
    // SAFETY: takes and returns a plain number.
    unsafe { edm_state_settled(kind(state)) != 0 }
}

pub(crate) fn clearable(state: &State) -> bool {
    // SAFETY: takes and returns a plain number.
    unsafe { edm_state_clearable(kind(state)) != 0 }
}

pub(crate) fn is_webdav(url: &str) -> bool {
    // SAFETY: a live string, passed with its own length and only read.
    unsafe { edm_webdav_is_webdav(url.as_ptr(), url.len()) != 0 }
}

pub(crate) fn as_web(url: &str) -> Cow<'_, str> {
    if !is_webdav(url) {
        return Cow::Borrowed(url);
    }
    // The web address is never longer than the WebDAV one by more than a letter; one for the NUL.
    let mut out = vec![0u8; url.len() + 2];
    let mut said = 0u64;
    // SAFETY: every pointer is to a live local, passed with its own length, and none overlap.
    let status = unsafe {
        edm_webdav_as_web(
            url.as_ptr(),
            url.len(),
            out.as_mut_ptr(),
            out.len(),
            &mut said,
        )
    };
    assert_eq!(status, 0, "the Blood core refused a WebDAV address");
    out.truncate(said as usize);
    Cow::Owned(String::from_utf8_lossy(&out).into_owned())
}
