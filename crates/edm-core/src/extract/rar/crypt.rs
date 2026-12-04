// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A RAR 5 archive's encryption (gaps row C2d), from the format's public description: a key of
//! 256 bits made from the password and a 16-byte salt by PBKDF2 over HMAC-SHA256 with 2^n
//! rounds (n a byte of the record, at most 24), the cipher AES-256 in CBC mode.
//!
//! The same chain of rounds gives three values: after 2^n rounds the key, after 16 more a
//! hash key (which turns a file's CRC32 into an HMAC of it where the file says its checksums
//! are tweaked), after 16 more a value that proves the password, folded to 8 bytes and kept
//! in the record beside a 4-byte sum of it (the first four bytes of its SHA-256).
//!
//! A file's record (in its extra area, type 1) holds its own salt and IV; the archive's
//! (a block of type 4, before every other) holds a salt, and every header after it is a
//! 16-byte IV and the header padded to whole blocks, encrypted under that key.

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use super::header::{damaged, Cursor};
use super::Error;

/// RAR's own limit on the exponent of the rounds.
pub(super) const MOST_COUNT: u8 = 24;

/// SHA-256's block, which HMAC pads its key to.
const BLOCK: usize = 64;

/// An HMAC-SHA256 whose key is set, to be run over many messages.
#[derive(Clone)]
struct Hmac {
    inner: Sha256,
    outer: Sha256,
}

impl Hmac {
    fn new(key: &[u8]) -> Hmac {
        let mut block = [0u8; BLOCK];
        if key.len() > BLOCK {
            let digest = Sha256::digest(key);
            block
                .get_mut(..digest.len())
                .unwrap_or_default()
                .copy_from_slice(&digest);
        } else {
            block
                .get_mut(..key.len())
                .unwrap_or_default()
                .copy_from_slice(key);
        }
        let (mut inner, mut outer) = (Sha256::new(), Sha256::new());
        inner.update(block.map(|b| b ^ 0x36));
        outer.update(block.map(|b| b ^ 0x5C));
        Hmac { inner, outer }
    }

    fn over(&self, parts: &[&[u8]]) -> [u8; 32] {
        let mut inner = self.inner.clone();
        for p in parts {
            inner.update(p);
        }
        let mut outer = self.outer.clone();
        outer.update(inner.finalize());
        outer.finalize().into()
    }
}

/// What the password and a salt make.
#[derive(Clone)]
pub(super) struct Keys {
    pub key: [u8; 32],
    hash_key: [u8; 32],
    check: [u8; 8],
}

impl Keys {
    /// The 8 bytes a record keeps to prove the password.
    #[cfg(test)]
    pub(super) fn proof(&self) -> [u8; 8] {
        self.check
    }
}

/// Runs the chain of rounds: 2^`count` of them for the key.
pub(super) fn derive(password: &str, salt: &[u8; 16], count: u8) -> Keys {
    chain(password, salt, 1u64 << count.min(MOST_COUNT))
}

/// PBKDF2 over HMAC-SHA256 of one block of output, `rounds` rounds for the key, then the 16
/// more that make the hash key and 16 more that make the proof, as RAR's own does it.
fn chain(password: &str, salt: &[u8], rounds: u64) -> Keys {
    let keyed = Hmac::new(password.as_bytes());
    let mut u = keyed.over(&[salt, 1u32.to_be_bytes().as_slice()]);
    let mut folded = u;
    let mut step = |more: u64| {
        for _ in 0..more {
            u = keyed.over(&[u.as_slice()]);
            for (f, x) in folded.iter_mut().zip(u) {
                *f ^= x;
            }
        }
        folded
    };
    let key = step(rounds.saturating_sub(1));
    let hash_key = step(16);
    let last = step(16);
    let mut check = [0u8; 8];
    for (i, b) in last.iter().enumerate() {
        if let Some(c) = check.get_mut(i % 8) {
            *c ^= b;
        }
    }
    Keys {
        key,
        hash_key,
        check,
    }
}

/// How a file or the archive is locked: what its record says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Locked {
    pub salt: [u8; 16],
    pub count: u8,
    /// A file's IV; the archive's headers each carry their own.
    pub iv: [u8; 16],
    /// The proof of the password: 8 bytes and their sum.
    pub check: Option<[u8; 12]>,
    /// The file's CRC32 is stored as an HMAC of it.
    pub tweaked: bool,
}

impl Locked {
    /// Reads the record's fields from `c` (after its type, for a file's; after the block's
    /// common fields, for the archive's, which has no IV and no tweaked checksums).
    pub(super) fn read(c: &mut Cursor, file: bool) -> Result<Locked, Error> {
        let version = c.vint()?;
        if version != 0 {
            return Err(Error::Method(format!(
                "a later RAR encryption (version {version})"
            )));
        }
        let flags = c.vint()?;
        let count = c.byte()?;
        if count > MOST_COUNT {
            return Err(damaged("its encryption asks for too many rounds"));
        }
        let mut salt = [0u8; 16];
        salt.copy_from_slice(c.take(16)?);
        let mut iv = [0u8; 16];
        if file {
            iv.copy_from_slice(c.take(16)?);
        }
        let check = if flags & 0x01 != 0 {
            let mut check = [0u8; 12];
            check.copy_from_slice(c.take(12)?);
            Some(check)
        } else {
            None
        };
        Ok(Locked {
            salt,
            count,
            iv,
            check,
            tweaked: file && flags & 0x02 != 0,
        })
    }

    /// Whether the keys `password` makes are the right ones, where the record can say: a
    /// record with no proof, or one whose sum is wrong (so it proves nothing), is taken to be.
    pub(super) fn proves(&self, keys: &Keys) -> bool {
        let Some(check) = &self.check else {
            return true;
        };
        let (value, sum) = check.split_at(8);
        let made = Sha256::digest(value);
        if made.get(..4) != Some(sum) {
            return true;
        }
        same(value, &keys.check)
    }

    /// A file's CRC32 as the archive keeps it, from the one computed over its bytes.
    pub(super) fn kept_crc(&self, crc: u32, keys: &Keys) -> u32 {
        if !self.tweaked {
            return crc;
        }
        let mac = Hmac::new(&keys.hash_key).over(&[crc.to_le_bytes().as_slice()]);
        mac.chunks(4).fold(0u32, |all, word| {
            let mut w = [0u8; 4];
            w.copy_from_slice(word);
            all ^ u32::from_le_bytes(w)
        })
    }
}

/// Whether two byte strings are equal, taking as long whatever they hold.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// The keys made so far for one password, by salt and exponent: every file of an archive
/// tends to share them, and each is 2^n rounds of HMAC.
pub(super) struct Made<'a> {
    password: &'a str,
    keys: HashMap<([u8; 16], u8), Keys>,
    /// Rounds run so far.
    work: u64,
}

/// The most rounds run for one archive's files in all: a crafted archive could give every file
/// a salt of its own and the most rounds each.
const MOST_WORK: u64 = 1 << 27;

impl<'a> Made<'a> {
    pub(super) fn new(password: &'a str) -> Made<'a> {
        Made {
            password,
            keys: HashMap::new(),
            work: 0,
        }
    }

    pub(super) fn of(&mut self, lock: &Locked) -> Result<&Keys, Error> {
        let at = (lock.salt, lock.count);
        if !self.keys.contains_key(&at) {
            self.work = self.work.saturating_add(1u64 << lock.count.min(MOST_COUNT));
            if self.work > MOST_WORK {
                return Err(Error::TooBig("its password takes far too long to try"));
            }
            self.keys
                .insert(at, derive(self.password, &lock.salt, lock.count));
        }
        self.keys
            .get(&at)
            .ok_or_else(|| damaged("a key that was just made"))
    }
}

#[cfg(test)]
mod tests;
