// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A magnet's wait for its files, which follows the computer's network.

use std::future::Future;
use std::path::Path;
use std::time::Duration;

use crate::{Error, Session, Source, Torrent};

impl Session {
    /// [`Session::add`], where `moves` counts the changes of the computer's network. A magnet
    /// follows it while it finds its metadata ([`retried_on_move`]); a `.torrent` file, whose
    /// metadata is in hand, is added at once.
    pub async fn add_following(
        &self,
        source: Source,
        only: Option<Vec<usize>>,
        folder: Option<&Path>,
        moves: impl Fn() -> u64,
    ) -> Result<Option<Torrent>, Error> {
        match source {
            Source::Magnet(_) => {
                retried_on_move(moves, LOOK, || {
                    self.add(source.clone(), only.clone(), folder)
                })
                .await
            }
            file => self.add(file, only, folder).await,
        }
    }
}

/// How often a magnet still finding its metadata looks at the network.
const LOOK: Duration = Duration::from_secs(1);

/// Runs `attempt` (a magnet's add, which waits for its metadata from peers, trackers and the
/// DHT) again from the start each time `moves()` says the network changed while it waited: the
/// lookup it began asked from an address the computer no longer has, and with no peer answering
/// it waits with no end. The attempt dropped, its half-made lookup goes with it, and the new
/// one asks from the address now. A result, good or bad, ends it.
async fn retried_on_move<T, F, Fut>(moves: impl Fn() -> u64, look: Duration, mut attempt: F) -> T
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

#[cfg(test)]
mod tests;
