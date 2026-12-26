// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A download a connector runs itself: started, asked, and how it stands.

use super::process::{Process, Trouble};
use super::rpc::{Request, Start, Started, State, Status};
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

/// How long a running one may go without saying how it stands.
const QUIET: Duration = Duration::from_secs(30);

/// When a row last said how it stands, and what; nothing until its first.
pub(super) type Stands = (Instant, Option<Status>);

/// A download a connector runs. Letting it go has the connector forget it, its files kept.
pub struct Row {
    process: Arc<Process>,
    number: u64,
    since: Instant,
    stands: watch::Receiver<Stands>,
}

impl Row {
    /// Has `process` start `start`, under a number of its own. Letting go of this ends it.
    pub(super) async fn start(
        process: Arc<Process>,
        mut start: Start,
        said: mpsc::UnboundedSender<String>,
    ) -> Result<(Started, Self), Trouble> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        start.row = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut row = Self {
            number: start.row,
            since: Instant::now(),
            stands: process.follow(start.row),
            process,
        };
        let answer = row.process.ask(Request::Start(start), said).await?;
        // A magnet may have looked for its files for minutes, with no status to say.
        row.since = Instant::now();
        let started = serde_json::from_value(answer)
            .map_err(|e| Trouble::Rubbish(super::rpc::Bad::Shape(e.to_string())))?;
        Ok((started, row))
    }

    /// Its number, which every request about it carries.
    pub fn number(&self) -> u64 {
        self.number
    }

    /// When it last said how it stands, and what; none yet is no trouble, until it has been quiet
    /// too long.
    pub fn status(&self) -> Result<Option<(Instant, Status)>, Trouble> {
        if self.stands.has_changed().is_err() {
            return Err(Trouble::Ended);
        }
        let (at, status) = self.stands.borrow().clone();
        let paused = status.as_ref().is_some_and(|s| s.state == State::Paused);
        if !paused && at.max(self.since).elapsed() > QUIET {
            return Err(Trouble::Silent);
        }
        Ok(status.map(|status| (at, status)))
    }

    /// Asks its connector, and waits.
    pub(crate) async fn ask(&self, request: Request) -> Result<Value, Trouble> {
        self.process.ask(request, mpsc::unbounded_channel().0).await
    }

    /// Tells its connector, and does not wait.
    pub(crate) fn tell(&self, request: Request) {
        self.process.tell(request);
    }
}

impl Drop for Row {
    fn drop(&mut self) {
        self.tell(Request::Remove {
            row: self.number,
            delete_files: false,
        });
    }
}
