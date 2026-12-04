// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Click'n'Load's listener (gaps row C14): where a web page hands EDM a list of links, on
//! `127.0.0.1:9666`. Off unless the person turns it on (Options › Browser): it opens a port any
//! page the person visits can send to, so it listens on loopback alone, answers only a request
//! whose `Host` is loopback's own (a name that points there is refused, as DNS rebinding's),
//! reads no more than a request's cap and hands the links to the running EDM as a command-line
//! link is handed (its inbox).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The port Click'n'Load pages send to.
pub const PORT: u16 = 9666;

/// The most bytes of one request read, its head and its form together.
const MOST_REQUEST: usize = 1024 * 1024;

/// How long a connection may take to send its request.
const READ_WITHIN: Duration = Duration::from_secs(5);

/// How often a listener whose switch was turned off looks for it.
const LOOK: Duration = Duration::from_millis(200);

/// What EDM answers a request, and the links it took from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The HTTP status.
    pub status: u16,
    /// The body.
    pub body: String,
    /// The links to hand to EDM; empty where none were sent.
    pub links: Vec<String>,
}

fn reply(status: u16, body: &str) -> Reply {
    Reply {
        status,
        body: body.to_string(),
        links: Vec::new(),
    }
}

/// The answer to one request, `head` its request line and headers, `body` its form: what its
/// path asks, refused where its `Host` is not loopback's.
pub fn answer(head: &str, body: &str) -> Reply {
    let mut lines = head.lines();
    let mut start = lines.next().unwrap_or_default().split_whitespace();
    let (method, target) = (
        start.next().unwrap_or_default(),
        start.next().unwrap_or_default(),
    );
    let host = lines
        .filter_map(|l| l.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("host"))
        .map(|(_, value)| value.trim().to_ascii_lowercase());
    // A name that points at loopback is the page of another site, not a download manager's own.
    let local = host.as_deref().is_some_and(|h| {
        let name = h.rsplit_once(':').map_or(h, |(name, _)| name);
        name == "127.0.0.1" || name == "localhost"
    });
    if !local {
        return reply(403, "not for this address");
    }
    let path = target.split(['?', '#']).next().unwrap_or_default();
    match (method, path.trim_end_matches('/')) {
        // A page asks whether a download manager listens.
        ("GET", "/flash") => reply(200, "EDM"),
        // A browser's check before it sends a form from a page of another site.
        ("OPTIONS", _) => reply(200, ""),
        ("POST", "/flash/add" | "/flash/addcrypted2") => {
            match edm_core::clicknload::offer(path, &edm_core::clicknload::form_fields(body)) {
                Ok(offer) => Reply {
                    status: 200,
                    body: "success".into(),
                    links: offer.links,
                },
                Err(why) => reply(400, &format!("failed: {why}")),
            }
        }
        (_, "/flash/addcrypted") => reply(501, "failed: encrypted container files are not read"),
        _ => reply(404, "not found"),
    }
}

/// The reply as an HTTP response, with the headers a page of another site needs to read it.
fn response(reply: &Reply) -> Vec<u8> {
    let reason = match reply.status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Not Implemented",
    };
    format!(
        "HTTP/1.1 {} {reason}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: *\r\nConnection: close\r\n\r\n{}",
        reply.status,
        reply.body.len(),
        reply.body
    )
    .into_bytes()
}

/// One request read from `stream`: its head and its body, within the cap and the time.
fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    stream.set_read_timeout(Some(READ_WITHIN)).ok()?;
    let mut data = Vec::new();
    let mut chunk = [0u8; 8192];
    let split = loop {
        if let Some(at) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        if data.len() > MOST_REQUEST {
            return None;
        }
        let n = stream.read(&mut chunk).ok().filter(|n| *n > 0)?;
        data.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&data[..split]).into_owned();
    let length: usize = head
        .lines()
        .filter_map(|l| l.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0);
    if length > MOST_REQUEST {
        return None;
    }
    let from = split + 4;
    while data.len() < from + length {
        let n = stream.read(&mut chunk).ok().filter(|n| *n > 0)?;
        data.extend_from_slice(&chunk[..n]);
    }
    let body = String::from_utf8_lossy(&data[from..from + length]).into_owned();
    Some((head, body))
}

/// Answers the connections on `listener` until `off` is set, giving each request's links to
/// `give`. One connection at a time: a page sends one request and goes.
fn serve(listener: TcpListener, off: &AtomicBool, give: &(dyn Fn(Vec<String>) + Send + Sync)) {
    while !off.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let Some((head, body)) = read_request(&mut stream) else {
                    continue;
                };
                let said = answer(&head, &body);
                let _ = stream.write_all(&response(&said));
                let _ = stream.flush();
                if !said.links.is_empty() {
                    give(said.links);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(LOOK),
            Err(_) => std::thread::sleep(LOOK),
        }
    }
}

/// Starts listening on loopback's `port` (0 for any), handing each request's links to `give`;
/// the port it listens on, and the switch that ends it.
pub fn listen(
    port: u16,
    give: impl Fn(Vec<String>) + Send + Sync + 'static,
) -> std::io::Result<(u16, Arc<AtomicBool>)> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let off = Arc::new(AtomicBool::new(false));
    let ended = Arc::clone(&off);
    std::thread::spawn(move || serve(listener, &ended, &give));
    Ok((port, off))
}

/// The listener now running, if one is.
static RUNNING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

/// Puts Click'n'Load in force: listening on [`PORT`] where `on` and it is not already, handing
/// links to the running EDM (the inbox under `home`); not listening where not `on`. Why not, in
/// words (the port is taken).
pub fn apply(on: bool, home: PathBuf) -> Result<(), String> {
    let mut running = edm_core::lock(&RUNNING);
    match (on, running.is_some()) {
        (true, false) => {
            let (_, off) = listen(PORT, move |links| {
                crate::shell::opened_by_system(&home, &links);
            })
            .map_err(|e| format!("Click’n’Load could not listen on port {PORT}: {e}"))?;
            *running = Some(off);
        }
        (false, true) => {
            if let Some(off) = running.take() {
                off.store(true, Ordering::Relaxed);
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    const HOST: &str = "Host: 127.0.0.1:9666";

    fn post(path: &str, body: &str) -> Reply {
        answer(&format!("POST {path} HTTP/1.1\r\n{HOST}"), body)
    }

    #[test]
    fn a_page_asking_whether_edm_listens_is_answered() {
        let said = answer(&format!("GET /flash HTTP/1.1\r\n{HOST}"), "");
        assert_eq!((said.status, said.body.as_str()), (200, "EDM"));
        assert_eq!(
            answer("OPTIONS /flash/add HTTP/1.1\r\nHost: localhost:9666", "").status,
            200
        );
    }

    #[test]
    fn links_sent_are_taken_and_others_refused_with_why() {
        let said = post("/flash/add", "urls=http%3A%2F%2Fa.example%2Fx&package=P");
        assert_eq!(said.status, 200);
        assert_eq!(said.links, ["http://a.example/x"]);
        let none = post("/flash/add", "urls=nothing");
        assert_eq!(none.status, 400);
        assert!(none.body.starts_with("failed:") && none.links.is_empty());
        assert_eq!(post("/flash/addcrypted", "crypted=x").status, 501);
        assert_eq!(post("/elsewhere", "").status, 404);
    }

    /// A name that points at this computer is another site's page, not a download manager's:
    /// DNS rebinding is refused, whatever it posts.
    #[test]
    fn a_request_whose_host_is_not_loopbacks_own_is_refused() {
        for host in [
            "Host: evil.example",
            "Host: 127.0.0.1.evil.example:9666",
            "",
        ] {
            let said = answer(
                &format!("POST /flash/add HTTP/1.1\r\n{host}"),
                "urls=http%3A%2F%2Fa.example%2Fx",
            );
            assert_eq!(said.status, 403, "{host}");
            assert!(said.links.is_empty());
        }
    }

    #[test]
    fn a_listener_hands_over_links_over_a_real_connection_and_stops_when_turned_off() {
        let (links, got) = mpsc::channel();
        let links = Mutex::new(links);
        let (port, off) = listen(0, move |l| {
            let _ = links.lock().map(|s| s.send(l));
        })
        .unwrap();
        let body = "urls=http%3A%2F%2Fa.example%2Fone%0Aftp%3A%2F%2Fb.example%2Ftwo";
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            stream,
            "POST /flash/add HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut said = String::new();
        stream.read_to_string(&mut said).unwrap();
        assert!(said.starts_with("HTTP/1.1 200"), "{said}");
        assert!(said.contains("Access-Control-Allow-Origin: *"), "{said}");
        let handed = got.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(handed, ["http://a.example/one", "ftp://b.example/two"]);
        // Turned off, the port is let go.
        off.store(true, Ordering::Relaxed);
        let mut freed = false;
        for _ in 0..50 {
            std::thread::sleep(LOOK);
            if TcpStream::connect(("127.0.0.1", port)).is_err() {
                freed = true;
                break;
            }
        }
        assert!(freed, "the port was still open after it was turned off");
    }

    #[test]
    fn a_request_over_the_cap_or_that_never_ends_is_dropped() {
        let (port, off) = listen(0, |_| panic!("nothing was sent")).unwrap();
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            stream,
            "POST /flash/add HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 99999999\r\n\r\n"
        )
        .unwrap();
        let mut said = Vec::new();
        let _ = stream.read_to_end(&mut said);
        assert!(said.is_empty(), "an oversized request got an answer");
        off.store(true, Ordering::Relaxed);
    }
}
