// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A running torrent following the computer's network, and a finished one's sharing held with
//! the downloads (gaps row N8). A laptop or a phone moves between networks and comes back with
//! another address: the peers it had cannot reach it there, and its trackers and the DHT name
//! the old one, so a torrent announces itself again on the new one. A hold on the downloads
//! (`DownloadList::hold_for`: a metered connection, a low battery) holds the sharing too, which
//! sends as much as it fetches.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use std::future::Future;
use std::time::Duration;

use edm_torrent::{Session, Source, Torrent};

/// Whether every finished torrent's sharing is held, as the downloads are (`hold_sharing`).
static SHARING_HELD: AtomicBool = AtomicBool::new(false);

/// Holds every finished torrent's sharing, or (`false`) lets it go on: paused within a tick,
/// its time not counted while it is held, and announced afresh when it goes on.
pub(crate) fn hold_sharing(on: bool) {
    SHARING_HELD.store(on, Ordering::SeqCst);
}

/// Whether sharing is held now.
pub(super) fn sharing_held() -> bool {
    SHARING_HELD.load(Ordering::SeqCst)
}

/// The parts folders of torrents a person asked to announce again (Announce again, gaps row C6d):
/// each torrent takes its own at its next look and announces once.
static ASKED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Asks the torrent staged in `folder` to announce itself again at its next look.
pub(crate) fn ask_announce(folder: &Path) {
    let mut asked = crate::lock(&ASKED);
    if !asked.iter().any(|f| f == folder) {
        asked.push(folder.to_path_buf());
    }
}

/// Whether `folder`'s torrent was asked to announce, the asking cleared.
pub(super) fn take_ask(folder: &Path) -> bool {
    let mut asked = crate::lock(&ASKED);
    let before = asked.len();
    asked.retain(|f| f != folder);
    asked.len() != before
}

/// One torrent's watch on the computer's network (`only_through::moves`).
pub(super) struct Follow {
    seen: u64,
    /// The folder its parts are staged in: what Announce again names it by.
    folder: PathBuf,
}

impl Follow {
    /// Watching from the network as it is now.
    pub(super) fn new(folder: PathBuf) -> Follow {
        Follow {
            seen: crate::only_through::moves(),
            folder,
        }
    }

    /// The network taken as it is now, without announcing (a torrent just started again
    /// announced itself already).
    pub(super) fn settle(&mut self) {
        self.seen = crate::only_through::moves();
    }

    /// Announces `torrent` again where the network changed since the last look. One not live
    /// (still checking its files, paused) announces itself when it starts, so the change is
    /// taken as seen either way. A failure is let go: the torrent goes on as it was.
    pub(super) async fn follow(&mut self, session: &Session, torrent: &Torrent) {
        let now = crate::only_through::moves();
        let asked = take_ask(&self.folder);
        if now != self.seen || asked {
            self.seen = now;
            let _ = session.reannounce(torrent).await;
        }
    }
}

/// How often a magnet still finding its metadata looks at the network.
const LOOK: Duration = Duration::from_secs(1);

/// Runs `attempt` (a magnet's add, which waits for its metadata from peers, trackers and the
/// DHT) again from the start each time `moves()` says the network changed while it waited: the
/// lookup it began asked from an address the computer no longer has, and with no peer answering
/// it waits with no end. The attempt dropped, its half-made lookup goes with it, and the new
/// one asks from the address now. A result, good or bad, ends it (gaps row N8).
pub(super) async fn retried_on_move<T, F, Fut>(
    moves: impl Fn() -> u64,
    look: Duration,
    mut attempt: F,
) -> T
where
    F: FnMut() -> Fut,
    Fut: Future<Output = T>,
{
    loop {
        let began = moves();
        let run = attempt();
        tokio::pin!(run);
        let mut tick = tokio::time::interval(look);
        loop {
            tokio::select! {
                result = &mut run => return result,
                _ = tick.tick() => {
                    if moves() != began {
                        break;
                    }
                }
            }
        }
    }
}

/// Adds `source` to `session`. A magnet follows the network while it finds its metadata
/// ([`retried_on_move`]); a `.torrent` file, whose metadata is in hand, is added at once.
pub(super) async fn add_following(
    session: &Session,
    source: Source,
    only: Option<Vec<usize>>,
) -> Result<Option<Torrent>, edm_torrent::Error> {
    match source {
        Source::Magnet(_) => {
            retried_on_move(crate::only_through::moves, LOOK, || {
                session.add(source.clone(), only.clone(), None)
            })
            .await
        }
        file => session.add(file, only, None).await,
    }
}

#[cfg(test)]
mod tests;
