// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use std::net::{Ipv4Addr, Ipv6Addr};

fn varint(mut n: u64, out: &mut Vec<u8>) {
    while n >= 0x80 {
        out.push((n & 0x7F) as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// A table: its countries, then each family's `(start block, country number)` entries.
fn table(countries: &[&[u8; 2]], v4: &[(u32, u8)], v6: &[(u32, u8)]) -> Vec<u8> {
    let mut out = b"EGE2".to_vec();
    out.extend((countries.len() as u16).to_be_bytes());
    for c in countries {
        out.extend(*c);
    }
    for entries in [v4, v6] {
        out.extend((entries.len() as u32).to_be_bytes());
        let mut before = 0;
        for (start, code) in entries {
            varint(u64::from(*start - before), &mut out);
            out.push(*code);
            before = *start;
        }
    }
    out
}

fn v4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(a, b, c, d))
}

fn block(a: u8, b: u8, c: u8) -> u32 {
    u32::from_be_bytes([0, a, b, c])
}

fn read(bytes: &[u8]) -> Option<GeoTable> {
    GeoTable::from_bytes(bytes)
}

#[test]
fn an_address_is_found_in_its_run_and_one_in_a_gap_is_not() {
    let t = read(&table(
        &[b"AA", b"BB"],
        &[
            (block(10, 0, 0), 1),
            (block(10, 0, 1), 0),
            (block(10, 0, 4), 2),
            (block(10, 0, 8), 0),
            (block(255, 255, 255), 1),
        ],
        &[(1 << 28, 2), ((1 << 28) + 5, 0)],
    ))
    .unwrap();
    assert_eq!(t.country_of(v4(10, 0, 0, 0)), Some(*b"AA"));
    assert_eq!(t.country_of(v4(10, 0, 0, 255)), Some(*b"AA"));
    assert_eq!(t.country_of(v4(10, 0, 4, 7)), Some(*b"BB"));
    assert_eq!(t.country_of(v4(10, 0, 7, 255)), Some(*b"BB"));
    assert_eq!(t.country_of(v4(255, 255, 255, 255)), Some(*b"AA"));
    // In a gap, before the first run and after the last run's end.
    assert_eq!(t.country_of(v4(10, 0, 1, 0)), None);
    assert_eq!(t.country_of(v4(10, 0, 8, 0)), None);
    assert_eq!(t.country_of(v4(9, 255, 255, 255)), None);
    // IPv6 by its top 32 bits, and an IPv4 address carried in one.
    let six = |top: u32| IpAddr::V6(Ipv6Addr::from((u128::from(top) << 96) + 77));
    assert_eq!(t.country_of(six(1 << 28)), Some(*b"BB"));
    assert_eq!(t.country_of(six((1 << 28) + 4)), Some(*b"BB"));
    assert_eq!(t.country_of(six((1 << 28) + 5)), None);
    assert_eq!(t.country_of(six(5)), None);
    assert_eq!(
        t.country_of(IpAddr::V6(Ipv4Addr::new(10, 0, 4, 7).to_ipv6_mapped())),
        Some(*b"BB")
    );
}

#[test]
fn a_table_cut_short_or_wrong_is_nothing_and_no_panic() {
    let t = table(&[b"AA"], &[(0, 1), (300, 0)], &[(2, 1)]);
    assert!(read(&t).is_some());
    for n in 0..t.len() {
        assert!(read(&t[..n]).is_none(), "cut to {n}");
    }
    let mut long = t.clone();
    long.push(0);
    assert!(read(&long).is_none());
    let mut wrong = t.clone();
    wrong[0] = b'X';
    assert!(read(&wrong).is_none());
    // A country that is not letters, one not in the list, starts out of order, a block past the
    // end of its family, and counts too large to be real.
    assert!(read(&table(&[b"a1"], &[], &[])).is_none());
    assert!(read(&table(&[b"AA"], &[(0, 2)], &[])).is_none());
    assert!(read(&table(&[b"AA"], &[(5, 1), (5, 0)], &[])).is_none());
    assert!(read(&table(&[b"AA"], &[(1 << 24, 1)], &[])).is_none());
    let mut huge = b"EGE2\0\0".to_vec();
    huge.extend(u32::MAX.to_be_bytes());
    huge.extend(u32::MAX.to_be_bytes());
    assert!(read(&huge).is_none());
}

#[test]
fn a_gzipped_table_is_read_and_a_bomb_or_junk_is_not() {
    use std::io::Write;
    let raw = table(&[b"DE"], &[(block(1, 2, 3), 1)], &[]);
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&raw).unwrap();
    let gz = gz.finish().unwrap();
    let t = GeoTable::from_gz(&gz).unwrap();
    assert_eq!(t.country_of(v4(1, 2, 3, 4)), Some(*b"DE"));
    assert!(GeoTable::from_gz(b"not gzip").is_none());
    assert!(GeoTable::from_gz(&gz[..gz.len() - 5]).is_none());
}

#[test]
fn the_shipped_table_places_well_known_addresses() {
    let gz = include_bytes!("../../../../assets/geo/country.bin.gz");
    let t = GeoTable::from_gz(gz).expect("the shipped table reads");
    let code = |ip: &str| t.country_of(ip.parse().unwrap());
    assert_eq!(code("17.253.144.10"), Some(*b"US"));
    assert_eq!(code("87.186.0.1"), Some(*b"DE"));
    // Some IPv6 address is placed too.
    assert!(code("2a00:1450:4001::1").is_some() || code("2001:4860:4860::8888").is_some());
    // The reserved ranges are no country's.
    assert_eq!(code("127.0.0.1"), None);
    assert_eq!(code("10.1.2.3"), None);
}

#[test]
fn names_are_sorted_and_found() {
    assert!(names::NAMES.windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(country_name(*b"DE"), Some("Germany"));
    assert_eq!(country_name(*b"US"), Some("United States"));
    assert_eq!(country_name(*b"QQ"), None);
}

#[test]
fn the_farthest_a_server_can_be_is_half_the_round_trip_at_light_in_fibre() {
    assert_eq!(farthest_km(0), None);
    assert_eq!(farthest_km(1), Some(100));
    assert_eq!(farthest_km(9), Some(900));
    assert_eq!(farthest_km(u32::MAX), Some(u32::MAX));
}

#[test]
fn private_loopback_and_link_local_addresses_are_local() {
    for local in [
        "127.0.0.1",
        "10.0.0.5",
        "192.168.1.1",
        "172.16.0.9",
        "169.254.1.1",
        "100.64.0.1",
        "0.0.0.0",
        "::1",
        "fd12::1",
        "fe80::1",
        "::ffff:192.168.0.1",
    ] {
        assert!(is_local(local.parse().unwrap()), "{local}");
    }
    for public in [
        "8.8.8.8",
        "100.128.0.1",
        "2001:4860:4860::8888",
        "::ffff:8.8.8.8",
    ] {
        assert!(!is_local(public.parse().unwrap()), "{public}");
    }
}
