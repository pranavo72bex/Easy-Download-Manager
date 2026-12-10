// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A way for a test or an agent to drive the running window.
//!
//! JSON lines over TCP on 127.0.0.1, off unless EDM is started with
//! `--control <port>` (0 picks one; the port is written to
//! `<EDM home>/control.port`). The first line on a connection must be
//! `{"method":"auth","params":{"token":…}}` with the 64-hex-digit token from
//! `<EDM home>/control.token`, created on first use and readable only by its
//! owner. Then each line is `{"id":…,"method":…,"params":{…}}` and each
//! reply `{"id":…,"ok":true,"result":…}` or `{"id":…,"ok":false,"error":…}`.
//!
//! Methods: `auth`, `batch`; `commands.list`, `command.run {id}`;
//! `queue.list`, `downloads.add`, `downloads.pause`, `downloads.resume`,
//! `downloads.cancel`, `downloads.speed_limit`; and the window's own `ui.*`:
//! `ui.inspect`, `ui.select {ids}`, `ui.place {place}`, `ui.texts`,
//! `ui.click`, `ui.type`, `ui.key`, `ui.scroll`, `ui.windows`, `ui.window`,
//! `ui.move_window`, `ui.accessibility` and `ui.screenshot {name}` (a PNG
//! under `<EDM home>/screenshots`).
//!
//! The token is a bearer credential with no per-method authority: keep the
//! file private and the protocol on loopback.

// Reads outside input: an index out of range here is a crash a server or
// a file could cause, so every access is checked.
#![cfg_attr(not(test), deny(clippy::indexing_slicing))]
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

/// What a window answers on the connection's own thread rather than its
/// own (`listen_reading`): given the method, its parameters and whether the
/// client is an AI assistant (`edm-desktop mcp`), the answer, or `None` to
/// hand the request to the window as any other. For what only reads: a
/// script asking ten times a second for the list woke the window and drew
/// it each time, and waited behind whatever the window was drawing.
pub type Reads = Arc<dyn Fn(&str, &Value, bool) -> Option<Result<Value, String>> + Send + Sync>;

/// One request, handed to the window to answer on its own thread.
pub struct Request {
    /// Sent by `edm-desktop mcp` (it says so when it authenticates), so the
    /// window can refuse it while Options says AI assistants are off.
    pub via_mcp: bool,
    /// The command's name, as the control port received it.
    pub method: String,
    /// The command's arguments.
    pub params: Value,
    /// Where the answer, or the reason the command failed, is sent back.
    pub reply: mpsc::Sender<Result<Value, String>>,
}

const MAX_LINE: u64 = 1024 * 1024;
/// The first line, before the token: an `auth` request is a few dozen bytes.
const MAX_AUTH_LINE: u64 = 4096;
/// Authenticated connections at once.
const MAX_CONNECTIONS: usize = 16;
/// Connections not yet authenticated at once: past this, the oldest is
/// closed to make room, so a newcomer — the owner, with the token — is
/// never the one turned away.
const MAX_WAITING: usize = 16;
/// How long a connection has to present the token.
const AUTH_WITHIN: Duration = Duration::from_secs(5);

/// How long the closing thread sleeps while no connection waits: it is woken
/// as one comes, so this only bounds how long it outlives the port.
const IDLE_LOOK: Duration = Duration::from_secs(60);
const ANSWER_WITHIN: Duration = Duration::from_secs(60);

/// How long an authenticated connection may send nothing before it is cut.
const IDLE_WITHIN: Duration = Duration::from_secs(300);

/// How often a wait for the window's answer looks at whether EDM is closing.
const ANSWER_LOOK: Duration = Duration::from_millis(100);

/// Set as EDM quits: a request still waiting is told so, not left to time
/// out with "the window did not answer in time".
static CLOSING: AtomicBool = AtomicBool::new(false);

/// Says EDM is quitting, to every connection.
pub fn closing() {
    CLOSING.store(true, Ordering::SeqCst);
}

/// A new token, written over the old one: made at every start of EDM's own
/// control port, so a token a stale `control.port` once let a stranger read
/// opens nothing at the next start.
pub fn fresh_token(home: &Path) -> std::io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
    let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::create_dir_all(home)?;
    // A port file a crash left names a port anyone on this computer may now hold: gone before
    // the new token is written, so a client never reads the new token beside the old port and
    // hands it to whoever holds it (security audit). The port is written again once
    // it is bound (`write_port`); a client reads the token first (`mcp::finder`). This EDM is the
    // only one (`edm_shell::instance`), so the file is no other's.
    match std::fs::remove_file(home.join(edm_core::paths::CONTROL_PORT)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    edm_core::write_atomic(&home.join(edm_core::paths::CONTROL_TOKEN), token.as_bytes())?;
    write_derived_tokens(home, &token)?;
    Ok(token)
}

/// The token a client must present, made on first use.
pub fn token(home: &Path) -> std::io::Result<String> {
    let path = home.join(edm_core::paths::CONTROL_TOKEN);
    if let Ok(text) = std::fs::read_to_string(&path) {
        let text = text.trim().to_string();
        if text.len() == 64 && text.chars().all(|c| c.is_ascii_hexdigit()) {
            // One written looser by an older EDM, or by hand, is tightened.
            crate::platform::permissions::owner_only(&path)?;
            return Ok(text);
        }
    }
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
    let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::create_dir_all(home)?;
    // Created readable by this account alone, not made so afterwards: there
    // was a moment when another user could open it.
    edm_core::write_atomic(&path, token.as_bytes())?;
    write_derived_tokens(home, &token)?;
    Ok(token)
}

/// The methods a read-only token may call: they change nothing.
const READ_ONLY: [&str; 4] = [
    "queue.list",
    "control.activity",
    "connections.recent",
    "ui.frames",
];

/// What a token may do (gaps row H27): the full token everything, the add token the reads and
/// adding a download, the read token the reads alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
enum Rights {
    Full,
    Add,
    Read,
}

impl Rights {
    fn allows(self, method: &str) -> bool {
        match self {
            Rights::Full => true,
            Rights::Add => READ_ONLY.contains(&method) || method == "downloads.add",
            Rights::Read => READ_ONLY.contains(&method),
        }
    }

    fn refusal(self) -> &'static str {
        match self {
            Rights::Add => "this token may only read and add downloads",
            _ => "this token may only read",
        }
    }
}

/// A token derived from the full one under a name: a hash of it, so it needs no state of its own
/// and opens nothing the full token does not (gaps row H27).
fn derived_token(token: &str, name: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(name.as_bytes());
    hash.update(b":");
    hash.update(token.as_bytes());
    edm_core::hex::encode(hash.finalize())
}

fn read_token_of(token: &str) -> String {
    derived_token(token, "edm-control-read-only")
}

fn add_token_of(token: &str) -> String {
    derived_token(token, "edm-control-add")
}

/// `control.read.token` (look, touch nothing) and `control.add.token` (look and add downloads),
/// for a script or an assistant that is to have less than all.
fn write_derived_tokens(home: &Path, token: &str) -> std::io::Result<()> {
    edm_core::write_atomic(
        &home.join(edm_core::paths::CONTROL_READ_TOKEN),
        read_token_of(token).as_bytes(),
    )?;
    edm_core::write_atomic(
        &home.join(edm_core::paths::CONTROL_ADD_TOKEN),
        add_token_of(token).as_bytes(),
    )
}

/// One client of the control port: a name, its hashed token, the rights it has,
/// and when it last used the port (gaps row H27).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Client {
    /// A person's name for it, shown in Options beside Revoke.
    name: String,
    /// SHA-256 of the token the client presents; never the token itself.
    token: String,
    /// What it may do.
    rights: Rights,
    /// Unix seconds of its most recent authenticated call, if any.
    last_used: Option<u64>,
}

/// The control port's per-client tokens, kept in `<EDM home>/control.clients`.
/// Loaded once at start, saved whenever a client is added or used.
#[derive(Default)]
struct Clients {
    clients: Vec<Client>,
    path: PathBuf,
}

impl Clients {
    /// Loads the store from `home`, or starts empty where there is no file yet.
    fn load(home: &Path) -> std::io::Result<Self> {
        let path = home.join(edm_core::paths::CONTROL_CLIENTS);
        let clients = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Vec::new(),
        };
        Ok(Self { clients, path })
    }

    /// Saves the store to its file, atomically.
    fn save(&self) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(&self.clients)
            .map_err(|e| std::io::Error::other(format!("clients could not be serialized: {e}")))?;
        edm_core::write_atomic(&self.path, text.as_bytes())
    }

    /// Registers a new client with `name` and `rights`, gives it a fresh token,
    /// and returns that token in plain form once — never again.
    #[allow(dead_code)]
    pub(crate) fn add(&mut self, name: &str, rights: Rights) -> std::io::Result<String> {
        use sha2::{Digest, Sha256};
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
        let plain: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let mut hash = Sha256::new();
        hash.update(plain.as_bytes());
        let token = edm_core::hex::encode(hash.finalize());
        self.clients.push(Client {
            name: name.to_string(),
            token,
            rights,
            last_used: None,
        });
        self.save()?;
        Ok(plain)
    }

    /// Looks up `token` (presented in plain form) among the clients, hashes it
    /// and compares. On a match, updates `last_used` to now and returns the
    /// client's rights. Returns `None` where no client holds that token.
    fn authenticate(&mut self, token: &str) -> Option<Rights> {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        hash.update(token.as_bytes());
        let presented = edm_core::hex::encode(hash.finalize());
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs();
        let index = self.clients.iter().position(|c| c.token == presented)?;
        let client = self.clients.get_mut(index)?;
        let rights = client.rights;
        client.last_used = Some(now);
        let _ = self.save();
        Some(rights)
    }
}

/// Connections that have not presented the token yet, oldest first, each
/// with when it came and a handle to close it by.
///
/// Kept apart from the sixteen slots, so sixteen idle connections from any
/// program on the machine, held for the five-minute read timeout, cannot
/// keep the owner out; before the token, a line that is not JSON is
/// answered once and the connection closed.
#[derive(Default)]
struct Waiting {
    next: u64,
    list: std::collections::VecDeque<(u64, Instant, TcpStream)>,
}

impl Waiting {
    /// Takes in a new connection, closing the oldest waiting one if full.
    fn admit(&mut self, stream: &TcpStream) -> Option<u64> {
        let handle = stream.try_clone().ok()?;
        while self.list.len() >= MAX_WAITING {
            if let Some((_, _, oldest)) = self.list.pop_front() {
                let _ = oldest.shutdown(std::net::Shutdown::Both);
            }
        }
        self.next += 1;
        self.list.push_back((self.next, Instant::now(), handle));
        Some(self.next)
    }

    /// No longer waiting: authenticated, refused or gone.
    fn leave(&mut self, id: u64) {
        self.list.retain(|(each, _, _)| *each != id);
    }

    /// How long until the oldest waiting connection's time is up; none while
    /// none waits.
    fn next_due(&self) -> Option<Duration> {
        self.list
            .front()
            .map(|(_, came, _)| (*came + AUTH_WITHIN).saturating_duration_since(Instant::now()))
    }

    /// Closes every connection that has waited past `AUTH_WITHIN`, however
    /// slowly it is still sending.
    fn expire(&mut self) {
        let now = Instant::now();
        self.list.retain(|(_, came, stream)| {
            let keep = now.duration_since(*came) < AUTH_WITHIN;
            if !keep {
                let _ = stream.shutdown(std::net::Shutdown::Both);
            }
            keep
        });
    }
}

/// Listens on loopback and hands each authenticated request to `to_window`,
/// calling `wake` so a hidden window still answers. Returns the port.
pub fn listen(
    port: u16,
    token: String,
    home: &Path,
    to_window: mpsc::Sender<Request>,
    wake: impl Fn() + Send + Sync + 'static,
) -> std::io::Result<u16> {
    listen_reading(port, token, home, to_window, wake, None)
}

/// As [`listen`], with what `reads` answers answered on the connection's
/// own thread, the window neither woken nor waited for.
pub fn listen_reading(
    port: u16,
    token: String,
    home: &Path,
    to_window: mpsc::Sender<Request>,
    wake: impl Fn() + Send + Sync + 'static,
    reads: Option<Reads>,
) -> std::io::Result<u16> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let port = listener.local_addr()?.port();
    let wake = Arc::new(wake);
    let open = Arc::new(AtomicUsize::new(0));
    let waiting = Arc::new(Mutex::new(Waiting::default()));
    let clients = Arc::new(Mutex::new(Clients::load(home)?));
    // Rung as a connection is taken in: the thread that closes those that
    // wait too long sleeps until the oldest one's time is up, or for good
    // while none waits, rather than looking four times a second for the
    // life of EDM.
    let arrived = Arc::new(std::sync::Condvar::new());
    {
        let waiting = Arc::downgrade(&waiting);
        let arrived = Arc::clone(&arrived);
        std::thread::spawn(move || {
            while let Some(held) = waiting.upgrade() {
                let mut list = edm_core::lock(&held);
                list.expire();
                let due = list.next_due().unwrap_or(IDLE_LOOK);
                let _ = arrived.wait_timeout(list, due);
            }
        });
    }
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let Some(id) = edm_core::lock(&waiting).admit(&stream) else {
                continue;
            };
            arrived.notify_one();
            let (token, to_window, wake, open, waiting, reads, clients) = (
                token.clone(),
                to_window.clone(),
                Arc::clone(&wake),
                Arc::clone(&open),
                Arc::clone(&waiting),
                reads.clone(),
                Arc::clone(&clients),
            );
            std::thread::spawn(move || {
                let mut token = token;
                let connection = Connection {
                    id,
                    open: &open,
                    waiting: &waiting,
                    counted: false,
                };
                let window = Window {
                    to_window: &to_window,
                    wake: &*wake,
                    reads: reads.as_ref(),
                };
                let _ = serve(stream, &token, window, connection, clients);
                // This connection's own copy of the token, written over as it ends (gaps row H15).
                edm_core::wipe::string(&mut token);
            });
        }
    });
    Ok(port)
}

/// Where a connection's requests go: what `reads` answers on the
/// connection's thread, the rest to the window, woken for each.
struct Window<'a> {
    to_window: &'a mpsc::Sender<Request>,
    wake: &'a (dyn Fn() + Send + Sync),
    reads: Option<&'a Reads>,
}

/// One connection's place in the counts, given back however it ends.
struct Connection<'a> {
    id: u64,
    open: &'a AtomicUsize,
    waiting: &'a Mutex<Waiting>,
    counted: bool,
}

impl Connection<'_> {
    /// Out of the waiting list and into a slot, if there is one.
    fn authenticated(&mut self) -> bool {
        edm_core::lock(self.waiting).leave(self.id);
        // A compare-and-swap loop rather than `fetch_update`, which newer
        // compilers have renamed (and warn about) and older ones lack the
        // new name of.
        let mut n = self.open.load(Ordering::SeqCst);
        let taken = loop {
            if n >= MAX_CONNECTIONS {
                break false;
            }
            match self
                .open
                .compare_exchange(n, n + 1, Ordering::SeqCst, Ordering::SeqCst)
            {
                Ok(_) => break true,
                Err(now) => n = now,
            }
        };
        self.counted = taken;
        taken
    }
}

impl Drop for Connection<'_> {
    fn drop(&mut self) {
        edm_core::lock(self.waiting).leave(self.id);
        if self.counted {
            self.open.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

fn serve(
    stream: TcpStream,
    token: &str,
    window: Window<'_>,
    mut connection: Connection<'_>,
    clients: Arc<Mutex<Clients>>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(AUTH_WITHIN))?;
    let mut out = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let mut authenticated = false;
    let mut rights = Rights::Full;
    let read_token = read_token_of(token);
    let add_token = add_token_of(token);
    let mut via_mcp = false;
    loop {
        let mut line = String::new();
        let limit = if authenticated {
            MAX_LINE
        } else {
            MAX_AUTH_LINE
        };
        let read = (&mut reader).take(limit).read_line(&mut line)?;
        if read == 0 {
            return Ok(());
        }
        if !line.ends_with('\n') && read as u64 >= limit {
            write_reply(
                &mut out,
                &Value::Null,
                Err(if authenticated {
                    "a request may be at most 1 MiB".into()
                } else {
                    "authenticate first".into()
                }),
            )?;
            return Ok(());
        }
        let parsed = serde_json::from_str::<Value>(&line);
        // The line may hold the token: written over once read, the request kept in `message`.
        edm_core::wipe::string(&mut line);
        let Ok(message) = parsed else {
            write_reply(&mut out, &Value::Null, Err("that is not JSON".into()))?;
            if authenticated {
                continue;
            }
            // Before the token, nothing but the token is answered twice.
            return Ok(());
        };
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        let method = message
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let params = message.get("params").cloned().unwrap_or(Value::Null);

        if !authenticated {
            // A per-client token first: hashed, looked up by name, last-used updated.
            let given = params.get("token").and_then(Value::as_str).unwrap_or("");
            if !given.is_empty() {
                let Ok(mut clients) = clients.lock() else {
                    write_reply(&mut out, &id, Err("the client store is poisoned".into()))?;
                    continue;
                };
                if let Some(client_rights) = clients.authenticate(given) {
                    rights = client_rights;
                    via_mcp = params.get("client").and_then(Value::as_str) == Some("mcp");
                    if !connection.authenticated() {
                        write_reply(
                            &mut out,
                            &id,
                            Err(format!(
                                "EDM takes {MAX_CONNECTIONS} connections at once; close one first"
                            )),
                        )?;
                        return Ok(());
                    }
                    authenticated = true;
                    reader.get_ref().set_read_timeout(Some(IDLE_WITHIN))?;
                    out.set_read_timeout(Some(IDLE_WITHIN))?;
                    write_reply(&mut out, &id, Ok(json!({ "authenticated": true })))?;
                    continue;
                }
            }
            // The legacy full token, and the derived read and add tokens.
            let full = constant_time_eq(given.as_bytes(), token.as_bytes());
            let reads = !full && constant_time_eq(given.as_bytes(), read_token.as_bytes());
            let adds = !full && constant_time_eq(given.as_bytes(), add_token.as_bytes());
            if method == "auth" && (full || reads || adds) {
                rights = if full {
                    Rights::Full
                } else if adds {
                    Rights::Add
                } else {
                    Rights::Read
                };
                via_mcp = params.get("client").and_then(Value::as_str) == Some("mcp");
                if !connection.authenticated() {
                    write_reply(
                        &mut out,
                        &id,
                        Err(format!(
                            "EDM takes {MAX_CONNECTIONS} connections at once; close one first"
                        )),
                    )?;
                    return Ok(());
                }
                authenticated = true;
                // On the reader's own socket: on Windows a clone does not carry the
                // option back, and a connection idle for the authentication limit was cut.
                reader.get_ref().set_read_timeout(Some(IDLE_WITHIN))?;
                out.set_read_timeout(Some(IDLE_WITHIN))?;
                write_reply(&mut out, &id, Ok(json!({ "authenticated": true })))?;
                continue;
            }
            // Nothing else is answered, and the connection ends.
            write_reply(&mut out, &id, Err("authenticate first".into()))?;
            return Ok(());
        }

        if CLOSING.load(Ordering::SeqCst) {
            write_reply(&mut out, &id, Err("EDM is closing".into()))?;
            return Ok(());
        }
        if !rights.allows(&method) {
            write_reply(&mut out, &id, Err(rights.refusal().into()))?;
            continue;
        }
        // What scripts and assistants did through this port, asked and answered here: kept in
        // memory only, the newest last.
        if method == "control.activity" {
            write_reply(&mut out, &id, Ok(activity::recent()))?;
            continue;
        }
        // The web hosts EDM asked this run, from memory (gaps row H25).
        if method == "connections.recent" {
            let hosts: Vec<Value> = edm_core::contacted::recent()
                .into_iter()
                .map(|c| {
                    json!({
                        "reasons": edm_core::contacted::reasons_of(&c.host),
                        "host": c.host, "requests": c.requests, "first": c.first, "last": c.last,
                    })
                })
                .collect();
            write_reply(&mut out, &id, Ok(json!({ "hosts": hosts })))?;
            continue;
        }
        activity::note(&method, via_mcp);
        // What only reads, answered here: the window is not woken for it.
        if let Some(answer) = window
            .reads
            .and_then(|reads| reads(&method, &params, via_mcp))
        {
            write_reply(&mut out, &id, answer)?;
            continue;
        }
        let (reply, answered) = mpsc::channel();
        if window
            .to_window
            .send(Request {
                via_mcp,
                method,
                params,
                reply,
            })
            .is_err()
        {
            write_reply(&mut out, &id, Err("EDM is closing".into()))?;
            return Ok(());
        }
        (window.wake)();
        let answer = wait_for(&answered, &CLOSING, ANSWER_WITHIN);
        write_reply(&mut out, &id, answer)?;
    }
}

/// The window's answer; or, when EDM quits first, that it is closing.
fn wait_for(
    answered: &mpsc::Receiver<Result<Value, String>>,
    closing: &AtomicBool,
    within: Duration,
) -> Result<Value, String> {
    let until = Instant::now() + within;
    loop {
        match answered.recv_timeout(ANSWER_LOOK) {
            Ok(answer) => return answer,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("EDM is closing".into()),
            Err(mpsc::RecvTimeoutError::Timeout) if closing.load(Ordering::SeqCst) => {
                return Err("EDM is closing".into());
            }
            Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() >= until => {
                return Err("the window did not answer in time".into());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

fn write_reply(
    out: &mut TcpStream,
    id: &Value,
    answer: Result<Value, String>,
) -> std::io::Result<()> {
    let reply = match answer {
        Ok(result) => json!({ "id": id, "ok": true, "result": result }),
        Err(error) => json!({ "id": id, "ok": false, "error": error }),
    };
    let mut text = reply.to_string();
    text.push('\n');
    out.write_all(text.as_bytes())?;
    out.flush()
}

/// Compares without stopping at the first difference, so the time a wrong
/// guess takes says nothing about how much of it was right.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// The port this EDM wrote to `control.port`, if it wrote one.
static WRITTEN: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

/// Says where the protocol is listening, for `EDM mcp` and scripts to find.
pub fn write_port(home: &Path, port: u16) -> std::io::Result<()> {
    std::fs::write(home.join(edm_core::paths::CONTROL_PORT), port.to_string())?;
    WRITTEN.store(port, Ordering::Relaxed);
    Ok(())
}

/// Takes `control.port` away as EDM quits, so `EDM mcp` run later is not
/// sent to a port nobody listens on — or that something else has since
/// taken. Only the port this EDM wrote: one another EDM wrote since is its.
pub fn forget_port(home: &Path) {
    let port = WRITTEN.swap(0, Ordering::Relaxed);
    let file = home.join(edm_core::paths::CONTROL_PORT);
    let ours = std::fs::read_to_string(&file)
        .ok()
        .and_then(|text| text.trim().parse::<u16>().ok())
        .is_some_and(|written| port != 0 && written == port);
    if ours {
        let _ = std::fs::remove_file(file);
    }
}

#[cfg(test)]
mod tests;

/// The last requests made through the port, in memory alone: what was asked (the method, not its
/// parameters, which may hold an address or a password), by which kind of client, and when.
pub mod activity {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use serde_json::{json, Value};

    /// How many are kept.
    const KEPT: usize = 100;

    static LOG: Mutex<VecDeque<(u64, String, bool)>> = Mutex::new(VecDeque::new());

    pub(super) fn note(method: &str, via_mcp: bool) {
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let mut log = edm_core::lock(&LOG);
        if log.len() == KEPT {
            log.pop_front();
        }
        log.push_back((at, method.to_string(), via_mcp));
    }

    /// One request a script or an assistant made: when, and what it asked for by name.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Call {
        /// Seconds since 1970 (UTC).
        pub at: u64,
        /// The method's name; never its parameters.
        pub method: String,
        /// An assistant (through MCP) rather than a script.
        pub assistant: bool,
    }

    /// The requests kept, the newest last.
    pub fn calls() -> Vec<Call> {
        edm_core::lock(&LOG)
            .iter()
            .map(|(at, method, assistant)| Call {
                at: *at,
                method: method.clone(),
                assistant: *assistant,
            })
            .collect()
    }

    pub(super) fn recent() -> Value {
        let log = edm_core::lock(&LOG);
        let rows: Vec<Value> = log
            .iter()
            .map(|(at, method, mcp)| {
                json!({
                    "at": at,
                    "method": method,
                    "client": if *mcp { "assistant" } else { "script" },
                })
            })
            .collect();
        json!({ "requests": rows })
    }
}
