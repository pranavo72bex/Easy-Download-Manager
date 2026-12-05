// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use tokio::io::{duplex, DuplexStream};

/// A proxy that reads exactly `expect.len()` bytes, keeps them, then writes
/// `answer`: one step of a handshake. Steps run in order.
async fn proxy(mut socket: DuplexStream, steps: Vec<(usize, Vec<u8>)>) -> Vec<Vec<u8>> {
    let mut seen = Vec::new();
    for (len, answer) in steps {
        let mut got = vec![0u8; len];
        socket.read_exact(&mut got).await.unwrap();
        seen.push(got);
        socket.write_all(&answer).await.unwrap();
    }
    seen
}

#[tokio::test]
async fn socks5_asks_for_a_name_the_proxy_looks_up_and_reads_the_whole_answer() {
    let (mut mine, theirs) = duplex(1024);
    let served = tokio::spawn(proxy(
        theirs,
        vec![
            (3, vec![5, 0]),
            // A reply naming a domain as the bound address: all of it read.
            (
                4 + 1 + 11 + 2,
                [&[5, 0, 0, 3, 4][..], b"abcd", &[0, 80], b"Z"].concat(),
            ),
        ],
    ));
    socks5(&mut mine, "ftp.example", 2121, None).await.unwrap();
    let seen = served.await.unwrap();
    assert_eq!(seen[0], [5, 1, 0]);
    assert_eq!(&seen[1][..5], [5, 1, 0, 3, 11]);
    assert_eq!(&seen[1][5..16], b"ftp.example");
    assert_eq!(&seen[1][16..], 2121u16.to_be_bytes());
    // Nothing of the proxy's answer is left in front of the server's bytes.
    assert_eq!(mine.read_u8().await.unwrap(), b'Z');
}

#[tokio::test]
async fn socks5_names_an_address_by_its_kind_and_signs_in_when_asked() {
    for (host, kind, bytes) in [
        ("10.1.2.3", 1u8, vec![10, 1, 2, 3]),
        ("::1", 4, std::net::Ipv6Addr::LOCALHOST.octets().to_vec()),
    ] {
        let (mut mine, theirs) = duplex(1024);
        let request_len = 4 + bytes.len() + 2;
        let served = tokio::spawn(proxy(
            theirs,
            vec![
                (4, vec![5, 2]),
                (1 + 1 + 2 + 1 + 2, vec![1, 0]),
                (request_len, vec![5, 0, 0, 1, 0, 0, 0, 0, 0, 0]),
            ],
        ));
        socks5(&mut mine, host, 21, Some(("me", "pw")))
            .await
            .unwrap();
        let seen = served.await.unwrap();
        assert_eq!(seen[0], [5, 2, 0, 2]);
        assert_eq!(seen[1], [1, 2, b'm', b'e', 2, b'p', b'w']);
        assert_eq!(seen[2][3], kind);
        assert_eq!(&seen[2][4..4 + bytes.len()], &bytes[..]);
    }
}

#[tokio::test]
async fn socks5_says_what_the_proxy_refused() {
    let wrong_password = (
        vec![(3, vec![5, 2])],
        Some(("me", "pw")),
        "Authorization required",
    );
    // A proxy that picks password sign-in when none was offered.
    let (mut mine, theirs) = duplex(64);
    tokio::spawn(proxy(theirs, wrong_password.0));
    let why = socks5(&mut mine, "h", 1, None).await.unwrap_err();
    assert_eq!(why, wrong_password.2);

    for (answers, login, said) in [
        (
            vec![(3usize, vec![5u8, 0xff])],
            None,
            "No acceptable auth methods",
        ),
        (vec![(3, vec![4, 0])], None, "Invalid response version"),
        (vec![(3, vec![5, 9])], None, "Unknown auth method"),
        (
            vec![(4, vec![5, 2]), (7, vec![1, 1])],
            Some(("me", "pw")),
            "Password auth failure, code: 1",
        ),
        (
            vec![(3, vec![5, 0]), (7 + 4, vec![5, 5, 0, 1, 0, 0, 0, 0, 0, 0])],
            None,
            "Connection refused",
        ),
        (
            vec![(3, vec![5, 0]), (7 + 4, vec![5, 4, 0, 1, 0, 0, 0, 0, 0, 0])],
            None,
            "Host unreachable",
        ),
        (
            vec![(3, vec![5, 0]), (7 + 4, vec![5, 0, 1, 1, 0, 0, 0, 0, 0, 0])],
            None,
            "Invalid reserved byte",
        ),
    ] {
        let (mut mine, theirs) = duplex(256);
        tokio::spawn(proxy(theirs, answers));
        let why = socks5(&mut mine, "h.io", 1, login).await.unwrap_err();
        assert_eq!(why, said);
    }
}

#[tokio::test]
async fn socks5_refuses_what_it_cannot_say_before_asking() {
    let (mut mine, theirs) = duplex(64);
    tokio::spawn(proxy(theirs, vec![(4, vec![5, 2])]));
    let long = "u".repeat(256);
    let why = socks5(&mut mine, "h", 1, Some((long.as_str(), "")))
        .await
        .unwrap_err();
    assert!(why.starts_with("Invalid auth values"), "{why}");
    let (mut mine, theirs) = duplex(512);
    tokio::spawn(proxy(theirs, vec![(3, vec![5, 0])]));
    let name = "a".repeat(256);
    let why = socks5(&mut mine, &name, 1, None).await.unwrap_err();
    assert!(why.starts_with("Target address is invalid"), "{why}");
    // A proxy that hangs up mid-answer is an input/output error, not a hang.
    let (mut mine, theirs) = duplex(64);
    drop(theirs);
    assert!(socks5(&mut mine, "h", 1, None).await.is_err());
}

#[tokio::test]
async fn socks4_sends_an_address_or_asks_for_a_name_the_4a_way() {
    for (host, user, wire) in [
        (
            "10.1.2.3",
            "me",
            [&[4, 1, 0, 21, 10, 1, 2, 3][..], b"me", &[0]].concat(),
        ),
        (
            "ftp.example",
            "",
            [&[4, 1, 0, 21, 0, 0, 0, 1, 0][..], b"ftp.example", &[0]].concat(),
        ),
    ] {
        let (mut mine, theirs) = duplex(256);
        let len = wire.len();
        let served = tokio::spawn(proxy(theirs, vec![(len, vec![0, 0x5A, 0, 0, 0, 0, 0, 0])]));
        socks4(&mut mine, host, 21, user).await.unwrap();
        assert_eq!(served.await.unwrap()[0], wire);
    }
}

#[tokio::test]
async fn socks4_says_what_the_proxy_refused_and_has_no_way_to_name_a_v6_address() {
    for (code, said) in [
        (0x5B, "General SOCKS server failure"),
        (
            0x5C,
            "Request rejected because SOCKS server cannot connect to identd on the client",
        ),
        (
            0x5D,
            "Request rejected because the client program and identd report different user-ids",
        ),
        (0x01, "Unknown error"),
    ] {
        let (mut mine, theirs) = duplex(256);
        tokio::spawn(proxy(
            theirs,
            vec![(8 + 1, vec![0, code, 0, 0, 0, 0, 0, 0])],
        ));
        assert_eq!(
            socks4(&mut mine, "10.0.0.1", 1, "").await.unwrap_err(),
            said
        );
    }
    let (mut mine, theirs) = duplex(256);
    tokio::spawn(proxy(theirs, vec![(9, vec![3, 0x5A, 0, 0, 0, 0, 0, 0])]));
    assert_eq!(
        socks4(&mut mine, "10.0.0.1", 1, "").await.unwrap_err(),
        "Invalid response version"
    );
    let (mut mine, _theirs) = duplex(16);
    assert_eq!(
        socks4(&mut mine, "::1", 1, "").await.unwrap_err(),
        "Address type not supported"
    );
}
