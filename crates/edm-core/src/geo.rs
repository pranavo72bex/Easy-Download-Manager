// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The country an address is in, from a compact table of IP ranges shipped with EDM and read
//! offline (gaps row C11c): nothing is sent anywhere.
//!
//! The table's bytes, all numbers big-endian:
//!
//! * `EGEO`, then the number of IPv4 ranges (`u32`) and of IPv6 ranges (`u32`);
//! * the IPv4 ranges, 10 bytes each: first address (`u32`), last address (`u32`), country (two
//!   upper-case ASCII letters);
//! * the IPv6 ranges, 34 bytes each: first (`u128`), last (`u128`), country.
//!
//! Each list is sorted by first address, its ranges apart and none ending before it begins. A
//! table that is cut short, has another length than its counts say, or whose ranges are out of
//! order where the search looks gives `None`, never a panic.

use std::net::IpAddr;

const MAGIC: &[u8; 4] = b"EGEO";
const HEADER: usize = 12;
const V4: usize = 10;
const V6: usize = 34;

/// The two-letter country code of `ip` in `table`, or `None` where no range holds it or the table
/// cannot be read.
pub fn country_of(table: &[u8], ip: IpAddr) -> Option<[u8; 2]> {
    if table.get(..4)? != MAGIC {
        return None;
    }
    let count =
        |at: usize| Some(u32::from_be_bytes(table.get(at..at + 4)?.try_into().ok()?) as usize);
    let (v4, v6) = (count(4)?, count(8)?);
    let v4_bytes = v4.checked_mul(V4)?;
    let v6_bytes = v6.checked_mul(V6)?;
    if HEADER.checked_add(v4_bytes)?.checked_add(v6_bytes)? != table.len() {
        return None;
    }
    let (first, second) = table[HEADER..].split_at(v4_bytes);
    match ip {
        IpAddr::V4(a) => find(first, V4, u128::from(u32::from(a)), 4),
        // An IPv4 address carried in an IPv6 one is looked up as the IPv4 it is.
        IpAddr::V6(a) => match a.to_ipv4_mapped() {
            Some(m) => find(first, V4, u128::from(u32::from(m)), 4),
            None => find(second, V6, u128::from(a), 16),
        },
    }
}

/// The country of the range holding `value` among `records` (each `size` bytes, its two addresses
/// `width` bytes wide), by binary search.
fn find(records: &[u8], size: usize, value: u128, width: usize) -> Option<[u8; 2]> {
    let read = |at: usize| -> Option<u128> {
        let mut wide = [0u8; 16];
        wide[16 - width..].copy_from_slice(records.get(at..at + width)?);
        Some(u128::from_be_bytes(wide))
    };
    let (mut low, mut high) = (0, records.len() / size);
    while low < high {
        let mid = low + (high - low) / 2;
        let at = mid * size;
        let (start, end) = (read(at)?, read(at + width)?);
        if start > end {
            return None;
        }
        if value < start {
            high = mid;
        } else if value > end {
            low = mid + 1;
        } else {
            let code = records.get(at + 2 * width..at + 2 * width + 2)?;
            return code
                .iter()
                .all(u8::is_ascii_uppercase)
                .then(|| [code[0], code[1]]);
        }
    }
    None
}

#[cfg(test)]
mod tests;
