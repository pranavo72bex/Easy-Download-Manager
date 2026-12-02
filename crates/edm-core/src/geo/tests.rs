// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use std::net::{Ipv4Addr, Ipv6Addr};

/// A table of IPv4 ranges `(first, last, country)` and IPv6 ones.
fn table(v4: &[(u32, u32, &[u8; 2])], v6: &[(u128, u128, &[u8; 2])]) -> Vec<u8> {
    let mut out = b"EGEO".to_vec();
    out.extend((v4.len() as u32).to_be_bytes());
    out.extend((v6.len() as u32).to_be_bytes());
    for (a, b, c) in v4 {
        out.extend(a.to_be_bytes());
        out.extend(b.to_be_bytes());
        out.extend(*c);
    }
    for (a, b, c) in v6 {
        out.extend(a.to_be_bytes());
        out.extend(b.to_be_bytes());
        out.extend(*c);
    }
    out
}

fn v4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(a, b, c, d))
}

#[test]
fn an_address_is_found_in_its_range_and_one_outside_every_range_is_not() {
    let ten = u32::from(Ipv4Addr::new(10, 0, 0, 0));
    let t = table(
        &[
            (ten, ten + 255, b"AA"),
            (ten + 1024, ten + 2047, b"BB"),
            (u32::MAX - 9, u32::MAX, b"CC"),
        ],
        &[(1 << 100, (1 << 100) + 99, b"DD")],
    );
    assert_eq!(country_of(&t, v4(10, 0, 0, 0)), Some(*b"AA"));
    assert_eq!(country_of(&t, v4(10, 0, 0, 255)), Some(*b"AA"));
    assert_eq!(country_of(&t, v4(10, 0, 4, 7)), Some(*b"BB"));
    assert_eq!(country_of(&t, v4(255, 255, 255, 255)), Some(*b"CC"));
    // Between ranges, before the first, after the last of its list.
    assert_eq!(country_of(&t, v4(10, 0, 1, 0)), None);
    assert_eq!(country_of(&t, v4(9, 255, 255, 255)), None);
    assert_eq!(country_of(&t, v4(10, 0, 8, 0)), None);
    // IPv6, and an IPv4 address carried in one.
    assert_eq!(
        country_of(&t, IpAddr::V6(Ipv6Addr::from((1u128 << 100) + 5))),
        Some(*b"DD")
    );
    assert_eq!(
        country_of(&t, IpAddr::V6(Ipv6Addr::from(1u128 << 99))),
        None
    );
    assert_eq!(
        country_of(&t, IpAddr::V6(Ipv4Addr::new(10, 0, 4, 7).to_ipv6_mapped())),
        Some(*b"BB")
    );
}

#[test]
fn a_table_cut_short_or_wrong_is_nothing_and_no_panic() {
    let t = table(&[(0, 100, b"AA")], &[]);
    let ip = v4(0, 0, 0, 5);
    assert_eq!(country_of(&t, ip), Some(*b"AA"));
    for n in 0..t.len() {
        assert_eq!(country_of(&t[..n], ip), None, "cut to {n}");
    }
    let mut long = t.clone();
    long.push(0);
    assert_eq!(country_of(&long, ip), None);
    let mut wrong = t.clone();
    wrong[0] = b'X';
    assert_eq!(country_of(&wrong, ip), None);
    // A range that ends before it begins, and a country that is not letters.
    assert_eq!(country_of(&table(&[(100, 0, b"AA")], &[]), ip), None);
    assert_eq!(country_of(&table(&[(0, 100, b"a1")], &[]), ip), None);
    // Counts too large to be real.
    let mut huge = b"EGEO".to_vec();
    huge.extend(u32::MAX.to_be_bytes());
    huge.extend(u32::MAX.to_be_bytes());
    assert_eq!(country_of(&huge, ip), None);
}
