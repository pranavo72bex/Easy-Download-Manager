// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

#[test]
fn behind_a_proxy_only_http_trackers_are_kept() {
    let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567\
        &tr=udp%3A%2F%2Ft.example%3A6969&tr=http%3A%2F%2Ft.example%2Fannounce&dn=x";
    let kept = tcp_trackers_of_magnet(magnet).unwrap();
    assert!(!kept.contains("udp"), "{kept}");
    assert!(kept.contains("tr=http%3A%2F%2Ft.example%2Fannounce") && kept.contains("dn=x"));
    assert!(tcp_trackers_of_magnet(
        "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&tr=udp%3A%2F%2Fa%3A1"
    )
    .is_err());

    // A .torrent: the udp tracker dropped, the info kept byte for byte.
    let info = b"d6:lengthi3e4:name1:x12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaae";
    let b = |s: &str| format!("{}:{s}", s.len());
    let (udp, http) = ("udp://t.example:69", "http://t.example/announce");
    let mut file = format!(
        "d{}{}{}ll{}el{}ee{}",
        b("announce"),
        b(udp),
        b("announce-list"),
        b(udp),
        b(http),
        b("info")
    )
    .into_bytes();
    file.extend_from_slice(info);
    file.push(b'e');
    let before = librqbit::torrent_from_bytes(&file).unwrap().info_hash;
    let kept = tcp_trackers_of(&file).unwrap();
    let parsed = librqbit::torrent_from_bytes(&kept).unwrap();
    assert_eq!(parsed.info_hash, before, "another torrent");
    let trackers: Vec<String> = parsed
        .iter_announce()
        .map(|t| String::from_utf8_lossy(t.as_ref()).into_owned())
        .collect();
    assert_eq!(trackers, ["http://t.example/announce"]);
}

#[test]
fn a_torrent_with_only_udp_trackers_or_none_is_refused_behind_a_proxy() {
    let info = b"d6:lengthi3e4:name1:x12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaae";
    let mut udp_only = b"d8:announce18:udp://t.example:694:info".to_vec();
    udp_only.extend_from_slice(info);
    udp_only.push(b'e');
    let mut none = b"d4:info".to_vec();
    none.extend_from_slice(info);
    none.push(b'e');
    for file in [udp_only, none] {
        let why = tcp_trackers_of(&file).unwrap_err().to_string();
        assert!(why.contains("http or https trackers"), "{why}");
    }
    let why = tcp_trackers_of(b"not bencode").unwrap_err().to_string();
    assert!(why.contains("not a torrent"), "{why}");
}

#[test]
fn only_a_socks5_proxy_can_carry_a_swarm() {
    assert!(matches!(swarm_proxy(None), Ok(None)));
    let Ok(Some(socks)) = swarm_proxy(Some(concat!("socks5://u:", "p", "@h:1080"))) else {
        panic!("a SOCKS5 proxy was not handed to the swarm");
    };
    assert_eq!(socks.as_str(), concat!("socks5://u:", "p", "@h:1080"));
    // What EDM's settings hand out, in the spelling the engine reads.
    let Ok(Some(remote)) = swarm_proxy(Some(concat!("socks5h://u:", "p", "@h:1080"))) else {
        panic!("a SOCKS5 proxy that resolves names was not handed to the swarm");
    };
    assert_eq!(remote.as_str(), concat!("socks5://u:", "p", "@h:1080"));
    // An HTTP proxy cannot carry a peer connection, and going around it
    // is the one thing a configured proxy must never see.
    let Err(refused) = swarm_proxy(Some("http://h:8080")) else {
        panic!("an HTTP proxy was accepted for a swarm");
    };
    assert!(refused.to_string().contains("SOCKS5"), "{refused}");
}

#[test]
fn trackers_added_to_a_row_stand_beside_its_own() {
    // A magnet: each added address is a `tr=` after what it has.
    let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
    let with = magnet_with_trackers(magnet, &["udp://t.example:69".to_string()]);
    assert!(with.starts_with(magnet) && with.ends_with("&tr=udp%3A%2F%2Ft%2Eexample%3A69"));

    // A .torrent: its own tracker kept, the added one after it, a repeat not twice, and the
    // info dictionary byte for byte, so it is the same torrent.
    let info = b"d6:lengthi3e4:name1:x12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaae";
    let mut file = b"d8:announce25:http://t.example/announce4:info".to_vec();
    file.extend_from_slice(info);
    file.push(b'e');
    let before = librqbit::torrent_from_bytes(&file).unwrap().info_hash;
    let extra = [
        "udp://u.example:69".to_string(),
        "http://t.example/announce".to_string(),
    ];
    let made = with_trackers(&file, &extra).unwrap();
    let parsed = librqbit::torrent_from_bytes(&made).unwrap();
    assert_eq!(parsed.info_hash, before, "another torrent");
    let trackers: Vec<String> = parsed
        .iter_announce()
        .map(|t| String::from_utf8_lossy(t.as_ref()).into_owned())
        .collect();
    assert_eq!(
        trackers,
        ["http://t.example/announce", "udp://u.example:69"]
    );
    // Nothing new added: the same trackers still.
    let same = with_trackers(&file, &[]).unwrap();
    let again = librqbit::torrent_from_bytes(&same).unwrap();
    assert_eq!(again.iter_announce().count(), 1);
}

#[test]
fn a_source_is_read_in_any_spelling_and_nothing_else_is_taken_for_a_magnet() {
    let hash = "0123456789abcdef0123456789abcdef01234567";
    let link = |from: &str, proxied| Source::magnet(from, &[], proxied).and_then(|s| s.link());
    let plain = format!("magnet:?xt=urn:btih:{hash}");
    assert_eq!(
        link(&format!(" MAGNET:?xt=urn:btih:{hash} "), false),
        Ok(plain.clone())
    );
    assert!(link(&plain, true).is_err(), "no tracker a proxy carries");
    for other in [
        "https://example.com/a.torrent",
        "magnet",
        "",
        "é:magnet:?xt",
    ] {
        assert!(link(other, false).is_err(), "{other}");
    }
}
