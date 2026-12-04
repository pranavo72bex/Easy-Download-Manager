// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a person chose for a torrent: how long a finished one is shared, and what a session
//! tells the world.

/// How long a finished torrent is shared: until it has sent `ratio` times its
/// size or for `minutes`, whichever comes first, sending at most `upload_kbps`
/// (0: no limit of its own).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Share {
    /// How many times its size it sends before it stops.
    pub ratio: f64,
    /// The longest it is shared, in minutes.
    pub minutes: u64,
    /// The most it sends, in KiB a second; 0 for no limit of its own.
    pub upload_kbps: u64,
}

/// What a torrent session tells the world, from Options › BitTorrent (gaps row H26). The
/// default is what EDM always did: a client name and version, and the router asked to open
/// the listening port.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TorrentPrivacy {
    /// Peers and trackers are told as little as possible of the client: a plain peer id and
    /// name, no version.
    pub hide_identity: bool,
    /// The router is not asked to forward the listening port (UPnP).
    pub no_upnp: bool,
}
