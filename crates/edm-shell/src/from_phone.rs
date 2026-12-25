// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Links from the person's own phone, over the home network: off unless turned on
//! (Options › Browser).
//!
//! The computer shows a random key once, typed on the phone. For each connection the computer
//! sends 16 random bytes, the phone answers with links sealed with the key and bound to those
//! bytes, so a message heard on the network and sent again opens nothing. The computer answers
//! how many it took, sealed too. Whatever is wrong closes the connection without a word. The only
//! thing a message can say is "add these links".

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305, NONCE_LEN};
use ring::rand::{SecureRandom, SystemRandom};

/// The port the computer listens on; Click'n'Load has the one before it.
pub const PORT: u16 = 9667;

/// The most bytes of one sealed message.
const MOST_MESSAGE: usize = 64 * 1024;

/// How long a whole exchange may take, however slowly its bytes come.
const WITHIN: Duration = Duration::from_secs(5);

/// How long a listener whose port gives an error waits before it asks again.
const AFTER_ERROR: Duration = Duration::from_millis(200);

/// The letters a key is shown in: Crockford's, without I, L, O and U.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Letters in a key of 128 bits, five bits in each.
const KEY_LETTERS: usize = 26;

/// What a sealed message is: a phone's to the computer, or the computer's answer.
const LINKS: &[u8] = b"edm-phone-1 link";
const TAKEN: &[u8] = b"edm-phone-1 said";

type Challenge = [u8; 16];

/// The one thing a phone can say.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Add {
    add: Vec<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Taken {
    taken: usize,
}

fn random<const N: usize>() -> Option<[u8; N]> {
    let mut bytes = [0; N];
    SystemRandom::new().fill(&mut bytes).ok()?;
    Some(bytes)
}

/// A new key, as it is shown: 128 random bits in letters, four at a time. Empty where the
/// system gives no random bytes.
pub fn new_key() -> String {
    let Some(bytes) = random::<16>() else {
        return String::new();
    };
    let bits = u128::from_be_bytes(bytes);
    let mut shown = String::new();
    for at in 0..KEY_LETTERS {
        if at > 0 && at % 4 == 0 {
            shown.push('-');
        }
        let five = (bits >> (5 * (KEY_LETTERS - 1 - at))) & 31;
        shown.push(char::from(LETTERS[five as usize]));
    }
    shown
}

/// The key that seals, from one as shown or typed: small letters, spaces and dashes do not
/// matter, nor an O typed for 0 or an I or L for 1. `None` where it is not a whole key.
fn sealing_key(typed: &str) -> Option<LessSafeKey> {
    let mut bits = 0u128;
    let mut letters = 0;
    for c in typed.chars().filter(|c| !c.is_whitespace() && *c != '-') {
        let c = match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        let five = LETTERS.iter().position(|l| char::from(*l) == c)?;
        // The first letter holds the three bits left over, so nothing is ever pushed out.
        if letters == 0 && five > 7 {
            return None;
        }
        letters += 1;
        if letters > KEY_LETTERS {
            return None;
        }
        bits = (bits << 5) | five as u128;
    }
    if letters != KEY_LETTERS {
        return None;
    }
    let mut from = b"edm phone link 1".to_vec();
    from.extend(bits.to_be_bytes());
    let sealing = ring::digest::digest(&ring::digest::SHA256, &from);
    Some(LessSafeKey::new(
        UnboundKey::new(&CHACHA20_POLY1305, sealing.as_ref()).ok()?,
    ))
}

/// Whether `typed` is a whole key.
pub fn is_key(typed: &str) -> bool {
    sealing_key(typed).is_some()
}

fn bound_to(kind: &[u8], challenge: &Challenge) -> Aad<Vec<u8>> {
    Aad::from([kind, challenge].concat())
}

fn seal(key: &LessSafeKey, kind: &[u8], to: &Challenge, plain: Vec<u8>) -> Option<Vec<u8>> {
    let nonce = random::<NONCE_LEN>()?;
    let mut sealed = plain;
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        bound_to(kind, to),
        &mut sealed,
    )
    .ok()?;
    Some([nonce.as_slice(), &sealed].concat())
}

fn open(key: &LessSafeKey, kind: &[u8], to: &Challenge, message: &[u8]) -> Option<Vec<u8>> {
    let (nonce, sealed) = message.split_at_checked(NONCE_LEN)?;
    let mut sealed = sealed.to_vec();
    let nonce = Nonce::try_assume_unique_for_key(nonce).ok()?;
    let plain = key.open_in_place(nonce, bound_to(kind, to), &mut sealed);
    Some(plain.ok()?.to_vec())
}

/// Fills `into` from `stream`, all of it before `until`.
fn read_all(stream: &mut TcpStream, mut into: &mut [u8], until: Instant) -> Option<()> {
    while !into.is_empty() {
        let left = until.checked_duration_since(Instant::now())?;
        stream
            .set_read_timeout(Some(left.max(Duration::from_millis(1))))
            .ok()?;
        match stream.read(into).ok()? {
            0 => return None,
            n => into = &mut into[n..],
        }
    }
    Some(())
}

fn read_message(stream: &mut TcpStream, until: Instant) -> Option<Vec<u8>> {
    let mut length = [0; 4];
    read_all(stream, &mut length, until)?;
    let length = usize::try_from(u32::from_be_bytes(length)).ok()?;
    if length > MOST_MESSAGE {
        return None;
    }
    let mut message = vec![0; length];
    read_all(stream, &mut message, until)?;
    Some(message)
}

fn write_message(stream: &mut TcpStream, message: &[u8]) -> Option<()> {
    let length = u32::try_from(message.len()).ok()?;
    stream
        .write_all(&[&length.to_be_bytes(), message].concat())
        .ok()
}

/// The links in what a phone sent: web and FTP addresses, and magnet links. Nothing that could
/// be read as a file of this computer's or as an order.
fn links_of(sent: &[String]) -> Vec<String> {
    let mut links = Vec::new();
    for word in sent {
        let word = word.trim();
        if word.starts_with("magnet:?") && !word.contains(char::is_control) {
            links.push(word.to_string());
        } else {
            links.extend(edm_core::clicknload::links_in(word));
        }
    }
    links
}

/// One connection's exchange. `None` where anything was wrong with it.
fn exchange(
    stream: &mut TcpStream,
    key: &LessSafeKey,
    give: &(dyn Fn(Vec<String>) -> usize + Send + Sync),
) -> Option<()> {
    let until = Instant::now() + WITHIN;
    stream.set_write_timeout(Some(WITHIN)).ok()?;
    let challenge = random::<16>()?;
    stream.write_all(&challenge).ok()?;
    let message = read_message(stream, until)?;
    let said: Add = serde_json::from_slice(&open(key, LINKS, &challenge, &message)?).ok()?;
    let links = links_of(&said.add);
    let taken = if links.is_empty() { 0 } else { give(links) };
    let answer = serde_json::to_vec(&Taken { taken }).ok()?;
    write_message(stream, &seal(key, TAKEN, &challenge, answer)?)
}

/// Whether `peer` is on this computer's own network, not the internet.
fn is_near(peer: IpAddr) -> bool {
    match peer {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        IpAddr::V6(_) => false,
    }
}

/// A running listener. It sleeps until a phone connects, so ending it connects once.
struct Listener {
    port: u16,
    off: Arc<AtomicBool>,
    thread: std::thread::JoinHandle<()>,
}

impl Listener {
    /// Ends it and waits until its port is free, at most as long as one exchange.
    fn end(self) {
        self.off.store(true, Ordering::Release);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        let _ = self.thread.join();
    }
}

/// Listens on `at`, giving each good message's links to `give`, which says how many it took.
// shortcut: one connection at a time, so a device on the home network that holds connections
// open can keep the phone waiting; a thread for each, with a limit, if that is ever seen.
fn listen(
    at: SocketAddr,
    key: LessSafeKey,
    give: impl Fn(Vec<String>) -> usize + Send + Sync + 'static,
) -> std::io::Result<Listener> {
    let listener = TcpListener::bind(at)?;
    let port = listener.local_addr()?.port();
    let off = Arc::new(AtomicBool::new(false));
    let ended = Arc::clone(&off);
    let thread = std::thread::spawn(move || loop {
        let accepted = listener.accept();
        if ended.load(Ordering::Acquire) {
            return;
        }
        match accepted {
            Ok((mut stream, peer)) if is_near(peer.ip()) => {
                exchange(&mut stream, &key, &give);
            }
            Ok(_) => {}
            Err(_) => std::thread::sleep(AFTER_ERROR),
        }
    });
    Ok(Listener { port, off, thread })
}

/// The listener now running and the key it was started with.
static RUNNING: Mutex<Option<(String, Listener)>> = Mutex::new(None);

/// Puts links from the phone in force: listening on [`PORT`] with `key` where there is one,
/// handing links to the running EDM (the inbox under `home`); not listening without. Why not,
/// in words.
pub fn apply(key: Option<&str>, home: PathBuf) -> Result<(), String> {
    let mut running = edm_core::lock(&RUNNING);
    if running.as_ref().map(|(k, _)| k.as_str()) == key {
        return Ok(());
    }
    if let Some((_, listener)) = running.take() {
        listener.end();
    }
    let Some(key) = key else {
        return Ok(());
    };
    let sealing = sealing_key(key).ok_or(
        "links from your phone: the key is missing; turn it off and on again in Options › Browser",
    )?;
    let listener = listen(([0, 0, 0, 0], PORT).into(), sealing, move |links| {
        crate::shell::opened_by_system(&home, &links)
    })
    .map_err(|e| format!("links from your phone could not listen on port {PORT}: {e}"))?;
    *running = Some((key.to_string(), listener));
    Ok(())
}

/// The computer a phone's links go to, from its settings: `None` until both its address and a
/// whole key are typed.
pub fn paired(browser: &crate::settings::BrowserSettings) -> Option<(SocketAddr, String)> {
    let at: IpAddr = browser.computer.trim().parse().ok()?;
    is_key(&browser.phone_key).then(|| ((at, PORT).into(), browser.phone_key.clone()))
}

/// Sends `links` to the computer at `to` with its `key`, as the phone does: how many it took.
/// `None` where it did not answer, or not with this key.
pub fn send(to: SocketAddr, key: &str, links: &[String]) -> Option<usize> {
    let key = sealing_key(key)?;
    let until = Instant::now() + WITHIN;
    let mut stream = TcpStream::connect_timeout(&to, WITHIN).ok()?;
    stream.set_write_timeout(Some(WITHIN)).ok()?;
    let mut challenge = [0; 16];
    read_all(&mut stream, &mut challenge, until)?;
    let said = serde_json::to_vec(&Add { add: links.into() }).ok()?;
    write_message(&mut stream, &seal(&key, LINKS, &challenge, said)?)?;
    let answer = read_message(&mut stream, until)?;
    let taken: Taken = serde_json::from_slice(&open(&key, TAKEN, &challenge, &answer)?).ok()?;
    Some(taken.taken)
}

#[cfg(test)]
mod tests {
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
}
