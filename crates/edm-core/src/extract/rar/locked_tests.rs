// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! RAR 5 archives with a password (gaps row C2d), made by these tests' own encoder
//! (`writer.rs`): RAR's own program is not free software and is not in the repository (row
//! C2c), so no archive it made is among them.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::{extract_in_with, Limits};
use super::writer::{greedy, lock, pack, rar5, rar5_locked_headers, File5, Locking};
use super::*;
use std::sync::atomic::AtomicBool;

fn run_locked(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    password: Option<&str>,
) -> Result<Extracted, Error> {
    let archive = dir.join(name);
    fs::write(&archive, bytes).unwrap();
    extract_in_with(
        &archive,
        None,
        password,
        &Limits::default(),
        &AtomicBool::new(false),
        None,
        &|_, _| {},
    )
}

fn text(n: usize) -> Vec<u8> {
    b"a download manager fetches ranges; "
        .iter()
        .cycle()
        .take(n)
        .copied()
        .collect()
}

fn noise(n: usize) -> Vec<u8> {
    let mut x = 5u32;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (x >> 16) as u8
        })
        .collect()
}

/// A stored file whose bytes are `sealed`, `plain` being what it holds.
fn locked_file<'a>(name: &'a str, sealed: &'a Locking, plain: &[u8]) -> File5<'a> {
    let mut f = File5::stored(name, &sealed.sealed);
    f.size = plain.len() as u64;
    f.crc = Some(sealed.crc);
    f.records.push(sealed.record.clone());
    f
}

#[test]
fn a_rar5_archive_with_a_password_opens_with_it_and_not_without() {
    let one = text(5000);
    let two = noise(33);
    // A proof of the password in the first, none in the second; the second's checksum tweaked.
    let a = lock("s3cret", [1; 16], 4, [2; 16], (true, false), &one, &one);
    let b = lock("s3cret", [3; 16], 4, [4; 16], (false, true), &two, &two);
    let archive = rar5(
        0,
        &[
            locked_file("one.txt", &a, &one),
            locked_file("two.bin", &b, &two),
        ],
    );
    let dir = tempfile::tempdir().unwrap();
    let got = run_locked(dir.path(), "locked.rar", &archive, Some("s3cret")).unwrap();
    assert_eq!(fs::read(got.folder.join("one.txt")).unwrap(), one);
    assert_eq!(fs::read(got.folder.join("two.bin")).unwrap(), two);
    assert_eq!((got.files, got.bytes), (2, 5033));

    let none = run_locked(dir.path(), "locked.rar", &archive, None);
    assert!(matches!(none, Err(Error::Encrypted(_))), "{none:?}");
    // The first file proves its password, so the wrong one is found before any file is made.
    let wrong = run_locked(dir.path(), "locked.rar", &archive, Some("S3cret"));
    assert!(matches!(wrong, Err(Error::WrongPassword(_))), "{wrong:?}");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        2,
        "the archive and the one folder the right password made"
    );
    // A file with no proof and a wrong password is found by its checksum, the folder removed.
    let only_b = rar5(0, &[locked_file("two.bin", &b, &two)]);
    let wrong = run_locked(dir.path(), "b.rar", &only_b, Some("nope"));
    assert!(matches!(wrong, Err(Error::WrongPassword(_))), "{wrong:?}");
    assert!(!dir.path().join("b").exists());
}

#[test]
fn a_locked_file_that_is_packed_is_unpacked_after_it_is_decrypted() {
    let plain = text(30_000);
    let packed = pack(&greedy(&[], &plain, 1 << 20));
    let sealed = lock("pw", [9; 16], 3, [8; 16], (true, true), &packed, &plain);
    let mut file = File5::packed("t.txt", &plain, &sealed.sealed, false);
    file.crc = Some(sealed.crc);
    file.records.push(sealed.record.clone());
    let dir = tempfile::tempdir().unwrap();
    let got = run_locked(dir.path(), "p.rar", &rar5(0, &[file]), Some("pw")).unwrap();
    assert_eq!(fs::read(got.folder.join("t.txt")).unwrap(), plain);
}

#[test]
fn an_archive_whose_list_of_files_is_locked_opens_with_its_password() {
    let one = text(700);
    let a = lock("hp", [5; 16], 4, [6; 16], (true, false), &one, &one);
    let files = [locked_file("one.txt", &a, &one)];
    let archive = rar5_locked_headers("hp", true, &files);
    let dir = tempfile::tempdir().unwrap();
    let none = run_locked(dir.path(), "h.rar", &archive, None);
    assert!(matches!(none, Err(Error::Encrypted(_))), "{none:?}");
    let wrong = run_locked(dir.path(), "h.rar", &archive, Some("hq"));
    assert!(matches!(wrong, Err(Error::WrongPassword(_))), "{wrong:?}");
    let got = run_locked(dir.path(), "h.rar", &archive, Some("hp")).unwrap();
    assert_eq!(fs::read(got.folder.join("one.txt")).unwrap(), one);
    // With no proof of the password in its header, a wrong one is still found, by the header.
    let archive = rar5_locked_headers("hp", false, &files);
    let wrong = run_locked(dir.path(), "g.rar", &archive, Some("hq"));
    assert!(matches!(wrong, Err(Error::WrongPassword(_))), "{wrong:?}");
    assert!(run_locked(dir.path(), "g.rar", &archive, Some("hp")).is_ok());
}

#[test]
fn a_locked_file_cut_short_of_a_block_is_damaged_not_a_crash() {
    let one = text(100);
    let a = lock("pw", [1; 16], 2, [2; 16], (true, false), &one, &one);
    let mut cut = a.sealed.clone();
    cut.pop();
    let broken = Locking { sealed: cut, ..a };
    let file = locked_file("one.txt", &broken, &one);
    let dir = tempfile::tempdir().unwrap();
    let got = run_locked(dir.path(), "c.rar", &rar5(0, &[file]), Some("pw"));
    assert!(matches!(got, Err(Error::Unreadable(_))), "{got:?}");
}
