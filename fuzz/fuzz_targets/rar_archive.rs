// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

#![no_main]

//! A RAR archive on its own (gaps row H11): EDM's RAR reader and decompressors reached past the
//! magic number at once, as `archives` has to find it by chance. The first byte picks RAR 5's
//! signature, the older formats' or none (a file named `.rar` that is not one).
use std::sync::atomic::AtomicBool;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Some((&pick, body)) = data.split_first() else {
        return;
    };
    let magic: &[u8] = match pick % 3 {
        0 => b"Rar!\x1a\x07\x01\x00",
        1 => b"Rar!\x1a\x07\x00",
        _ => b"",
    };
    let Ok(dir) = tempfile::tempdir() else {
        return;
    };
    let archive = dir.path().join("a.rar");
    let mut file = magic.to_vec();
    file.extend_from_slice(body);
    if std::fs::write(&archive, file).is_err() {
        return;
    }
    let _ = edm_core::extract::extract_in(
        &archive,
        Some(dir.path()),
        &edm_core::extract::Limits::default(),
        &AtomicBool::new(false),
        None,
        &|_, _| {},
    );
});
