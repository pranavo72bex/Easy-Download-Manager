// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The data a download is asked with and answers with: [`HostLimit`], [`Finished`] and the
//! engine's [`Update`]s.

use std::path::PathBuf;

use crate::category;
use crate::progress::Progress;

/// Fewer connections for one site: its host, or a suffix of it
/// (`example.com` covers `dl.example.com`), and how many it takes.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HostLimit {
    /// The host, or a suffix of it, the limit is for.
    pub host: String,
    /// How many connections that site takes.
    pub connections: usize,
}

/// What happened, once it stopped happening.
#[derive(Debug)]
pub struct Finished {
    /// Where the finished file is.
    pub path: PathBuf,
    /// Its size in bytes.
    pub bytes: u64,
    /// How many connections it used.
    pub connections: usize,
    /// What it was sorted as, whether or not sorting was on.
    pub category: category::Category,
    /// Whether a digest was checked, and matched.
    pub verified: bool,
    /// How many mirrors the bytes came from. One unless a Metalink named
    /// others that agreed about the file.
    pub mirrors: usize,
    /// Something left behind that the person should hear of, though the
    /// download itself is whole: a torrent's staged copy that could not be
    /// removed after it was copied across disks.
    pub left_behind: Option<String>,
    /// What the file is where its name says otherwise: a program named as a picture or a
    /// document (`disguise`). Read once the file is in place.
    pub disguised: Option<&'static str>,
}

/// What the engine tells a caller while a download is in flight.
///
/// The name is sent as well as the byte counts because it is learned by the
/// probe, before a single byte has arrived, and a list of long URLs is not a
/// list anyone can read. Waiting for the download to finish to name its own
/// row shows the URL for exactly as long as the name is useful.
#[derive(Debug, Clone, PartialEq)]
pub enum Update {
    /// The filename the probe settled on, and what kind of file it is.
    ///
    /// The category comes with the name rather than at assembly because a
    /// list that can be filtered by kind has to know the kind of every row,
    /// not only the finished ones.
    Named {
        /// The filename the server or URL gives to the file.
        name: String,
        /// Which category the file falls into.
        category: category::Category,
    },
    /// How far the download has got.
    Progress(Progress),
    /// A torrent's swarm at this sample: its peers and what was sent to them.
    Swarm(crate::torrent::Swarm),
    /// A torrent's files, once its metadata is known.
    Files(Vec<crate::torrent::TorrentFile>),
    /// The server's ETag or Last-Modified for the file being fetched.
    Validator(String),
    /// Something the download wants its row to say beside its state, in English as one of
    /// [`NOTES`] says it (the window says it in the person's language): higher qualities passed
    /// over as protected, a live stream's pieces gone before they were fetched, parts of a stream
    /// in another format left out.
    Note(String),
    /// A connector said for the first time which files the row's link is. The row is the first.
    Targets {
        /// The connector's ID.
        connector: String,
        /// The files' names, where it gave them.
        names: Vec<Option<String>>,
    },
    /// A torrent's magnet link, once its source is known.
    Magnet(String),
    /// The address the server answered from and how long its answer took to begin, in
    /// milliseconds.
    Server {
        /// The server's address.
        address: std::net::IpAddr,
        /// Milliseconds from the request to the answer's headers.
        round_trip_ms: u32,
    },
    /// A range failed and is about to be tried again: attempt `attempt`
    /// (the first try is 1) of `of`, 0 being "keep trying". Over once bytes
    /// arrive again.
    Retrying {
        /// Which attempt this is; the first try is 1.
        attempt: u32,
        /// Total attempts allowed; 0 means keep trying indefinitely.
        of: u32,
        /// What failed, in the engine's words, so the row can say why.
        why: String,
        /// How long it waits before the next attempt.
        wait: std::time::Duration,
    },
}
