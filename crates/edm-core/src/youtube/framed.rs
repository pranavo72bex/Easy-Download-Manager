// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! YouTube's framed stream: the formats a player's answer lists with neither an
//! address nor a cipher, served only by posting to the one address the answer names
//! (`streamingData.serverAbrStreamingUrl`) a Protocol Buffers message of the formats wanted and
//! what is held of each, and reading a framed answer of their pieces (UMP) back. Asked again
//! until every format has its last piece ([`fetch`]); a live broadcast's, until it ends or is
//! stopped ([`record_live`]), where its player names no HLS playlist.
//!
//! EDM's own reader and writer of the wire ([`wire`]), of the framing ([`ump`]) and of the few
//! messages it needs ([`messages`]): no crate. Each format's pieces are written to the file a
//! format with an address is written to (`name.f137.mp4`), so the join is the same.
//!
//! A stream that wants a proof-of-origin token is refused in words: EDM mints none (minting one
//! is a decision of its own).

pub mod context;
pub mod messages;
mod record;
mod session;
pub mod ump;
pub use edm_connector::wire;

pub use edm_connector::reading::{Framed, Pick, FRAMED as PROTOCOL};
pub(super) use edm_net::youtube::decoded;
pub use session::{fetch, record_live};

/// Said where the stream wants a proof-of-origin token.
pub const WANTS_TOKEN: &str =
    "YouTube asks this video's stream for a proof-of-origin token, which EDM does not make";

/// A format to fetch, and the file its pieces go to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// The format.
    pub pick: Pick,
    /// Where it is put whole.
    pub target: std::path::PathBuf,
    /// Its size, where the answer stated it.
    pub size: Option<u64>,
}

#[cfg(test)]
mod tests;
