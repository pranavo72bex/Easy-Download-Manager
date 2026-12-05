// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Who signed a downloaded program (gaps row H3), read from the file alone and shown as read:
//! no chain is checked, no revocation asked, nothing leaves this computer. An APK's signing
//! block (schemes 2, 3 and 3.1) is read here; a Windows program's and a macOS app's wait for
//! their own steps.
//!
//! What is read is a certificate's subject and its SHA-256 fingerprint. The fingerprint says
//! "the same key as the last release"; the subject is what that key's owner called themselves,
//! which anyone can write, so it is never shown as a statement that the publisher is who it says.

// Reads outside input: every access is checked.
#![cfg_attr(not(test), deny(clippy::indexing_slicing))]

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use sha2::{Digest, Sha256};

/// The most of a signing block read: a certificate chain is a few kilobytes; one larger than
/// this is not read.
const MOST_BLOCK: u64 = 2 * 1024 * 1024;

/// Who a file says signed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signer {
    /// The certificate's subject, the common name and the organisation where it has them
    /// (`Example Ltd`, `Android Debug`), or its whole subject's words.
    pub subject: String,
    /// The SHA-256 of the certificate, lower-case hex.
    pub fingerprint: String,
}

/// What reading a file found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// Signed; by whom it says.
    Signed(Signer),
    /// A file of the kind that is signed, and has no signature.
    NotSigned,
    /// Not a kind of file whose signer is read here, or one that did not read.
    Unknown,
}

/// The signer of the file at `path`, by what it is (only `.apk` so far).
pub fn of(path: &Path) -> std::io::Result<Found> {
    let name = path.to_string_lossy().to_ascii_lowercase();
    if name.ends_with(".apk") {
        return apk(path);
    }
    Ok(Found::Unknown)
}

const EOCD_SIGNATURE: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const BLOCK_MAGIC: &[u8; 16] = b"APK Sig Block 42";
/// The ids of the signature schemes' values in the signing block: 2, 3 and 3.1.
const SCHEME_IDS: [u32; 3] = [0x7109_871a, 0xf053_68c0, 0x1b93_ad61];

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        bytes.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

/// A length-prefixed (u32) piece at the start of `bytes` and what follows it.
fn prefixed(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let len = usize::try_from(u32_at(bytes, 0)?).ok()?;
    let end = len.checked_add(4)?;
    Some((bytes.get(4..end)?, bytes.get(end..)?))
}

fn apk(path: &Path) -> std::io::Result<Found> {
    let mut file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    // The end of central directory record is within the last 64 KiB and a little more.
    let tail_len = size.min(64 * 1024 + 22);
    file.seek(SeekFrom::Start(size - tail_len))?;
    let mut tail = vec![0u8; usize::try_from(tail_len).unwrap_or(0)];
    file.read_exact(&mut tail)?;
    let Some(eocd) = tail.windows(4).rposition(|w| w == EOCD_SIGNATURE) else {
        return Ok(Found::Unknown);
    };
    let Some(directory) = tail
        .get(eocd..)
        .and_then(|record| u32_at(record, 16))
        .map(u64::from)
    else {
        return Ok(Found::Unknown);
    };
    // The block ends where the central directory begins: its size, then the magic, are last.
    if directory < 32 || directory > size {
        return Ok(Found::NotSigned);
    }
    file.seek(SeekFrom::Start(directory - 24))?;
    let mut footer = [0u8; 24];
    file.read_exact(&mut footer)?;
    if footer.get(8..) != Some(&BLOCK_MAGIC[..]) {
        return Ok(Found::NotSigned);
    }
    let Some(block_size) = u64_at(&footer, 0) else {
        return Ok(Found::Unknown);
    };
    // The size counts itself at the start and the footer, less its own eight.
    if !(24..=MOST_BLOCK).contains(&block_size) || block_size + 8 > directory {
        return Ok(Found::Unknown);
    }
    file.seek(SeekFrom::Start(directory - block_size - 8))?;
    let mut block = vec![0u8; usize::try_from(block_size + 8).unwrap_or(0)];
    file.read_exact(&mut block)?;
    // The pairs: between the leading size and the footer's size and magic.
    let Some(mut pairs) = block.get(8..block.len().saturating_sub(24)) else {
        return Ok(Found::Unknown);
    };
    while !pairs.is_empty() {
        let (Some(len), Some(id)) = (u64_at(pairs, 0), u32_at(pairs, 8)) else {
            break;
        };
        let Some(end) = usize::try_from(len).ok().and_then(|l| l.checked_add(8)) else {
            break;
        };
        let Some(value) = pairs.get(12..end) else {
            break;
        };
        if SCHEME_IDS.contains(&id) {
            if let Some(certificate) = first_certificate(value) {
                return Ok(Found::Signed(describe(certificate)));
            }
        }
        pairs = pairs.get(end..).unwrap_or_default();
    }
    Ok(Found::NotSigned)
}

/// The first signer's first certificate (DER) in a scheme's value: signers, then the first
/// signer, whose signed data holds digests, then certificates.
fn first_certificate(value: &[u8]) -> Option<&[u8]> {
    let (signers, _) = prefixed(value)?;
    let (signer, _) = prefixed(signers)?;
    let (signed_data, _) = prefixed(signer)?;
    let (_digests, rest) = prefixed(signed_data)?;
    let (certificates, _) = prefixed(rest)?;
    let (first, _) = prefixed(certificates)?;
    Some(first)
}

fn describe(certificate: &[u8]) -> Signer {
    let fingerprint = crate::hex::encode(Sha256::digest(certificate));
    let subject = subject_of(certificate).unwrap_or_default();
    Signer {
        subject,
        fingerprint,
    }
}

/// One DER element at the start of `bytes`: its tag, its content, and what follows it.
fn der(bytes: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let tag = *bytes.first()?;
    let first = *bytes.get(1)?;
    let (len, header) = if first < 0x80 {
        (usize::from(first), 2usize)
    } else {
        let count = usize::from(first & 0x7f);
        if count == 0 || count > 4 {
            return None;
        }
        let mut len = 0usize;
        for byte in bytes.get(2..2 + count)? {
            len = len.checked_mul(256)?.checked_add(usize::from(*byte))?;
        }
        (len, 2 + count)
    };
    let end = header.checked_add(len)?;
    Some((tag, bytes.get(header..end)?, bytes.get(end..)?))
}

/// The words of a certificate's subject: its organisation and common name, as it names them.
fn subject_of(certificate: &[u8]) -> Option<String> {
    let (_, cert, _) = der(certificate)?;
    let (_, tbs, _) = der(cert)?;
    let mut rest = tbs;
    // The version, where there is one, is a context tag [0].
    let (tag, _, after) = der(rest)?;
    if tag == 0xa0 {
        rest = after;
    }
    // Serial number, signature algorithm, issuer, validity, then the subject.
    for _ in 0..4 {
        rest = der(rest)?.2;
    }
    let (_, subject, _) = der(rest)?;
    let mut organisation = None;
    let mut common = None;
    let mut names = subject;
    while !names.is_empty() {
        let (_, set, after) = der(names)?;
        names = after;
        let (_, pair, _) = der(set)?;
        let (_, oid, value) = der(pair)?;
        let (_, text, _) = der(value)?;
        let text = String::from_utf8_lossy(text).trim().to_string();
        match oid {
            [0x55, 0x04, 0x03] => common = Some(text),
            [0x55, 0x04, 0x0a] => organisation = Some(text),
            _ => {}
        }
    }
    match (common, organisation) {
        (Some(c), Some(o)) if c != o => Some(format!("{c} ({o})")),
        (Some(name), _) | (None, Some(name)) => Some(name),
        (None, None) => None,
    }
    .map(|s| s.chars().take(200).collect())
}

#[cfg(test)]
mod tests;
