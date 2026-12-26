// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The language a video's sound is wanted in, where a video offers it in several: a dub, or the
//! original of a video whose player marks a dub to play. Unset, a video's
//! own sound is taken, as before: YouTube's original (`youtube::set_dubs_aside`), HLS's default
//! rendition (`stream::audio_playlist`) and DASH's main one (`dash::choose`). Set, the first
//! track speaking that language is taken in each, a described one only where no plain one does,
//! and the video's own where none speaks it.

use std::sync::RwLock;

static WANTED: RwLock<Option<String>> = RwLock::new(None);

/// Puts the language in force for every video read from now on: a language tag (`es`,
/// `pt-BR`), as Options keeps it. Empty, or `original`, takes each video's own sound. Put in
/// force by [`crate::configure`].
#[doc(hidden)]
pub fn set_sound_language(tag: &str) {
    let tag = tag.trim();
    let wanted =
        (!tag.is_empty() && !tag.eq_ignore_ascii_case("original")).then(|| tag.replace('_', "-"));
    *WANTED.write().unwrap_or_else(|held| held.into_inner()) = wanted;
}

/// The language in force; `None` for each video's own sound.
pub fn wanted() -> Option<String> {
    WANTED
        .read()
        .unwrap_or_else(|held| held.into_inner())
        .clone()
}

pub use edm_media::asked::speaks;
