// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! YouTube, as the core uses it: its pages are read by the connector `edm.video`, asked by
//! `videopage::provider`; fetching a framed stream is the core's own.

use std::sync::Mutex;

pub use edm_connector::reading::{PlayerClient, Playlist, PlaylistEntry};
pub(crate) use edm_net::youtube::origin;
pub use edm_net::youtube::{is_list, list_beside_video, playlist_address, video_id};

#[doc(hidden)]
pub mod framed;

pub use crate::videopage::provider::{
    read, read_at, read_for, read_for_without_numbered, read_playlist,
};

/// The clients the served rules name, for the connector to ask before its own, in their order.
static SERVED_CLIENTS: Mutex<Vec<PlayerClient>> = Mutex::new(Vec::new());

/// The clients the served rules name (`rules.json`'s `youtube.clients`), in place of any before:
/// a client YouTube stops answering is changed with no new build.
pub fn set_player_clients(clients: Vec<PlayerClient>) {
    *crate::lock(&SERVED_CLIENTS) = clients;
}

/// The clients the served rules name, as set last.
pub fn served_player_clients() -> Vec<PlayerClient> {
    crate::lock(&SERVED_CLIENTS).clone()
}

/// The player scripts whose checks the connector could not answer, by id, once each, and how many
/// of them were handed to [`take_unsolved_player`].
static UNSOLVED: Mutex<(Vec<String>, usize)> = Mutex::new((Vec::new(), 0));

pub(crate) fn note_unsolved(player: String) {
    let mut held = crate::lock(&UNSOLVED);
    if !held.0.contains(&player) {
        held.0.push(player);
    }
}

/// The player scripts whose checks were not answered since EDM started.
pub fn unsolved_players() -> Vec<String> {
    crate::lock(&UNSOLVED).0.clone()
}

/// The next player script not handed out yet, for the window to tell of once.
pub fn take_unsolved_player() -> Option<String> {
    let mut held = crate::lock(&UNSOLVED);
    let (all, handed) = &mut *held;
    let next = all.get(*handed).cloned()?;
    *handed += 1;
    Some(next)
}
