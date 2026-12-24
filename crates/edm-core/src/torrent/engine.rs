// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A row's engine: a download a connector runs, asked by `engine.*` requests.

use crate::connectors::rpc::{Done, File, Limits, Request, Source, Start, State, Status};
use crate::connectors::{Connectors, Row, Trouble};
use crate::Error;
use std::collections::HashSet;
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::Instant;

/// What a connector is asked to start: once to fetch it, and again to share it.
#[derive(Clone)]
pub(super) struct Ask {
    pub all: Arc<Connectors>,
    /// The connector that runs it.
    pub id: String,
    pub start: Start,
    /// The `.torrent` it starts from, in place of `start`'s link.
    pub metainfo: Option<Vec<u8>>,
}

/// A download a connector runs. Letting it go has the connector forget it, its files kept.
pub(super) struct Engine {
    row: Row,
    /// What a person knows the connector as.
    connector: String,
    /// What to call it: its name, else its hash.
    pub name: String,
    /// The folder its files are written in.
    pub dir: PathBuf,
    /// Its files, in its own order.
    pub files: Vec<File>,
    /// A link anyone can start the same from.
    pub magnet: String,
    /// Where it listens for peers, where it does.
    pub listens: Option<SocketAddr>,
    limits: Mutex<Limits>,
    /// When its files were last asked for: what it said before that is of the files before.
    asked: Mutex<Option<Instant>>,
}

impl Ask {
    /// Starts it, its `.torrent` handed over in the file `at`. Its words meanwhile go to `said`.
    pub async fn start(&self, at: &Path, said: UnboundedSender<String>) -> Result<Engine, Error> {
        let mut start = self.start.clone();
        if let Some(bytes) = &self.metainfo {
            tokio::fs::write(at, bytes).await.map_err(Error::Disk)?;
            start.source = Source::File(at.to_string_lossy().into_owned());
        }
        let connector = self.all.name(&self.id);
        let (dir, limits) = (PathBuf::from(&start.dir), Mutex::new(start.limits));
        let started = self.all.start(&self.id, start, said).await;
        if self.metainfo.is_some() {
            let _ = tokio::fs::remove_file(at).await;
        }
        let (started, row) = started.map_err(|why| failed(&why, &connector))?;
        Ok(Engine {
            row,
            connector,
            name: started.name.unwrap_or(started.info_hash),
            dir,
            files: started.files,
            magnet: started.magnet,
            listens: started.listens,
            limits,
            asked: Mutex::default(),
        })
    }
}

/// What the row says of `why`. One that ended is worth trying again: what it wrote is kept.
fn failed(why: &Trouble, connector: &str) -> Error {
    Error::Internal(match why {
        Trouble::Ended => format!(
            "{connector} stopped before the download was done: try again, and it goes on from \
             what it has"
        ),
        why => why.words(connector),
    })
}

impl Engine {
    async fn done(&self, request: Request) -> Result<bool, Error> {
        let answer = self.ask(request).await?;
        serde_json::from_value::<Done>(answer)
            .map(|answer| answer.done)
            .map_err(|e| Error::Internal(e.to_string()))
    }

    async fn ask(&self, request: Request) -> Result<serde_json::Value, Error> {
        let answer = self.row.ask(request).await;
        answer.map_err(|why| Error::Internal(why.words(&self.connector)))
    }

    /// Its state and counts, as last said.
    pub fn stats(&self) -> Result<Status, Error> {
        let said = self.row.status();
        let said = said.map_err(|why| failed(&why, &self.connector))?;
        let Some((at, mut status)) = said else {
            return Ok(Status {
                row: self.row.number(),
                state: State::Initializing,
                error: None,
                progress_bytes: 0,
                uploaded_bytes: 0,
                total_bytes: 0,
                finished: false,
                peers_connected: None,
                peers_seen: None,
                seeders_connected: None,
            });
        };
        status.finished &= crate::lock(&self.asked).is_none_or(|asked| at > asked);
        Ok(status)
    }

    /// Its download ceiling now, in bytes a second.
    pub fn download_bps(&self) -> Option<NonZeroU32> {
        let limits = crate::lock(&self.limits);
        limits.download_bps.and_then(NonZeroU32::new)
    }

    /// Sets that ceiling: only when it changed, as each setting gives a second's allowance anew.
    pub fn set_download_bps(&self, bps: Option<NonZeroU32>) {
        let mut limits = crate::lock(&self.limits);
        limits.download_bps = bps.map(NonZeroU32::get);
        self.row.tell(Request::SetLimits {
            row: self.row.number(),
            limits: *limits,
        });
    }

    /// Asks for the files at these places, and no others.
    pub async fn ask_for(&self, files: &HashSet<usize>) -> Result<(), Error> {
        let mut only: Vec<usize> = files.iter().copied().collect();
        only.sort_unstable();
        let row = self.row.number();
        let only = Some(only);
        self.ask(Request::SelectFiles { row, only }).await?;
        *crate::lock(&self.asked) = Some(Instant::now());
        Ok(())
    }

    /// Lets go of the torrent, its files deleted where `delete_files`.
    pub async fn forget(&self, delete_files: bool) -> Result<(), Error> {
        let row = self.row.number();
        self.ask(Request::Remove { row, delete_files }).await?;
        Ok(())
    }

    /// Stops its transfer where it is live; `false` where it is not.
    pub async fn pause(&self) -> Result<bool, Error> {
        let row = self.row.number();
        self.done(Request::Pause { row }).await
    }

    /// Starts it again where it is paused; `false` where it is not.
    pub async fn resume(&self) -> Result<bool, Error> {
        let row = self.row.number();
        self.done(Request::Resume { row }).await
    }

    /// Announces it again where it is live; `false` where it is not.
    pub async fn reannounce(&self) -> Result<bool, Error> {
        let row = self.row.number();
        self.done(Request::Reannounce { row }).await
    }
}
