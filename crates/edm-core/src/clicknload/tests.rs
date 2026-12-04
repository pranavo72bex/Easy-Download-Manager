// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use aes::cipher::BlockModeEncrypt;

const KEY: &str = "00112233445566778899aabbccddeeff";

/// What a page sends: `text` zero-padded to whole blocks, AES-128-CBC with the key as the
/// vector, in base64.
fn crypted(text: &str) -> String {
    let key: Vec<u8> = (0..16)
        .map(|i| u8::from_str_radix(&KEY[i * 2..i * 2 + 2], 16).unwrap())
        .collect();
    let mut data = text.as_bytes().to_vec();
    while !data.len().is_multiple_of(16) {
        data.push(0);
    }
    let cipher = aes::Aes128::new_from_slice(&key).unwrap();
    let mut mode = cbc::Encryptor::<aes::Aes128>::inner_iv_slice_init(cipher, &key).unwrap();
    let (blocks, _) = aes::cipher::Block::<aes::Aes128>::slice_as_chunks_mut(&mut data);
    mode.encrypt_blocks(blocks);
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn jk() -> String {
    format!("function f(){{ return '{KEY}';}}")
}

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn encrypted_links_are_read_with_the_key_the_page_sent() {
    let links = "http://example.com/a.zip\r\nhttps://example.org/b.rar\n\nnot a link\nhttp://example.com/a.zip\n";
    let sent = fields(&[
        ("jk", &jk()),
        ("crypted", &crypted(links)),
        ("package", "Holiday"),
        ("passwords", "secret"),
    ]);
    let offer = offer("/flash/addcrypted2", &sent).unwrap();
    assert_eq!(
        offer.links,
        ["http://example.com/a.zip", "https://example.org/b.rar"]
    );
    assert_eq!(offer.package.as_deref(), Some("Holiday"));
    assert_eq!(offer.passwords.as_deref(), Some("secret"));
}

#[test]
fn a_plus_a_form_read_as_a_space_is_put_back() {
    // Find a text whose encryption holds a `+`, then send it as a form decodes it.
    let mut n = 0;
    let (text, sent) = loop {
        let text = format!("http://example.com/{n}.bin");
        let sent = crypted(&text);
        if sent.contains('+') {
            break (text, sent);
        }
        n += 1;
    };
    let as_form = sent.replace('+', " ");
    let got = offer(
        "/flash/addcrypted2",
        &fields(&[("jk", &jk()), ("crypted", &as_form)]),
    )
    .unwrap();
    assert_eq!(got.links, [text]);
}

#[test]
fn a_plain_list_is_read_and_only_downloadable_schemes_kept() {
    let sent = fields(&[(
        "urls",
        "http://a.example/1\nftp://b.example/2\njavascript:alert(1)\nfile:///etc/passwd\nmagnet:?xt=urn:btih:abc",
    )]);
    let offer = offer("/flash/add", &sent).unwrap();
    assert_eq!(offer.links, ["http://a.example/1", "ftp://b.example/2"]);
}

#[test]
fn what_cannot_be_read_is_refused_with_why() {
    let none = |p: &str, f: &[(&str, &str)]| offer(p, &fields(f)).unwrap_err();
    assert!(none("/flash/add", &[]).contains("no links"));
    assert!(none("/flash/add", &[("urls", "nothing here")]).contains("no link"));
    assert!(none("/other", &[("urls", "http://a.example/")]).contains("not a request"));
    // A key that is a script to run, not a plain return.
    assert!(none(
        "/flash/addcrypted2",
        &[("jk", "function f(){ return k();}"), ("crypted", "AAAA")]
    )
    .contains("key"));
    // A key of the wrong size or not hex.
    assert!(none(
        "/flash/addcrypted2",
        &[("jk", "function f(){ return 'abcd';}"), ("crypted", "AAAA")]
    )
    .contains("sixteen"));
    let not_hex = format!("function f(){{ return '{}';}}", "zz".repeat(16));
    assert!(none(
        "/flash/addcrypted2",
        &[("jk", &not_hex), ("crypted", "AAAA")]
    )
    .contains("hex"));
    // The wrong key opens nothing readable.
    let wrong = jk().replace("0011", "1100");
    let said = none(
        "/flash/addcrypted2",
        &[("jk", &wrong), ("crypted", &crypted("http://a.example/x"))],
    );
    assert!(said.contains("key") || said.contains("no link"), "{said}");
    // Not whole blocks, not base64, too much.
    assert!(none("/flash/addcrypted2", &[("jk", &jk()), ("crypted", "AAAA")]).contains("blocks"));
    assert!(none("/flash/addcrypted2", &[("jk", &jk()), ("crypted", "!!!")]).contains("base64"));
    let big = "A".repeat(MOST_CRYPTED + 4);
    assert!(none("/flash/addcrypted2", &[("jk", &jk()), ("crypted", &big)]).contains("too much"));
}

#[test]
fn no_more_than_the_most_links_are_taken() {
    let many: String = (0..MOST_LINKS + 50)
        .map(|i| format!("http://example.com/{i}\n"))
        .collect();
    let offer = offer("/flash/add", &fields(&[("urls", &many)])).unwrap();
    assert_eq!(offer.links.len(), MOST_LINKS);
}

#[test]
fn a_form_body_is_decoded() {
    let got = form_fields("urls=http%3A%2F%2Fa.example%2Fx+y&package=P");
    assert_eq!(got[0], ("urls".into(), "http://a.example/x y".into()));
    assert_eq!(got[1], ("package".into(), "P".into()));
}
