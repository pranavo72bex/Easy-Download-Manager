// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! RAR 5's key chain against PBKDF2-HMAC-SHA256's published vectors (RFC 7914, section 11),
//! and the proof of a password.

#![allow(clippy::unwrap_used)]

use super::*;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_key_is_pbkdf2_hmac_sha256_of_the_password_and_salt() {
    // Vectors for the password "password" and the salt "salt".
    for (rounds, want) in [
        (
            1,
            "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b",
        ),
        (
            2,
            "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43",
        ),
        (
            4096,
            "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a",
        ),
    ] {
        assert_eq!(hex(&chain("password", b"salt", rounds).key), want);
    }
}

#[test]
fn the_hash_key_and_proof_are_the_same_chain_run_sixteen_rounds_further() {
    let at = chain("pw", b"salty", 10);
    assert_eq!(at.hash_key, chain("pw", b"salty", 26).key);
    let last = chain("pw", b"salty", 42).key;
    let mut folded = [0u8; 8];
    for (i, b) in last.iter().enumerate() {
        folded[i % 8] ^= b;
    }
    assert_eq!(at.check, folded);
}

#[test]
fn a_proof_accepts_its_password_only_and_a_record_with_none_proves_nothing() {
    let salt = [3u8; 16];
    let right = derive("right", &salt, 3);
    let mut lock = Locked {
        salt,
        count: 3,
        iv: [0; 16],
        check: None,
        tweaked: false,
    };
    assert!(
        lock.proves(&derive("anything", &salt, 3)),
        "no proof, no say"
    );
    let mut check = [0u8; 12];
    check[..8].copy_from_slice(&right.check);
    check[8..].copy_from_slice(&Sha256::digest(right.check)[..4]);
    lock.check = Some(check);
    assert!(lock.proves(&right));
    assert!(!lock.proves(&derive("wrong", &salt, 3)));
    // A sum that does not match the proof is a damaged record, which proves nothing.
    check[11] ^= 1;
    lock.check = Some(check);
    assert!(lock.proves(&derive("wrong", &salt, 3)));
}

#[test]
fn a_tweaked_checksum_is_the_crc_run_through_the_hash_key() {
    let keys = derive("pw", &[1; 16], 2);
    let lock = |tweaked| Locked {
        salt: [1; 16],
        count: 2,
        iv: [0; 16],
        check: None,
        tweaked,
    };
    assert_eq!(lock(false).kept_crc(0x1234_5678, &keys), 0x1234_5678);
    let tweaked = lock(true).kept_crc(0x1234_5678, &keys);
    assert_ne!(tweaked, 0x1234_5678);
    assert_eq!(tweaked, lock(true).kept_crc(0x1234_5678, &keys), "stable");
}

#[test]
fn keys_are_made_once_for_a_salt() {
    let mut made = Made::new("pw");
    let lock = Locked {
        salt: [7; 16],
        count: 2,
        iv: [0; 16],
        check: None,
        tweaked: false,
    };
    let first = made.of(&lock).unwrap().key;
    assert_eq!(made.of(&lock).unwrap().key, first);
    assert_eq!(made.keys.len(), 1);
}

#[test]
fn an_archive_of_many_salts_is_refused_once_the_work_is_past_a_limit() {
    let mut made = Made::new("pw");
    made.work = MOST_WORK;
    let lock = Locked {
        salt: [9; 16],
        count: 1,
        iv: [0; 16],
        check: None,
        tweaked: false,
    };
    assert!(matches!(made.of(&lock), Err(Error::TooBig(_))));
}
