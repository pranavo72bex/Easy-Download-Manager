// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Click'n'Load (gaps row C14): the links a web page hands to a download manager listening on
//! `127.0.0.1:9666`, as a plain list (`/flash/add`) or encrypted (`/flash/addcrypted2`). This
//! module reads what such a page sent; the listening is `edm_shell::clicknload`.
//!
//! The encrypted form is the page's own obfuscation, not secrecy: its key travels in the same
//! request as a script (`jk`), a function that returns the key in hex, and AES-128-CBC takes the
//! key as its vector too. Only that one shape of script is read: a script that computes its
//! key is refused rather than run.

use aes::cipher::{BlockModeDecrypt, InnerIvInit, KeyInit};
use base64::Engine;

/// The most characters of encrypted text read; a list of links is a few kilobytes.
const MOST_CRYPTED: usize = 512 * 1024;

/// The most links taken from one request.
pub const MOST_LINKS: usize = 2000;

/// What a page offered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Offer {
    /// The links, each an `http`, `https`, `ftp` or `ftps` address, in the order sent.
    pub links: Vec<String>,
    /// The package's name where the page gave one.
    pub package: Option<String>,
    /// The password of the archive the links hold, where the page gave one.
    pub passwords: Option<String>,
}

/// The fields of a form body (`application/x-www-form-urlencoded`), decoded.
pub fn form_fields(body: &str) -> Vec<(String, String)> {
    url::form_urlencoded::parse(body.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

/// What the page asked at `path` (`/flash/add` or `/flash/addcrypted2`) with `fields`: its
/// links, or why they cannot be read.
pub fn offer(path: &str, fields: &[(String, String)]) -> Result<Offer, String> {
    let field = |name: &str| {
        fields
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
            .filter(|v| !v.trim().is_empty())
    };
    let text = match path.trim_end_matches('/') {
        "/flash/add" => field("urls")
            .ok_or_else(|| "no links were sent".to_string())?
            .to_string(),
        "/flash/addcrypted2" => {
            let jk = field("jk").ok_or("no key was sent")?;
            let crypted = field("crypted").ok_or("no links were sent")?;
            decrypt(jk, crypted)?
        }
        _ => return Err("not a request EDM answers".into()),
    };
    let links = links_in(&text);
    if links.is_empty() {
        return Err("no link in what was sent".into());
    }
    Ok(Offer {
        links,
        package: field("package").map(|p| p.trim().to_string()),
        passwords: field("passwords").map(|p| p.trim().to_string()),
    })
}

/// The links among the lines of `text`: each an address with a scheme EDM downloads, once, at
/// most [`MOST_LINKS`].
fn links_in(text: &str) -> Vec<String> {
    let mut links: Vec<String> = Vec::new();
    for line in text.split(['\r', '\n', '\0']) {
        let line = line.trim();
        let Ok(parsed) = url::Url::parse(line) else {
            continue;
        };
        if !matches!(parsed.scheme(), "http" | "https" | "ftp" | "ftps") || parsed.host().is_none()
        {
            continue;
        }
        if !links.iter().any(|l| l == line) {
            links.push(line.to_string());
        }
        if links.len() >= MOST_LINKS {
            break;
        }
    }
    links
}

/// The key `jk` (a function that returns it in hex, as `function f(){ return '3132…';}`) holds,
/// as sixteen bytes.
fn key_of(jk: &str) -> Result<[u8; 16], String> {
    let after = jk
        .split_once("return")
        .map(|(_, rest)| rest)
        .ok_or("the key is not a plain function")?;
    let quote = after
        .find(['\'', '"'])
        .ok_or("the key is not a plain function")?;
    let rest = &after[quote + 1..];
    let end = rest
        .find(['\'', '"'])
        .ok_or("the key is not a plain function")?;
    let hex = rest[..end].trim();
    let mut key = [0u8; 16];
    if hex.len() != 32 || !hex.is_ascii() {
        return Err("the key is not sixteen bytes".into());
    }
    for (at, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16)
            .map_err(|_| "the key is not in hex".to_string())?;
    }
    Ok(key)
}

/// `crypted` (base64) decrypted with the key `jk` holds: AES-128-CBC, the key as the vector,
/// the padding of zeros or of PKCS#7 taken off.
fn decrypt(jk: &str, crypted: &str) -> Result<String, String> {
    if crypted.len() > MOST_CRYPTED {
        return Err("too much was sent".into());
    }
    let key = key_of(jk)?;
    // A `+` that a form read as a space.
    let compact: String = crypted
        .chars()
        .map(|c| if c == ' ' { '+' } else { c })
        .filter(|c| !c.is_whitespace())
        .collect();
    let mut data = base64::engine::general_purpose::STANDARD
        .decode(compact.as_bytes())
        .map_err(|_| "what was sent is not base64".to_string())?;
    if data.is_empty() || data.len() % 16 != 0 {
        return Err("what was sent is not whole blocks".into());
    }
    let cipher = aes::Aes128::new_from_slice(&key).map_err(|_| "the key is not usable")?;
    let mut mode = cbc::Decryptor::<aes::Aes128>::inner_iv_slice_init(cipher, &key)
        .map_err(|_| "the key is not usable")?;
    let (blocks, _) = aes::cipher::Block::<aes::Aes128>::slice_as_chunks_mut(&mut data);
    mode.decrypt_blocks(blocks);
    // PKCS#7's padding where it is whole, else the zeros some senders pad with.
    if let Some(&pad) = data.last() {
        let pad = usize::from(pad);
        let n = data.len();
        if (1..=16).contains(&pad) && data[n - pad..].iter().all(|b| usize::from(*b) == pad) {
            data.truncate(n - pad);
        }
    }
    while data.last() == Some(&0) {
        data.pop();
    }
    String::from_utf8(data).map_err(|_| "the key does not open what was sent".into())
}

#[cfg(test)]
mod tests {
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
        assert!(
            none("/flash/addcrypted2", &[("jk", &jk()), ("crypted", "AAAA")]).contains("blocks")
        );
        assert!(
            none("/flash/addcrypted2", &[("jk", &jk()), ("crypted", "!!!")]).contains("base64")
        );
        let big = "A".repeat(MOST_CRYPTED + 4);
        assert!(
            none("/flash/addcrypted2", &[("jk", &jk()), ("crypted", &big)]).contains("too much")
        );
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
}
