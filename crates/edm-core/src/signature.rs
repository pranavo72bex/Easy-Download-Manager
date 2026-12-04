// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A signature published beside a download (`.minisig`, signify's `.sig`) checked against the
//! publisher's public key that the person keeps (gaps row H4). Both formats are an Ed25519
//! signature: signify over the file as it is, minisign over the file as it is (`Ed`) or over
//! its BLAKE2b-512 digest (`ED`, the usual one, read in pieces so a large file is not held).

// Reads outside input: every access is checked.
#![cfg_attr(not(test), deny(clippy::indexing_slicing))]

use std::io::Read;
use std::path::Path;

use base64::Engine;

/// A publisher's key, as minisign's `.pub` or signify's `.pub` file holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKey {
    id: [u8; 8],
    key: [u8; 32],
}

/// A signature as read from its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    prehashed: bool,
    id: [u8; 8],
    sig: [u8; 64],
    /// Minisign's `trusted comment` and the signature over it, where the file has them.
    trusted: Option<(String, [u8; 64])>,
}

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Signed by the key kept; carries the trusted comment where there is one.
    Signed(Option<String>),
    /// The signature is by another key than the one kept.
    OtherKey,
    /// The key's signature does not match the file: changed, or not the publisher's.
    Bad,
}

fn decode(line: &str, len: usize) -> Result<Vec<u8>, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(line.trim())
        .map_err(|_| "not a key or signature (the text is not base64)".to_string())?;
    if bytes.len() != len || bytes.get(..2) != Some(b"Ed") && bytes.get(..2) != Some(b"ED") {
        return Err("not a minisign or signify key or signature".into());
    }
    Ok(bytes)
}

/// The base64 line of a file: the line after the `untrusted comment:`, or the only line.
fn first_data_line(text: &str) -> Option<&str> {
    text.lines()
        .find(|l| !l.trim().is_empty() && !l.starts_with("untrusted comment:"))
}

fn take<const N: usize>(bytes: &[u8], from: usize) -> Result<[u8; N], String> {
    bytes
        .get(from..from + N)
        .and_then(|s| s.try_into().ok())
        .ok_or_else(|| "too short".to_string())
}

impl PublicKey {
    /// A key from the text of its file (or its base64 line alone).
    pub fn parse(text: &str) -> Result<PublicKey, String> {
        let line = first_data_line(text).ok_or("no key in it")?;
        let bytes = decode(line, 42)?;
        if bytes.get(..2) != Some(b"Ed") {
            return Err("not a minisign or signify key".into());
        }
        Ok(PublicKey {
            id: take(&bytes, 2)?,
            key: take(&bytes, 10)?,
        })
    }
}

impl Signature {
    /// A signature from the text of its file.
    pub fn parse(text: &str) -> Result<Signature, String> {
        let line = first_data_line(text).ok_or("no signature in it")?;
        let bytes = decode(line, 74)?;
        let mut lines = text.lines();
        let trusted = lines
            .find_map(|l| l.strip_prefix("trusted comment: "))
            .and_then(|comment| {
                let sig: [u8; 64] = base64::engine::general_purpose::STANDARD
                    .decode(lines.next()?.trim())
                    .ok()?
                    .try_into()
                    .ok()?;
                Some((comment.to_string(), sig))
            });
        Ok(Signature {
            prehashed: bytes.get(..2) == Some(b"ED"),
            id: take(&bytes, 2)?,
            sig: take(&bytes, 10)?,
            trusted,
        })
    }
}

fn verify_raw(key: &[u8; 32], message: &[u8], sig: &[u8; 64]) -> bool {
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key)
        .verify(message, sig)
        .is_ok()
}

/// Checks the file at `path` against `signature` and the key kept.
pub fn check(key: &PublicKey, signature: &Signature, path: &Path) -> std::io::Result<Outcome> {
    if signature.id != key.id {
        return Ok(Outcome::OtherKey);
    }
    let mut file = std::fs::File::open(path)?;
    let ok = if signature.prehashed {
        let mut hash = Blake2b512::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(buf.get(..n).unwrap_or_default());
        }
        verify_raw(&key.key, &hash.finish(), &signature.sig)
    } else {
        let mut whole = Vec::new();
        file.read_to_end(&mut whole)?;
        verify_raw(&key.key, &whole, &signature.sig)
    };
    if !ok {
        return Ok(Outcome::Bad);
    }
    // The trusted comment is believed only with its own signature.
    let comment = match &signature.trusted {
        Some((text, global)) => {
            let mut message = signature.sig.to_vec();
            message.extend_from_slice(text.as_bytes());
            if !verify_raw(&key.key, &message, global) {
                return Ok(Outcome::Bad);
            }
            Some(text.clone())
        }
        None => None,
    };
    Ok(Outcome::Signed(comment))
}

/// A publisher's key the person keeps for a site: its host, or a domain the host is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteKey {
    /// The site, lower case, without a leading dot.
    pub host: String,
    /// The key its files are signed with.
    pub key: PublicKey,
}

impl SiteKey {
    /// Whether `host` is the site or a host under it.
    pub fn covers(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        host == self.host || host.ends_with(&format!(".{}", self.host))
    }
}

/// The keys kept, from the text of the file (`signature.keys`): one per line, the site and then
/// the key's base64 line as a minisign or signify `.pub` file holds it; a line beginning `#`,
/// a blank one and one that does not read are passed over.
pub fn parse_site_keys(text: &str) -> Vec<SiteKey> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let host = words.next()?.trim_matches('.').to_ascii_lowercase();
            let key = PublicKey::parse(words.next()?).ok()?;
            (!host.is_empty()).then_some(SiteKey { host, key })
        })
        .collect()
}

const IV: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];
const SIGMA: [[usize; 16]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];

/// BLAKE2b with a 64-byte digest (RFC 7693), no key.
struct Blake2b512 {
    h: [u64; 8],
    buf: Vec<u8>,
    total: u128,
}

impl Blake2b512 {
    fn new() -> Self {
        let mut h = IV;
        h[0] ^= 0x0101_0000 ^ 64;
        Blake2b512 {
            h,
            buf: Vec::with_capacity(256),
            total: 0,
        }
    }

    fn update(&mut self, data: &[u8]) {
        self.buf.extend_from_slice(data);
        // The last block is held back: it is compressed with the final flag.
        while self.buf.len() > 128 {
            let block: Vec<u8> = self.buf.drain(..128).collect();
            self.total += 128;
            self.compress(&block, false);
        }
    }

    fn finish(mut self) -> [u8; 64] {
        let last = std::mem::take(&mut self.buf);
        self.total += last.len() as u128;
        let mut block = last;
        block.resize(128, 0);
        self.compress(&block, true);
        let mut out = [0u8; 64];
        for (chunk, word) in out.chunks_mut(8).zip(self.h) {
            chunk.copy_from_slice(&word.to_le_bytes());
        }
        out
    }

    // Fixed-size arrays indexed by constants and the permutation table: nothing outside input.
    #[allow(clippy::indexing_slicing)]
    fn compress(&mut self, block: &[u8], last: bool) {
        let mut m = [0u64; 16];
        for (word, bytes) in m.iter_mut().zip(block.chunks(8)) {
            *word = u64::from_le_bytes(bytes.try_into().unwrap_or([0; 8]));
        }
        let mut v = [0u64; 16];
        v[..8].copy_from_slice(&self.h);
        v[8..].copy_from_slice(&IV);
        v[12] ^= self.total as u64;
        v[13] ^= (self.total >> 64) as u64;
        if last {
            v[14] = !v[14];
        }
        for round in 0..12 {
            let s = SIGMA[round % 10];
            let mut g = |a: usize, b: usize, c: usize, d: usize, x: u64, y: u64| {
                v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
                v[d] = (v[d] ^ v[a]).rotate_right(32);
                v[c] = v[c].wrapping_add(v[d]);
                v[b] = (v[b] ^ v[c]).rotate_right(24);
                v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
                v[d] = (v[d] ^ v[a]).rotate_right(16);
                v[c] = v[c].wrapping_add(v[d]);
                v[b] = (v[b] ^ v[c]).rotate_right(63);
            };
            g(0, 4, 8, 12, m[s[0]], m[s[1]]);
            g(1, 5, 9, 13, m[s[2]], m[s[3]]);
            g(2, 6, 10, 14, m[s[4]], m[s[5]]);
            g(3, 7, 11, 15, m[s[6]], m[s[7]]);
            g(0, 5, 10, 15, m[s[8]], m[s[9]]);
            g(1, 6, 11, 12, m[s[10]], m[s[11]]);
            g(2, 7, 8, 13, m[s[12]], m[s[13]]);
            g(3, 4, 9, 14, m[s[14]], m[s[15]]);
        }
        for i in 0..8 {
            self.h[i] ^= v[i] ^ v[i + 8];
        }
    }
}

#[cfg(test)]
mod tests;
