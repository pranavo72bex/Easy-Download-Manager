// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What few rows of the queue have set, kept apart from [`Entry`](super::Entry).
//!
//! Most rows of a long list are finished and have none of it, yet each kept room for all of it.
//! Now rows with none share one empty block ([`none`]). A row's fields are still read and set as
//! `row.cookies`, and `queue.json` holds them beside the row's others, as before.

use std::ops::{Deref, DerefMut};
use std::sync::{Arc, LazyLock};

use serde::Deserialize;

use super::Entry;
use crate::checksum::Checksum;

/// The part of a row that few rows have set.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rare {
    /// A digest it is expected to have, if one was given.
    #[serde(default)]
    pub checksum: Option<Checksum>,
    /// What the finished file really is where its name says otherwise ("a Windows program"
    /// for a `.jpg` that is one); `None` where they agree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disguised: Option<String>,

    /// A person's note on the row: the Note column.
    #[serde(default)]
    pub description: String,
    /// Where to save this one, if not the download folder: the folder chosen
    /// in the "Download details" dialog. Overrides category sorting.
    #[serde(default)]
    pub save_dir: Option<String>,
    /// The name to save it under, if a person chose one over the server's.
    #[serde(default)]
    pub save_name: Option<String>,
    /// The title of the page the link was found on, to name a file whose own name says nothing.
    #[serde(default)]
    pub title_hint: Option<String>,
    /// The quality picked for this one in the browser's video panel, in
    /// `Quality::named`'s words; `None` is the setting's.
    #[serde(default)]
    pub quality: Option<String>,
    /// The address of a separate sound track for the picture at `url`, from a
    /// player that fetched them apart; both are fetched and joined.
    #[serde(default)]
    pub sound: Option<String>,
    /// Seconds after it finishes that its file goes to the Trash and the
    /// row with it ("Delete file after"); `None` keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_after: Option<u64>,
    /// The `Cookie` header the browser handed over with this download, for
    /// a site a person switched that on for; sent on every request of this
    /// row's, so a resume reaches the server signed in. Empty for none.
    #[serde(default)]
    pub cookies: String,
    /// The request headers the browser sent (a bearer token and the like),
    /// sent to this row's own server on every request, held like `cookies`
    /// (outside the journal, dropped with a one-off sign-in).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<(String, String)>,
    /// The finished file a recheck found changed on its server, kept until
    /// the new version is whole and then replaced by it. Fetched beside it
    /// rather than after deleting it: a server that fails halfway through
    /// the new version left a person with neither.
    #[serde(default)]
    pub replaces: Option<String>,
    /// This download's own speed limit in KB/s, beside the one every
    /// download shares; zero for none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub speed_limit: u64,
    /// The range slices picked for this download alone (Download details' Slices); zero is the
    /// setting's.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub slices: u64,
    /// Why a paused row stopped by itself: its disk filled, or its folder's
    /// drive went. Empty for any other pause. It goes on, from the parts it
    /// has, once there is room, or from another folder (`relocate`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stalled: String,
    /// A torrent's files, once its metadata is known, each with whether it
    /// is fetched (Properties). Shared: a row is copied each time it changes while a list read
    /// earlier still holds it, four times a second while it downloads, and a torrent's list of
    /// thousands of files was copied with it every time.
    #[serde(default, skip_serializing_if = "no_files")]
    pub torrent_files: Arc<Vec<crate::torrent::TorrentFile>>,
    /// What the download said of itself beside its state (`download::Update::Note`), in
    /// English; kept with the row once it finishes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub said: String,
    /// A torrent's magnet link: the one it was added from, or the one its `.torrent` makes
    /// (`download::Update::Magnet`), for Copy magnet link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub magnet: Option<String>,
    /// Trackers a person added to a torrent beside its own, announced to
    /// whenever it is added to the engine.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trackers: Vec<String>,
    /// The form this download is the answer to, sent again to fetch it. Held
    /// in memory only: a form can hold what a person typed.
    #[serde(skip)]
    pub post: Option<crate::cookies::Posted>,
    /// The connector that said which file this row's link is, and says so again at each start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connector: Option<String>,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// Whether a row lists no torrent files (`Entry::torrent_files`), left out of the queue file.
fn no_files(files: &Arc<Vec<crate::torrent::TorrentFile>>) -> bool {
    files.is_empty()
}

/// The one empty block, for every row with nothing of this set.
pub(super) fn none() -> Arc<Rare> {
    static NONE: LazyLock<Arc<Rare>> = LazyLock::new(Arc::default);
    NONE.clone()
}

/// Reads a row's part, sharing the empty one.
pub(super) fn shared<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Arc<Rare>, D::Error> {
    let read = Rare::deserialize(from)?;
    Ok(if read == Rare::default() {
        none()
    } else {
        Arc::new(read)
    })
}

/// Gives a row's own block back where setting its fields left nothing in it.
pub(super) fn share(row: &mut Entry) {
    if *row.rare == Rare::default() {
        row.rare = none();
    }
}

impl Deref for Entry {
    type Target = Rare;

    fn deref(&self) -> &Rare {
        &self.rare
    }
}

impl DerefMut for Entry {
    fn deref_mut(&mut self) -> &mut Rare {
        Arc::make_mut(&mut self.rare)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_with_nothing_rare_share_one_block_and_are_saved_as_before() {
        let plain: Entry = serde_json::from_value(serde_json::json!({
            "id": 1, "url": "https://example.com/a.bin", "filename": "a.bin",
            "state": {"kind": "paused"}, "progress": {"downloaded": 0, "speed": 0.0},
        }))
        .unwrap();
        let saved = serde_json::to_value(&plain).unwrap();
        // Beside the row's other fields, the empty ones as they always were.
        assert_eq!(saved["description"], "");
        assert!(saved["checksum"].is_null() && saved.get("checksum").is_some());
        assert!(saved.get("rare").is_none() && saved.get("magnet").is_none());

        let mut read: Entry = serde_json::from_value(saved).unwrap();
        assert!(Arc::ptr_eq(&read.rare, &none()));
        let other = read.clone();
        read.description = "kept".into();
        assert_eq!(other.description, "", "a change is the row's own");
        let back: Entry = serde_json::from_str(&serde_json::to_string(&read).unwrap()).unwrap();
        assert_eq!(back.description, "kept");

        read.description.clear();
        share(&mut read);
        assert!(Arc::ptr_eq(&read.rare, &none()));
    }
}
