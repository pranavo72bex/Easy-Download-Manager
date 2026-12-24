// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What the connector that reads video pages says of one: the framed stream a video is served by,
//! and a list of videos.

use serde::{Deserialize, Serialize};

/// The protocol a reading names a framed format by.
pub const FRAMED: &str = "dm_framed";

/// The framed stream of one video, as the player's answer names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Framed {
    /// Where every request is posted, its `n` value answered.
    pub url: String,
    /// The player's `videoPlaybackUstreamerConfig`, as it gave it (base64).
    pub config: String,
    /// The number of the client the player was asked as (`X-Youtube-Client-Name`).
    pub client_name: u32,
    /// Its version.
    pub client_version: String,
    /// The User-Agent it was asked with.
    pub agent: String,
}

/// One format of a framed stream, as the requests name it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pick {
    /// Its format number.
    pub itag: u32,
    /// Its last-modified time (`lastModified`), where the answer gave one.
    #[serde(default)]
    pub lmt: Option<u64>,
    /// Its `xtags`, as the answer wrote them.
    #[serde(default)]
    pub xtags: Option<String>,
    /// A picture, not a sound.
    #[serde(default)]
    pub video: bool,
    /// A picture's height.
    #[serde(default)]
    pub height: u32,
}

/// A client a video's player is asked as: the reader's own, or one the served rules name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerClient {
    /// Its `clientName`.
    pub name: String,
    /// Its `clientVersion`.
    pub version: String,
    /// Its number (`X-Youtube-Client-Name`).
    pub id: String,
    /// The User-Agent it is asked with.
    pub agent: String,
    /// Further fields of its `context.client`.
    pub context: Vec<(String, String)>,
}

/// What the served rules say of how YouTube is asked, for the reader to go by before its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Served {
    /// The clients a video's player is asked as, in their order, before the reader's own.
    pub clients: Vec<PlayerClient>,
    /// The User-Agent its pages are asked with. Empty: the reader's own.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub page_agent: String,
    /// The web client's version where a page names none. Empty: the reader's own.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub web_version: String,
}

/// One video of a playlist, as its page lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistEntry {
    /// The video's id.
    pub id: String,
    /// The video's title.
    pub title: String,
    /// How long it plays, where the list says.
    pub seconds: Option<u64>,
    /// Its own page, for another site's playlist; a YouTube video's is made
    /// from its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
}

impl PlaylistEntry {
    /// The video's page: its own, or YouTube's watch address.
    pub fn url(&self) -> String {
        match &self.page {
            Some(page) => page.clone(),
            None => format!("https://www.youtube.com/watch?v={}", self.id),
        }
    }
}

/// A playlist as its page lists it: its title and its videos, in order.
/// `cut_short` says the list went on past what was read (a thousand
/// videos, or a continuation YouTube would not answer).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Playlist {
    /// The playlist's id.
    pub id: String,
    /// The playlist's title.
    pub title: String,
    /// Its videos, in the playlist's order.
    pub entries: Vec<PlaylistEntry>,
    /// Whether the list went on past what was read.
    pub cut_short: bool,
}
