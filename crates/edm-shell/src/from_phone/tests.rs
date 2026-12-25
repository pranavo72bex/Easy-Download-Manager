// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.
//! Tests of links taken from a phone.

use super::*;

fn sent(to: SocketAddr, key: &str, kind: &[u8], plain: &[u8]) -> Vec<u8> {
    let mut stream = TcpStream::connect(to).unwrap();
    let mut challenge = [0; 16];
    stream.read_exact(&mut challenge).unwrap();
    let key = sealing_key(key).unwrap();
    let sealed = seal(&key, kind, &challenge, plain.to_vec()).unwrap();
    write_message(&mut stream, &sealed).unwrap();
    // Closed without a word, or an answer: nothing may be given after this returns.
    let _ = stream.read(&mut [0; 1]);
    sealed
}

#[test]
fn only_a_paired_phone_adds_a_link() {
    let (key, other) = (new_key(), new_key());
    let given = Arc::new(Mutex::new(Vec::new()));
    let took = Arc::clone(&given);
    let listener = listen(
        ([127, 0, 0, 1], 0).into(),
        sealing_key(&key).unwrap(),
        move |links| {
            let n = links.len();
            edm_core::lock(&took).extend(links);
            n
        },
    )
    .unwrap();
    let to: SocketAddr = ([127, 0, 0, 1], listener.port).into();
    let link = "https://a.example/one".to_string();

    // Typed in small letters and without its dashes, it is the same key.
    let typed = key.to_lowercase().replace('-', " ");
    assert_eq!(send(to, &typed, std::slice::from_ref(&link)), Some(1));
    assert_eq!(*edm_core::lock(&given), std::slice::from_ref(&link));

    let nothing_more = |why: &str| assert_eq!(edm_core::lock(&given).len(), 1, "{why}");
    assert_eq!(send(to, &other, std::slice::from_ref(&link)), None);
    nothing_more("another key");

    let good = br#"{"add":["https://a.example/two"]}"#;
    sent(to, &key, TAKEN, good);
    nothing_more("the computer's own kind of message");
    for other_kind in [
        r#"{"list":true}"#,
        r#"{"add":["https://a.example/two"],"folder":"/"}"#,
        r#"{"add":["/etc/passwd","file:///etc/passwd","--start-queue"]}"#,
        "not JSON",
    ] {
        sent(to, &key, LINKS, other_kind.as_bytes());
        nothing_more(other_kind);
    }

    let mut stream = TcpStream::connect(to).unwrap();
    let _ = stream.write_all(&(MOST_MESSAGE as u32 + 1).to_be_bytes());
    let _ = stream.read_to_end(&mut Vec::new());
    nothing_more("too large");

    // A good message heard on the network and sent again.
    let heard = sent(to, &key, LINKS, good);
    assert_eq!(edm_core::lock(&given).len(), 2);
    let mut stream = TcpStream::connect(to).unwrap();
    stream.read_exact(&mut [0; 16]).unwrap();
    write_message(&mut stream, &heard).unwrap();
    assert_eq!(stream.read(&mut [0; 1]).unwrap_or(0), 0);
    assert_eq!(edm_core::lock(&given).len(), 2, "repeated");

    listener.end();
    assert_eq!(send(to, &key, &[link]), None, "off");
}

#[test]
fn a_key_is_128_bits_and_only_a_whole_one_is_taken() {
    let key = new_key();
    assert_eq!(key.replace('-', "").len(), KEY_LETTERS);
    assert!(is_key(&key) && key != new_key());
    assert!(!is_key("") && !is_key(&key[1..]) && !is_key(&format!("{key}0")));
    assert!(!is_key(&"Z".repeat(KEY_LETTERS)));
    assert!(is_key(&"o".repeat(KEY_LETTERS)));
}

#[test]
fn a_phone_is_paired_once_it_has_an_address_and_a_whole_key() {
    let mut browser = crate::settings::BrowserSettings::default();
    assert!(paired(&browser).is_none());
    browser.computer = " 192.168.1.7 ".into();
    assert!(paired(&browser).is_none(), "no key");
    browser.phone_key = new_key();
    let (to, _) = paired(&browser).unwrap();
    assert_eq!(to, ([192, 168, 1, 7], PORT).into());
    browser.computer = "my computer".into();
    assert!(paired(&browser).is_none(), "no address");
}

#[test]
fn only_the_home_network_is_answered() {
    for near in ["192.168.1.7", "10.0.0.2", "172.16.0.9", "127.0.0.1"] {
        assert!(is_near(near.parse().unwrap()), "{near}");
    }
    for far in ["8.8.8.8", "172.32.0.1", "2001:db8::1"] {
        assert!(!is_near(far.parse().unwrap()), "{far}");
    }
}
