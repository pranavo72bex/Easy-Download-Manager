// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The country an address is in, from a compact table of IP blocks shipped with EDM and read
//! offline (gaps rows C11b and C11c): nothing is sent anywhere.
//!
//! The table is `assets/geo/country.bin.gz`, made by `assets/geo/make-table.py` from DB-IP Lite
//! (CC BY 4.0, credited in NOTICE). Gunzipped, its bytes are:
//!
//! * `EGE2`, the number of countries (`u16`, big-endian) and each one's two upper-case letters;
//! * the IPv4 runs, then the IPv6 runs, each: a count (`u32`, big-endian) and that many entries;
//! * an entry: where a run of blocks starts, as the number of blocks since the last entry's start
//!   (an unsigned LEB128, at least 1 but for the first), then the run's country as its place in
//!   the list above plus one, or 0 for a run no country holds. A run lasts until the next starts.
//!
//! A block is an IPv4 /24 or an IPv6 /32 (the address's top 24 or 32 bits). A table that is cut
//! short, has bytes left over, or whose entries are out of order gives `None`, never a panic.

use std::net::IpAddr;

mod names;

const MAGIC: &[u8; 4] = b"EGE2";

/// The blocks of one address family: where each run starts, and its country (0: none).
#[derive(Debug, Default)]
struct Blocks {
    starts: Vec<u32>,
    codes: Vec<u8>,
}

impl Blocks {
    fn find(&self, block: u32) -> Option<u8> {
        let after = self.starts.partition_point(|s| *s <= block);
        match self.codes.get(after.checked_sub(1)?)? {
            0 => None,
            n => Some(*n),
        }
    }
}

/// A table of the countries of IP blocks, read from the shipped file.
#[derive(Debug)]
pub struct GeoTable {
    countries: Vec<[u8; 2]>,
    v4: Blocks,
    v6: Blocks,
}

impl GeoTable {
    /// The table in `gz`, the shipped file; `None` where it is not a gzip file or its table is
    /// not readable.
    pub fn from_gz(gz: &[u8]) -> Option<GeoTable> {
        use std::io::Read;
        let mut bytes = Vec::new();
        // Far more than the shipped table's few megabytes: a bomb stops here.
        flate2::read::GzDecoder::new(gz)
            .take(64 << 20)
            .read_to_end(&mut bytes)
            .ok()?;
        GeoTable::from_bytes(&bytes)
    }

    /// The table in `bytes`, gunzipped; see the module's description.
    pub fn from_bytes(bytes: &[u8]) -> Option<GeoTable> {
        let mut at = Reader { bytes, at: 0 };
        if at.take(4)? != MAGIC {
            return None;
        }
        let n = usize::from(u16::from_be_bytes(at.take(2)?.try_into().ok()?));
        let mut countries = Vec::with_capacity(n);
        for pair in at.take(n.checked_mul(2)?)?.as_chunks::<2>().0 {
            if !pair.iter().all(u8::is_ascii_uppercase) {
                return None;
            }
            countries.push([pair[0], pair[1]]);
        }
        let v4 = at.blocks(countries.len(), u64::from(u32::MAX >> 8))?;
        let v6 = at.blocks(countries.len(), u64::from(u32::MAX))?;
        (at.at == bytes.len()).then_some(GeoTable { countries, v4, v6 })
    }

    /// The two-letter country code of `ip`, or `None` where no run holds it.
    pub fn country_of(&self, ip: IpAddr) -> Option<[u8; 2]> {
        let (blocks, block) = match ip {
            IpAddr::V4(a) => (&self.v4, u32::from(a) >> 8),
            // An IPv4 address carried in an IPv6 one is looked up as the IPv4 it is.
            IpAddr::V6(a) => match a.to_ipv4_mapped() {
                Some(m) => (&self.v4, u32::from(m) >> 8),
                None => (&self.v6, (u128::from(a) >> 96) as u32),
            },
        };
        let n = blocks.find(block)?;
        self.countries.get(usize::from(n).checked_sub(1)?).copied()
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let got = self.bytes.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(got)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1)?.first().copied()
    }

    fn varint(&mut self) -> Option<u64> {
        let mut value = 0u64;
        for shift in (0..).step_by(7).take(5) {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }

    /// One family's runs: starts rising, none past `last`, each country known.
    fn blocks(&mut self, countries: usize, last: u64) -> Option<Blocks> {
        let count = u32::from_be_bytes(self.take(4)?.try_into().ok()?) as usize;
        // An entry is two bytes at the least: a count past what is left is untrue.
        if count > (self.bytes.len() - self.at) / 2 {
            return None;
        }
        let mut out = Blocks {
            starts: Vec::with_capacity(count),
            codes: Vec::with_capacity(count),
        };
        let mut start = 0u64;
        for i in 0..count {
            let step = self.varint()?;
            if i > 0 && step == 0 {
                return None;
            }
            start = start.checked_add(step)?;
            let code = self.byte()?;
            if start > last || usize::from(code) > countries {
                return None;
            }
            out.starts.push(start as u32);
            out.codes.push(code);
        }
        Some(out)
    }
}

/// The English name of the country with `code`, or `None` for a code not in ISO 3166-1.
pub fn country_name(code: [u8; 2]) -> Option<&'static str> {
    let at = names::NAMES.binary_search_by_key(&code, |(c, _)| *c).ok()?;
    Some(names::NAMES[at].1)
}

/// The farthest a server can be, in kilometres, when its answer began `round_trip_ms` after the
/// request left: the signal goes there and back, at most 200 km in a millisecond (light in
/// fibre): half the round trip times 200 km a millisecond. `None` where no time was measured.
pub fn farthest_km(round_trip_ms: u32) -> Option<u32> {
    (round_trip_ms > 0).then(|| round_trip_ms.saturating_mul(100))
}

/// Whether `ip` is an address no country holds: private, loopback, link-local or unspecified.
pub fn is_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => {
            a.is_private()
                || a.is_loopback()
                || a.is_link_local()
                || a.is_unspecified()
                || a.is_broadcast()
                // Carrier-grade NAT, 100.64.0.0/10.
                || (a.octets()[0] == 100 && a.octets()[1] & 0xC0 == 64)
        }
        IpAddr::V6(a) => match a.to_ipv4_mapped() {
            Some(m) => is_local(IpAddr::V4(m)),
            None => {
                a.is_loopback()
                    || a.is_unspecified()
                    // Unique local fc00::/7 and link-local fe80::/10.
                    || a.segments()[0] & 0xFE00 == 0xFC00
                    || a.segments()[0] & 0xFFC0 == 0xFE80
            }
        },
    }
}

#[cfg(test)]
mod tests;
