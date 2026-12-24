// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A row's engine in a connector's process: what [`Engine`] asks goes there as `engine.*` requests.

use super::engine::{Engine, Error, FileInfo, State, Stats};
use super::{download_cap, local_file, run_to_end};
use crate::connectors::rpc::{self, Done, Limits, Request, Start};
use crate::connectors::{telling, Connectors, Row, Trouble};
use crate::download::{Finished, Options, Update};
use crate::videopage::provider::Boxed;
use std::collections::HashSet;
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tokio::sync::mpsc::{self, Sender};
use tokio_util::sync::CancellationToken;

struct Remote {
    row: Row,
    /// What a person knows the connector as.
    connector: String,
    name: Option<String>,
    info_hash: String,
    dir: PathBuf,
    files: Vec<FileInfo>,
    limits: Mutex<Limits>,
}

/// Downloads `url` with the connector `id` of `all`, which fetches it itself: into the row's own
/// staging folder, over what an earlier run left there. EDM puts what is whole in its place.
pub async fn download_through(
    all: &Connectors,
    id: &str,
    url: &str,
    options: &Options,
    report: Option<Sender<Update>>,
) -> Result<Finished, crate::Error> {
    let dir = options.parts_dir.join("files");
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(crate::Error::Disk)?;
    let _share = options.limiter.share();
    let limits = Limits {
        download_bps: download_cap(options).await.map(NonZeroU32::get),
        upload_bps: None,
    };
    let torrent = &options.torrent;
    let private = torrent.no_public_discovery;
    let start = Start {
        // Numbered as it is started.
        row: 0,
        source: match local_file(url) {
            Some(file) => rpc::Source::File(file.to_string_lossy().into_owned()),
            None => rpc::Source::Url(url.to_owned()),
        },
        dir: dir.to_string_lossy().into_owned(),
        only: torrent.only.clone(),
        trackers: torrent.trackers.clone(),
        limits,
        setup: rpc::Setup {
            private,
            listen: options.proxy_for(url).is_none(),
            upnp: !private && !torrent.privacy.no_upnp,
            dht_nodes: None,
            blocklist_url: torrent.blocklist.clone(),
            hide_identity: torrent.privacy.hide_identity,
        },
    };
    let connector = all.name(id);
    let (say, words) = mpsc::unbounded_channel();
    let started = async {
        let started = all.start(id, start, say.clone()).await;
        started.map_err(|why| failed(&why, &connector))
    };
    let (started, row) = telling(options, &report, started, words).await?;
    let files = started.files.into_iter().map(|file| FileInfo {
        relative: file.path.into(),
        len: file.len,
    });
    let engine = Remote {
        row,
        connector,
        name: started.name,
        info_hash: started.info_hash,
        dir,
        files: files.collect(),
        limits: Mutex::new(limits),
    };
    let token = CancellationToken::new();
    let (finished, _) = run_to_end(Box::new(engine), &token, options, report.as_ref()).await?;
    Ok(finished)
}

/// What the row says of `why`. One that ended is worth trying again: what it wrote is kept.
fn failed(why: &Trouble, connector: &str) -> crate::Error {
    crate::Error::Internal(match why {
        Trouble::Ended => format!(
            "{connector} stopped before the download was done: try again, and it goes on from \
             what it has"
        ),
        why => why.words(connector),
    })
}

impl Remote {
    async fn asked(&self, request: Request) -> Result<serde_json::Value, Error> {
        let answer = self.row.ask(request).await;
        answer.map_err(|why| why.words(&self.connector).into())
    }

    async fn done(&self, request: Request) -> Result<bool, Error> {
        let answer = self.asked(request).await?;
        serde_json::from_value::<Done>(answer)
            .map(|answer| answer.done)
            .map_err(|e| e.to_string().into())
    }
}

impl Engine for Remote {
    fn name(&self) -> Option<String> {
        self.name.clone()
    }
    fn info_hash(&self) -> String {
        self.info_hash.clone()
    }
    fn output_folder(&self) -> &Path {
        &self.dir
    }
    fn files(&self) -> Result<Vec<FileInfo>, Error> {
        Ok(self.files.clone())
    }
    fn stats(&self) -> Result<Stats, crate::Error> {
        let status = self.row.status();
        let status = status.map_err(|why| failed(&why, &self.connector))?;
        let Some(status) = status else {
            return Ok(Stats {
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
        Ok(Stats {
            state: match status.state {
                rpc::State::Initializing => State::Initializing,
                rpc::State::Live => State::Live,
                rpc::State::Paused => State::Paused,
                rpc::State::Error => State::Error,
            },
            error: status.error,
            progress_bytes: status.progress_bytes,
            uploaded_bytes: status.uploaded_bytes,
            total_bytes: status.total_bytes,
            finished: status.finished,
            peers_connected: status.peers_connected,
            peers_seen: status.peers_seen,
            seeders_connected: status.seeders_connected,
        })
    }
    fn listen_addr(&self) -> Option<SocketAddr> {
        None
    }
    fn download_bps(&self) -> Option<NonZeroU32> {
        crate::lock(&self.limits)
            .download_bps
            .and_then(NonZeroU32::new)
    }
    fn set_download_bps(&self, bps: Option<NonZeroU32>) {
        let mut limits = crate::lock(&self.limits);
        limits.download_bps = bps.map(NonZeroU32::get);
        self.row.tell(Request::SetLimits {
            row: self.row.number(),
            limits: *limits,
        });
    }
    fn ask_for<'a>(&'a self, files: &'a HashSet<usize>) -> Boxed<'a, Result<(), Error>> {
        let mut only: Vec<usize> = files.iter().copied().collect();
        only.sort_unstable();
        let row = self.row.number();
        Box::pin(async move {
            let only = Some(only);
            self.asked(Request::SelectFiles { row, only }).await?;
            Ok(())
        })
    }
    fn forget(&self, delete_files: bool) -> Boxed<'_, Result<(), Error>> {
        let row = self.row.number();
        Box::pin(async move {
            self.asked(Request::Remove { row, delete_files }).await?;
            Ok(())
        })
    }
    fn pause(&self) -> Boxed<'_, Result<bool, Error>> {
        let row = self.row.number();
        Box::pin(self.done(Request::Pause { row }))
    }
    fn resume(&self) -> Boxed<'_, Result<bool, Error>> {
        let row = self.row.number();
        Box::pin(self.done(Request::Resume { row }))
    }
    fn reannounce(&self) -> Boxed<'_, Result<bool, Error>> {
        let row = self.row.number();
        Box::pin(self.done(Request::Reannounce { row }))
    }
}
