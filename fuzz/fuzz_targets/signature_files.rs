// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

#![no_main]

//! The text a server publishes as a signature, and the keys file the person keeps (gaps rows
//! H4, H11): read as text, an error or nothing for anything malformed, never a panic; and a
//! signature that does read is checked against a file and a key that read, without one.
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let _ = edm_core::signature::parse_site_keys(&text);
    let key = edm_core::signature::PublicKey::parse(&text);
    let signature = edm_core::signature::Signature::parse(&text);
    if let (Ok(key), Ok(signature)) = (key, signature) {
        let _ = edm_core::signature::check(&key, &signature, std::path::Path::new("/dev/null"));
    }
});
