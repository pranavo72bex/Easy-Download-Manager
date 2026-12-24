// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a row asks of the engine its torrent runs on: one torrent in a session of its own.

use std::collections::HashSet;
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::Path;

pub(super) use edm_torrent::{Error, FileInfo, Setup, Source, State, Stats};
use edm_torrent::{Session, Torrent};

use super::follow;
use crate::videopage::provider::Boxed;

/// A torrent added to its session. Ended by its setup's token, or by [`Engine::forget`].
pub(super) trait Engine: Send + Sync {
    /// Its name, once its metadata is known.
    fn name(&self) -> Option<String>;
    /// Its info-hash, in hexadecimal.
    fn info_hash(&self) -> String;
    /// The folder its files are written in.
    fn output_folder(&self) -> &Path;
    /// Its files, in its own order.
    fn files(&self) -> Result<Vec<FileInfo>, Error>;
    /// Its state and counts now.
    fn stats(&self) -> Result<Stats, crate::Error>;
    /// Where it listens for peers, where it does.
    fn listen_addr(&self) -> Option<SocketAddr>;
    /// Its download ceiling now, in bytes a second.
    fn download_bps(&self) -> Option<NonZeroU32>;
    /// Sets that ceiling: only when it changed (`Session::set_download_bps`).
    fn set_download_bps(&self, bps: Option<NonZeroU32>);
    /// Asks for the files at these places, and no others.
    fn ask_for<'a>(&'a self, files: &'a HashSet<usize>) -> Boxed<'a, Result<(), Error>>;
    /// Lets go of the torrent, its files deleted where `delete_files`.
    fn forget(&self, delete_files: bool) -> Boxed<'_, Result<(), Error>>;
    /// Stops its transfer where it is live; `false` where it is not.
    fn pause(&self) -> Boxed<'_, Result<bool, Error>>;
    /// Starts it again where it is paused; `false` where it is not.
    fn resume(&self) -> Boxed<'_, Result<bool, Error>>;
    /// Announces it again where it is live; `false` where it is not.
    fn reannounce(&self) -> Boxed<'_, Result<bool, Error>>;
}

/// The engine in EDM's own process.
struct Local {
    session: Session,
    torrent: Torrent,
}

/// Starts a session and adds the torrent `source` names to it, over the files already on disk:
/// the files at the places in `only` (`None`, every one), in `folder` where not the session's.
pub(super) async fn start(
    setup: Setup,
    source: Source,
    only: Option<Vec<usize>>,
    folder: Option<&Path>,
) -> Result<Box<dyn Engine>, crate::Error> {
    let failed = crate::Error::Internal;
    let session = Session::start(setup)
        .await
        .map_err(|e| failed(format!("the torrent engine would not start: {e}")))?;
    let torrent = add_following(&session, source, only, folder)
        .await
        .map_err(|e| failed(format!("the torrent could not be added: {e}")))?
        .ok_or_else(|| failed("the torrent produced no handle".into()))?;
    Ok(Box::new(Local { session, torrent }))
}

/// Adds `source` to `session`. A magnet follows the network while it finds its metadata
/// ([`follow::retried_on_move`]); a `.torrent` file, whose metadata is in hand, is added at once.
async fn add_following(
    session: &Session,
    source: Source,
    only: Option<Vec<usize>>,
    folder: Option<&Path>,
) -> Result<Option<Torrent>, Error> {
    match source {
        Source::Magnet(_) => {
            follow::retried_on_move(crate::only_through::moves, follow::LOOK, || {
                session.add(source.clone(), only.clone(), folder)
            })
            .await
        }
        file => session.add(file, only, folder).await,
    }
}

impl Engine for Local {
    fn name(&self) -> Option<String> {
        self.torrent.name()
    }
    fn info_hash(&self) -> String {
        self.torrent.info_hash()
    }
    fn output_folder(&self) -> &Path {
        self.torrent.output_folder()
    }
    fn files(&self) -> Result<Vec<FileInfo>, Error> {
        self.torrent.files()
    }
    fn stats(&self) -> Result<Stats, crate::Error> {
        Ok(self.torrent.stats())
    }
    fn listen_addr(&self) -> Option<SocketAddr> {
        self.session.listen_addr()
    }
    fn download_bps(&self) -> Option<NonZeroU32> {
        self.session.download_bps()
    }
    fn set_download_bps(&self, bps: Option<NonZeroU32>) {
        self.session.set_download_bps(bps);
    }
    fn ask_for<'a>(&'a self, files: &'a HashSet<usize>) -> Boxed<'a, Result<(), Error>> {
        Box::pin(self.session.ask_for(&self.torrent, files))
    }
    fn forget(&self, delete_files: bool) -> Boxed<'_, Result<(), Error>> {
        Box::pin(self.session.forget(self.torrent.id(), delete_files))
    }
    fn pause(&self) -> Boxed<'_, Result<bool, Error>> {
        Box::pin(self.session.pause(&self.torrent))
    }
    fn resume(&self) -> Boxed<'_, Result<bool, Error>> {
        Box::pin(self.session.resume(&self.torrent))
    }
    fn reannounce(&self) -> Boxed<'_, Result<bool, Error>> {
        Box::pin(self.session.reannounce(&self.torrent))
    }
}
