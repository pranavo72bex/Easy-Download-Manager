// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The Blood core's C ABI against this crate, answer for answer. Run by
//! `scripts/blood-parity.sh`, which builds the library and names it in `EDM_BLOOD_ABI`.

use crate::plan::{pieces_in_rust as pieces, plan_in_rust as plan, Segment, MIN_SEGMENT};
use crate::queue::State;
use crate::webdav::{as_web_in_rust, is_webdav_in_rust};
use std::ffi::{c_char, c_int, c_void, CString};

const RTLD_NOW: c_int = 2;
const RESUMABLE: u32 = 1;
const SIZE_KNOWN: u32 = 2;
/// `MAX_PIECES`, the most ranges either call answers with.
const SLOTS: usize = 128;

extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct Request {
    struct_size: u32,
    flags: u32,
    size: u64,
    connections: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Range {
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
type IsWebdav = unsafe extern "C" fn(*const u8, usize) -> u32;
type AsWeb = unsafe extern "C" fn(*const u8, usize, *mut u8, usize, *mut u64) -> u32;
type Asks = unsafe extern "C" fn(u32) -> u32;

fn symbol(library: *mut c_void, name: &str) -> *mut c_void {
    let c_name = CString::new(name).unwrap();
    // SAFETY: `library` is a live handle from `dlopen`, `c_name` a C string that outlives the call.
    let found = unsafe { dlsym(library, c_name.as_ptr()) };
    assert!(!found.is_null(), "{name} is not exported");
    found
}

fn cut(with: Cut, size: Option<u64>, connections: u64, resumable: bool) -> Vec<Segment> {
    let request = Request {
        struct_size: size_of::<Request>() as u32,
        flags: if resumable { RESUMABLE } else { 0 } | if size.is_some() { SIZE_KNOWN } else { 0 },
        size: size.unwrap_or(0),
        connections,
    };
    let mut ranges = [Range::default(); SLOTS];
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
    assert_eq!(status, 0, "size {size:?}, {connections} connections");
    ranges[..count as usize]
        .iter()
        .map(|r| Segment {
            start: r.start,
            end: r.end,
            done: r.done,
        })
        .collect()
}

#[test]
#[ignore = "needs the Blood library: scripts/blood-parity.sh"]
fn blood_answers_as_rust_does() {
    let path = std::env::var("EDM_BLOOD_ABI").expect("EDM_BLOOD_ABI names the built library");
    let path = CString::new(path).unwrap();
    // SAFETY: a C string naming the library the script has just built.
    let library = unsafe { dlopen(path.as_ptr(), RTLD_NOW) };
    assert!(!library.is_null(), "the library did not load");
    // SAFETY: the signatures are those of the generated header, `edm_abi.h`.
    let (blood_plan, blood_pieces, settled, clearable, is_dav, as_web) = unsafe {
        (
            std::mem::transmute::<*mut c_void, Cut>(symbol(library, "edm_plan")),
            std::mem::transmute::<*mut c_void, Cut>(symbol(library, "edm_pieces")),
            std::mem::transmute::<*mut c_void, Asks>(symbol(library, "edm_state_settled")),
            std::mem::transmute::<*mut c_void, Asks>(symbol(library, "edm_state_clearable")),
            std::mem::transmute::<*mut c_void, IsWebdav>(symbol(library, "edm_webdav_is_webdav")),
            std::mem::transmute::<*mut c_void, AsWeb>(symbol(library, "edm_webdav_as_web")),
        )
    };

    let mut sizes = vec![None, Some(0), Some(1), Some(u64::MAX - 1), Some(u64::MAX)];
    for near in [1, 2, 8, 20, 64, 127, 128, 129, 5_000].map(|n| n * MIN_SEGMENT) {
        sizes.extend([near - 1, near, near + 1, near + 4_099].map(Some));
    }
    for size in sizes {
        for connections in (0..=65).chain([1_000, u64::from(u32::MAX)]) {
            for resumable in [true, false] {
                let case = format!("size {size:?}, {connections} connections, {resumable}");
                let n = connections as usize;
                assert_eq!(
                    cut(blood_plan, size, connections, resumable),
                    plan(size, n, resumable),
                    "plan: {case}"
                );
                assert_eq!(
                    cut(blood_pieces, size, connections, resumable),
                    pieces(size, n, resumable),
                    "pieces: {case}"
                );
            }
        }
    }

    let states = [
        State::Queued,
        State::Running,
        State::Paused,
        State::Completed,
        State::Failed(String::new()),
        State::Cancelled,
    ];
    for (kind, state) in (0u32..).zip(&states) {
        // SAFETY: both take and return a plain number.
        let (is_settled, is_clearable) = unsafe { (settled(kind), clearable(kind)) };
        assert_eq!(
            is_settled != 0,
            state.settled_in_rust(),
            "settled: {state:?}"
        );
        assert_eq!(
            is_clearable != 0,
            state.clearable_in_rust(),
            "clearable: {state:?}"
        );
    }

    // Letters of two to four bytes are laid across every length a scheme is cut at.
    let mut urls: Vec<String> = ["", "dav:/host", "https://host/davs://x", "dávs://x"]
        .map(String::from)
        .to_vec();
    for scheme in ["dav", "DAVS", "WebDAV", "webdavs", "ftp"] {
        for rest in ["", "h", "nas.local/a b.zip?x=1#top", "höst/日本/🎬.mkv"] {
            urls.push(format!("{scheme}://{rest}"));
        }
    }
    for before in 0..12 {
        urls.extend(["é", "日", "🎬"].map(|c| format!("{}{c}{c}", "d".repeat(before))));
    }
    for url in urls {
        // SAFETY: a live string, passed with its own length and only read.
        let dav = unsafe { is_dav(url.as_ptr(), url.len()) };
        assert_eq!(dav != 0, is_webdav_in_rust(&url), "is_webdav: {url}");
        let mut out = vec![0u8; url.len() + 2];
        let mut said = 0u64;
        // SAFETY: every pointer is to a live local, passed with its own length.
        let status = unsafe {
            as_web(
                url.as_ptr(),
                url.len(),
                out.as_mut_ptr(),
                out.len(),
                &mut said,
            )
        };
        assert_eq!(status, 0, "as_web: {url}");
        assert_eq!(
            std::str::from_utf8(&out[..said as usize]).unwrap(),
            as_web_in_rust(&url),
            "as_web: {url}"
        );
    }
}
