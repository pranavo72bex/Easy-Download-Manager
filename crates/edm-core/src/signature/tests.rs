// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use ring::signature::{Ed25519KeyPair, KeyPair};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn blake2b_matches_the_rfc_vector_and_long_input() {
    let mut h = Blake2b512::new();
    h.update(b"abc");
    assert_eq!(
        hex(&h.finish()),
        "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923"
    );
    // In pieces or whole, across block edges, the same.
    let data: Vec<u8> = (0..1000u32).map(|i| i as u8).collect();
    let mut whole = Blake2b512::new();
    whole.update(&data);
    let mut parts = Blake2b512::new();
    for piece in data.chunks(37) {
        parts.update(piece);
    }
    assert_eq!(whole.finish(), parts.finish());
}

fn pair() -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap()
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn pub_text(pair: &Ed25519KeyPair, id: [u8; 8]) -> String {
    let mut raw = b"Ed".to_vec();
    raw.extend_from_slice(&id);
    raw.extend_from_slice(pair.public_key().as_ref());
    format!("untrusted comment: key\n{}\n", b64(&raw))
}

fn sig_text(alg: &[u8; 2], id: [u8; 8], sig: &[u8]) -> String {
    let mut raw = alg.to_vec();
    raw.extend_from_slice(&id);
    raw.extend_from_slice(sig);
    format!("untrusted comment: sig\n{}\n", b64(&raw))
}

fn file(content: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f.bin");
    std::fs::write(&path, content).unwrap();
    (dir, path)
}

#[test]
fn a_signify_style_signature_over_the_file_is_checked() {
    let pair = pair();
    let id = [1u8; 8];
    let (_d, path) = file(b"the release");
    let sig = pair.sign(b"the release");
    let key = PublicKey::parse(&pub_text(&pair, id)).unwrap();
    let good = Signature::parse(&sig_text(b"Ed", id, sig.as_ref())).unwrap();
    assert_eq!(check(&key, &good, &path).unwrap(), Outcome::Signed(None));
    std::fs::write(&path, b"the release!").unwrap();
    assert_eq!(check(&key, &good, &path).unwrap(), Outcome::Bad);
}

#[test]
fn a_minisign_prehashed_signature_and_its_trusted_comment_are_checked() {
    let pair = pair();
    let id = [2u8; 8];
    let content = vec![9u8; 300_000];
    let (_d, path) = file(&content);
    let mut h = Blake2b512::new();
    h.update(&content);
    let sig = pair.sign(&h.finish());
    let mut msg = sig.as_ref().to_vec();
    msg.extend_from_slice(b"file:f.bin");
    let global = pair.sign(&msg);
    let text = format!(
        "{}trusted comment: file:f.bin\n{}\n",
        sig_text(b"ED", id, sig.as_ref()),
        b64(global.as_ref())
    );
    let key = PublicKey::parse(&pub_text(&pair, id)).unwrap();
    let parsed = Signature::parse(&text).unwrap();
    assert_eq!(
        check(&key, &parsed, &path).unwrap(),
        Outcome::Signed(Some("file:f.bin".into()))
    );
    // A forged trusted comment is refused.
    let forged = text.replace("file:f.bin\n", "file:evil.bin\n");
    let parsed = Signature::parse(&forged).unwrap();
    assert_eq!(check(&key, &parsed, &path).unwrap(), Outcome::Bad);
}

#[test]
fn another_keys_signature_is_said_to_be_another_key() {
    let pair = pair();
    let (_d, path) = file(b"x");
    let key = PublicKey::parse(&pub_text(&pair, [1; 8])).unwrap();
    let sig = Signature::parse(&sig_text(b"Ed", [2; 8], pair.sign(b"x").as_ref())).unwrap();
    assert_eq!(check(&key, &sig, &path).unwrap(), Outcome::OtherKey);
    assert!(PublicKey::parse("garbage").is_err());
    assert!(Signature::parse("").is_err());
}

#[test]
fn the_keys_file_names_a_site_and_a_key_a_line_and_passes_over_the_rest() {
    let pair = pair();
    let line = pub_text(&pair, [3; 8]).lines().nth(1).unwrap().to_string();
    let text =
        format!("# comment\n\nExample.ORG. {line}\nnot-a-key broken\nlonely\n.sub.test {line}\n");
    let keys = parse_site_keys(&text);
    assert_eq!(keys.len(), 2);
    let site = keys.first().unwrap();
    assert_eq!(site.host, "example.org");
    assert!(site.covers("example.org") && site.covers("Downloads.Example.org."));
    assert!(!site.covers("notexample.org") && !site.covers("org"));
    assert_eq!(keys.get(1).unwrap().host, "sub.test");
}
