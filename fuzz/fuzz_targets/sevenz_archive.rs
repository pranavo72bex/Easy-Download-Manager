// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

#![no_main]

//! A 7z archive on its own (gaps row H11): EDM's 7z reader and its LZMA and filter decoders
//! reached past the signature at once, and opened a second time with a password, which an
//! encrypted archive's header and key derivation read differently.
use std::sync::atomic::AtomicBool;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Ok(dir) = tempfile::tempdir() else {
        return;
    };
    let archive = dir.path().join("a.7z");
    let mut file = b"7z\xbc\xaf\x27\x1c".to_vec();
    file.extend_from_slice(data);
    if std::fs::write(&archive, file).is_err() {
        return;
    }
    for password in [None, Some("fuzz")] {
        let _ = edm_core::extract::extract_in_with(
            &archive,
            Some(dir.path()),
            password,
            &edm_core::extract::Limits::default(),
            &AtomicBool::new(false),
            None,
            &|_, _| {},
        );
    }
});
