// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The client of the running EDM's control protocol: finds its port and token, connects, and
//! asks one request at a time (the command line uses it).

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::Path;

use serde_json::{json, Value};

use crate::Error;

const ANSWER_WITHIN: std::time::Duration = std::time::Duration::from_secs(90);

/// How long a click, a typed word or a key is given to be drawn before the next read.
const DRAWN_AFTER: std::time::Duration = std::time::Duration::from_millis(350);

/// Where the running EDM listens and the token it wants, read afresh each
/// time a connection is made.
pub type Finder = Box<dyn Fn() -> Result<(u16, String), Error> + Send>;

/// A connection to the running EDM's control protocol, made again when EDM
/// has gone and come back.
///
/// Made once, every call would fail after EDM restarted until the AI
/// client restarted too — and EDM's port is a new one each
/// start, so the port and token are read again rather than reused.
pub struct Control {
    link: Option<(TcpStream, BufReader<TcpStream>)>,
    find: Finder,
}

impl Control {
    /// Connects to `port` with `token`, and to the same again later.
    pub fn connect(port: u16, token: &str) -> Result<Control, Error> {
        let token = token.to_string();
        Control::with(Box::new(move || Ok((port, token.clone()))))
    }

    /// Connects wherever `find` says, now and on each reconnection.
    pub fn with(find: Finder) -> Result<Control, Error> {
        let mut control = Control { link: None, find };
        control.reconnect()?;
        Ok(control)
    }

    fn reconnect(&mut self) -> Result<(), Error> {
        self.link = None;
        let (port, token) = (self.find)()?;
        let stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| {
            // Most often a port file left by an EDM that has since gone.
            format!(
                "EDM is not running: nothing answers on port {port} ({e}); start it with \
                 --control 0"
            )
        })?;
        // An answer that never comes (a minimized window draws no frame to
        // take a screenshot in) ends the wait rather than hanging the
        // assistant for good.
        stream
            .set_read_timeout(Some(ANSWER_WITHIN))
            .map_err(Error::from_display)?;
        let replies = BufReader::new(stream.try_clone().map_err(Error::from_display)?);
        self.link = Some((stream, replies));
        if let Err(why) = self.exchange("auth", &json!({ "token": token })) {
            self.link = None;
            return Err(why);
        }
        Ok(())
    }

    /// Whether the connection is still there: EDM, quitting, closes it, and
    /// a write to it would seem to succeed until the reply never came.
    fn alive(&self) -> bool {
        let Some((stream, replies)) = &self.link else {
            return false;
        };
        if !replies.buffer().is_empty() {
            return true;
        }
        if stream.set_nonblocking(true).is_err() {
            return false;
        }
        let mut byte = [0u8; 1];
        let open = match stream.peek(&mut byte) {
            Ok(0) => false,
            Ok(_) => true,
            Err(e) => e.kind() == std::io::ErrorKind::WouldBlock,
        };
        stream.set_nonblocking(false).is_ok() && open
    }

    /// Sends one request to the running window and returns its answer, reconnecting first if the window was restarted.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        if !self.alive() {
            self.reconnect()?;
        }
        let answer = self.exchange(method, &params).map_err(String::from);
        // A click, a typed word or a key is done a frame at a time: what
        // is drawn next is read after it has been.
        if answer.is_ok() && matches!(method, "ui.click" | "ui.type" | "ui.key") {
            std::thread::sleep(DRAWN_AFTER);
        }
        if answer.is_err() && !self.alive() {
            // Gone mid-call: the next call connects again.
            self.link = None;
        }
        answer
    }

    fn exchange(&mut self, method: &str, params: &Value) -> Result<Value, Error> {
        let Some((out, replies)) = &mut self.link else {
            return Err("EDM closed the connection".into());
        };
        let line = json!({ "id": 1, "method": method, "params": params });
        writeln!(out, "{line}").map_err(Error::from_display)?;
        let mut reply = String::new();
        if let Err(e) = replies.read_line(&mut reply) {
            // A reply that comes late would be read as the next call's:
            // the connection is made afresh instead.
            self.link = None;
            return Err(Error::from_display(e));
        }
        let reply: Value =
            serde_json::from_str(&reply).map_err(|_| Error::from("EDM closed the connection"))?;
        if reply.get("ok") == Some(&Value::Bool(true)) {
            Ok(reply.get("result").cloned().unwrap_or(Value::Null))
        } else {
            Err(reply
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("EDM refused")
                .into())
        }
    }
}

/// Where the running EDM's control port and token are: the options, else
/// the files EDM keeps in its home. Read again on each reconnection.
pub fn finder(home: &Path, port: Option<String>, token_file: Option<String>) -> Finder {
    let home = home.to_path_buf();
    Box::new(move || {
        // The token before the port: EDM removes the port file before it writes a new token and
        // writes the port once bound, so a token read first is never sent to a port left by a
        // crash that someone else may now hold (security audit).
        let token = token_file
            .clone()
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| home.join(edm_core::paths::CONTROL_TOKEN));
        let token = std::fs::read_to_string(&token);
        let port = port
            .clone()
            .or_else(|| std::fs::read_to_string(home.join(edm_core::paths::CONTROL_PORT)).ok())
            .and_then(|p| p.trim().parse::<u16>().ok());
        match (port, token) {
            (Some(port), Ok(token)) => Ok((port, token.trim().to_string())),
            _ => Err("no running EDM to talk to: start EDM with --control 0".into()),
        }
    })
}
