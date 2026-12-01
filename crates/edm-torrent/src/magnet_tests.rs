// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

/// A one-file `.torrent` with two trackers, bencoded by hand.
fn torrent(name: &str) -> Vec<u8> {
    let info = format!(
        "d6:lengthi5e4:name{}:{name}12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaae",
        name.len()
    );
    let mut file = b"d8:announce27:http://one.example/announce13:announce-listll27:http://one.example/announceel30:udp://two.example:80/a?b=c&d=eee4:info".to_vec();
    file.extend_from_slice(info.as_bytes());
    file.push(b'e');
    file
}

#[test]
fn a_torrents_magnet_link_names_its_hash_its_name_and_its_trackers() {
    let parsed = metainfo(&torrent("My film.mkv")).unwrap();
    assert_eq!(parsed.name, "My film.mkv");
    assert_eq!(parsed.info_hash.len(), 40);
    assert!(parsed
        .info_hash
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
    assert_eq!(
        parsed.magnet(),
        format!(
            "magnet:?xt=urn:btih:{}&dn=My%20film.mkv&tr=http%3A%2F%2Fone.example%2Fannounce&tr=udp%3A%2F%2Ftwo.example%3A80%2Fa%3Fb%3Dc%26d%3De",
            parsed.info_hash
        )
    );
    // The same info dictionary is the same torrent: the hash is the SHA-1 of its bytes alone.
    assert_eq!(
        metainfo(&torrent("My film.mkv")).unwrap().info_hash,
        parsed.info_hash
    );
    assert_ne!(
        metainfo(&torrent("Other.mkv")).unwrap().info_hash,
        parsed.info_hash
    );
}
