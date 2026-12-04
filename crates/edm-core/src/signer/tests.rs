// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use std::io::Write;

fn element(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    if content.len() < 0x80 {
        out.push(content.len() as u8);
    } else {
        out.extend_from_slice(&[0x82, (content.len() >> 8) as u8, content.len() as u8]);
    }
    out.extend_from_slice(content);
    out
}

fn name(common: &str, organisation: &str) -> Vec<u8> {
    let part = |oid: &[u8], text: &str| {
        let pair = [element(0x06, oid), element(0x0c, text.as_bytes())].concat();
        element(0x31, &element(0x30, &pair))
    };
    element(
        0x30,
        &[
            part(&[0x55, 0x04, 0x03], common),
            part(&[0x55, 0x04, 0x0a], organisation),
        ]
        .concat(),
    )
}

/// A certificate with the parts a reader walks (not one that verifies).
fn certificate(common: &str, organisation: &str) -> Vec<u8> {
    let tbs = [
        element(0xa0, &element(0x02, &[2])),
        element(0x02, &[1]),
        element(0x30, &element(0x06, &[0x2a, 0x03])),
        name("Issuer", "Issuer"),
        element(
            0x30,
            &[
                element(0x17, b"260101000000Z"),
                element(0x17, b"360101000000Z"),
            ]
            .concat(),
        ),
        name(common, organisation),
        element(0x30, &[]),
    ]
    .concat();
    element(
        0x30,
        &[element(0x30, &tbs), element(0x30, &[]), element(0x03, &[0])].concat(),
    )
}

fn prefix(bytes: &[u8]) -> Vec<u8> {
    [(bytes.len() as u32).to_le_bytes().to_vec(), bytes.to_vec()].concat()
}

/// A v2 scheme value holding one signer with `cert`.
fn scheme_value(cert: &[u8]) -> Vec<u8> {
    let signed_data = [prefix(&[]), prefix(&prefix(cert)), prefix(&[])].concat();
    let signer = [prefix(&signed_data), prefix(&[]), prefix(&[])].concat();
    prefix(&prefix(&signer))
}

/// An archive with the signing block `pairs` before its central directory, as an APK has.
fn apk_with(pairs: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut bytes));
        zip.start_file("classes.dex", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"dex\n035\0").unwrap();
        zip.finish().unwrap();
    }
    if pairs.is_empty() {
        return bytes;
    }
    let mut body = Vec::new();
    for (id, value) in pairs {
        body.extend_from_slice(&((value.len() as u64) + 4).to_le_bytes());
        body.extend_from_slice(&id.to_le_bytes());
        body.extend_from_slice(value);
    }
    let size = (body.len() + 24) as u64;
    let mut block = size.to_le_bytes().to_vec();
    block.extend_from_slice(&body);
    block.extend_from_slice(&size.to_le_bytes());
    block.extend_from_slice(b"APK Sig Block 42");
    let eocd = bytes.len() - 22;
    let directory = u32::from_le_bytes(bytes[eocd + 16..eocd + 20].try_into().unwrap()) as usize;
    let moved = (directory + block.len()) as u32;
    bytes[eocd + 16..eocd + 20].copy_from_slice(&moved.to_le_bytes());
    bytes.splice(directory..directory, block);
    bytes
}

fn written(bytes: &[u8], name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

#[test]
fn an_apk_names_the_certificate_that_signed_it() {
    let cert = certificate("Example Release", "Example Ltd");
    // Another pair first, as real blocks have padding and other schemes' values.
    let apk = apk_with(&[
        (0x42726577, vec![0; 8]),
        (SCHEME_IDS[0], scheme_value(&cert)),
    ]);
    let (_dir, path) = written(&apk, "app.APK");
    let found = of(&path).unwrap();
    assert_eq!(
        found,
        Found::Signed(Signer {
            subject: "Example Release (Example Ltd)".into(),
            fingerprint: crate::hex::encode(Sha256::digest(&cert)),
        })
    );
}

#[test]
fn an_apk_with_a_later_scheme_is_read_too() {
    let cert = certificate("Android Debug", "Android Debug");
    let apk = apk_with(&[(SCHEME_IDS[1], scheme_value(&cert))]);
    let (_dir, path) = written(&apk, "debug.apk");
    match of(&path).unwrap() {
        Found::Signed(signer) => assert_eq!(signer.subject, "Android Debug"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_apk_with_no_signing_block_is_said_not_to_be_signed() {
    let (_dir, path) = written(&apk_with(&[]), "plain.apk");
    assert_eq!(of(&path).unwrap(), Found::NotSigned);
    let (_dir, path) = written(&apk_with(&[(0x42726577, vec![1; 4])]), "padded.apk");
    assert_eq!(of(&path).unwrap(), Found::NotSigned);
}

#[test]
fn a_file_of_another_kind_is_unknown() {
    let (_dir, path) = written(&apk_with(&[]), "setup.exe");
    assert_eq!(of(&path).unwrap(), Found::Unknown);
}

#[test]
fn a_damaged_apk_is_read_without_a_panic_whatever_is_cut() {
    let cert = certificate("Example Release", "Example Ltd");
    let apk = apk_with(&[(SCHEME_IDS[0], scheme_value(&cert))]);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cut.apk");
    for cut in (0..apk.len()).step_by(7) {
        std::fs::write(&path, &apk[..cut]).unwrap();
        let _ = of(&path);
    }
    // And bytes changed inside the block.
    for at in (0..apk.len()).step_by(11) {
        let mut broken = apk.clone();
        broken[at] ^= 0xff;
        std::fs::write(&path, &broken).unwrap();
        let _ = of(&path);
    }
}
