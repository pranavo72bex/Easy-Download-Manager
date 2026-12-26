// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! EDM's BitTorrent connector: torrents fetched and shared by `edm-torrent`, told what to do by
//! the core in messages. No window, and nothing of the core's.

mod program;

pub use program::{linked, run};
