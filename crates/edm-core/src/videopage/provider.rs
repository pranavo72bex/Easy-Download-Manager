// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A site EDM reads video from by itself: what a page address is, and how its streams and
//! playlists are read. Every caller asks here, not a site's module, so a second site is one more
//! entry in [`PROVIDERS`]; what belongs to one site alone (YouTube's player clients, its framed
//! sessions) stays inside its module.

use std::future::Future;
use std::path::Path;
use std::pin::Pin;

use crate::download::Options;
pub(super) use crate::youtube::{codec_word, is_hdr_transfer};
use crate::youtube::{read_asked, Ask, Playlist};
use crate::{Error, Quality};

/// A boxed future, so a provider can be held as `&dyn Provider`.
pub type Boxed<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// One site's way of reading a video page or a playlist.
pub trait Provider: Sync {
    /// Whether `url` is a page of this site that holds a video.
    fn matches(&self, url: &str) -> bool;
    /// Whether `url` is a page of this site that lists videos.
    fn is_list(&self, url: &str) -> bool;
    /// Whether `url` is this site's own playlist of a live stream, which the engine's live HLS
    /// recording reads.
    fn is_live_playlist(&self, url: &str) -> bool;
    /// The playlist address a video address names beside the video (`?v=…&list=…`): `None` for
    /// a list's own address, a video alone, and lists that cannot be read.
    fn list_beside(&self, url: &str) -> Option<String>;
    /// The address of the page that plays the video `url` names, where `url` is an embed or another
    /// form of it.
    fn video_address(&self, url: &str) -> Option<String>;
    /// The page of the video `url` names, as it came: what lists its qualities fastest.
    fn page<'a>(
        &'a self,
        client: &'a reqwest::Client,
        url: &'a str,
        sign_in: Option<&'a crate::cookies::SignIn>,
    ) -> Boxed<'a, Result<String, Error>>;
    /// The page read for the list of what it offers, not for a download.
    fn read_for_list<'a>(
        &'a self,
        client: &'a reqwest::Client,
        url: &'a str,
        sign_in: Option<&'a crate::cookies::SignIn>,
        staging: &'a Path,
    ) -> Boxed<'a, Result<String, Error>>;
    /// The page read for `options`: the formats it serves, as the text of a reading.
    fn read<'a>(
        &'a self,
        url: &'a str,
        options: &'a Options,
        staging: &'a Path,
        without_numbered: bool,
    ) -> Boxed<'a, Result<String, Error>>;
    /// The videos `url` lists.
    fn playlist<'a>(
        &'a self,
        client: &'a reqwest::Client,
        url: &'a str,
        sign_in: Option<&'a crate::cookies::SignIn>,
    ) -> Boxed<'a, Result<Playlist, Error>>;
}

struct YouTube;

impl Provider for YouTube {
    fn matches(&self, url: &str) -> bool {
        crate::youtube::video_id(url).is_some()
    }
    fn is_list(&self, url: &str) -> bool {
        crate::youtube::is_list(url)
    }
    fn is_live_playlist(&self, url: &str) -> bool {
        crate::youtube::playlist_address(url)
    }
    fn list_beside(&self, url: &str) -> Option<String> {
        crate::youtube::list_beside_video(url)
    }
    fn video_address(&self, url: &str) -> Option<String> {
        crate::youtube::video_id(url).map(|id| format!("https://www.youtube.com/watch?v={id}"))
    }
    fn page<'a>(
        &'a self,
        client: &'a reqwest::Client,
        url: &'a str,
        sign_in: Option<&'a crate::cookies::SignIn>,
    ) -> Boxed<'a, Result<String, Error>> {
        Box::pin(crate::youtube::watch_page_of(client, url, sign_in))
    }
    fn read_for_list<'a>(
        &'a self,
        client: &'a reqwest::Client,
        url: &'a str,
        sign_in: Option<&'a crate::cookies::SignIn>,
        staging: &'a Path,
    ) -> Boxed<'a, Result<String, Error>> {
        let best = Quality::Best;
        Box::pin(read(client, url, best, None, false, sign_in, staging))
    }
    fn read<'a>(
        &'a self,
        url: &'a str,
        options: &'a Options,
        staging: &'a Path,
        without_numbered: bool,
    ) -> Boxed<'a, Result<String, Error>> {
        if without_numbered {
            Box::pin(read_for_without_numbered(url, options, staging))
        } else {
            Box::pin(read_for(url, options, staging))
        }
    }
    fn playlist<'a>(
        &'a self,
        client: &'a reqwest::Client,
        url: &'a str,
        sign_in: Option<&'a crate::cookies::SignIn>,
    ) -> Boxed<'a, Result<Playlist, Error>> {
        Box::pin(crate::youtube::read_playlist(client, url, sign_in))
    }
}

/// [`read_for`] with the formats served only as numbered pieces left out: what a download falls
/// back to where their first piece does not say how many follow, or none of them could be fetched.
/// Those served only by the framed stream are left out too, for a download whose framed stream
/// failed.
pub async fn read_for_without_numbered(
    url: &str,
    options: &Options,
    staging: &Path,
) -> Result<String, Error> {
    read_with(url, options, staging, true).await
}

/// [`read`] for a download's options: through the proxy they name, at the
/// quality and in the container they ask, with the session they carry.
pub async fn read_for(url: &str, options: &Options, staging: &Path) -> Result<String, Error> {
    read_with(url, options, staging, false).await
}

async fn read_with(
    url: &str,
    options: &Options,
    staging: &Path,
    without_numbered: bool,
) -> Result<String, Error> {
    // Through the proxy named, a client of its own; else the program's shared one, not a new one
    // for every video read.
    let client = match options.proxy_for(url) {
        Some(proxy) => crate::builder()
            .proxy(reqwest::Proxy::all(proxy)?)
            .build()?,
        None => crate::client(),
    };
    let language = crate::sound_language::wanted();
    let caption = options.caption.as_ref();
    let ask = Ask {
        container: options.container.as_deref(),
        frame_rate: options.frame_rate,
        format: options.format,
        caption: caption.map(|(language, asr)| (language.as_str(), *asr)),
        without_numbered,
        language: language.as_deref(),
        sign_in: options.sign_in.as_ref(),
        ..plain(url, options.quality, staging)
    };
    read_asked(&client, &ask).await
}

/// `url` asked for at `quality` and nothing else said, H.264 as Options has it.
fn plain<'a>(url: &'a str, quality: Quality, staging: &'a Path) -> Ask<'a> {
    Ask {
        url,
        quality,
        container: None,
        frame_rate: None,
        format: None,
        caption: None,
        without_numbered: false,
        mp4_only: false,
        codec: None,
        language: None,
        prefer_h264: crate::prefer_h264::wanted(),
        sign_in: None,
        staging,
    }
}

/// A YouTube watch page read, as `videopage::download_page` wants a reading:
/// the JSON a reader of the page prints for it, chosen at `quality`.
pub async fn read(
    client: &reqwest::Client,
    url: &str,
    quality: Quality,
    container: Option<&str>,
    mp4_only: bool,
    sign_in: Option<&crate::cookies::SignIn>,
    staging: &Path,
) -> Result<String, Error> {
    read_at(
        client, url, quality, container, None, None, mp4_only, None, sign_in, staging,
    )
    .await
}

/// [`read`], at the frame rate a list line named (`Options::frame_rate`), or the caption
/// track it named (`Options::caption`).
#[allow(clippy::too_many_arguments)]
pub async fn read_at(
    client: &reqwest::Client,
    url: &str,
    quality: Quality,
    container: Option<&str>,
    frame_rate: Option<u32>,
    caption: Option<(String, bool)>,
    mp4_only: bool,
    codec: Option<&str>,
    sign_in: Option<&crate::cookies::SignIn>,
    staging: &Path,
) -> Result<String, Error> {
    let language = crate::sound_language::wanted();
    let caption = caption.as_ref();
    let ask = Ask {
        container,
        frame_rate,
        caption: caption.map(|(language, asr)| (language.as_str(), *asr)),
        mp4_only,
        codec,
        language: language.as_deref(),
        sign_in,
        ..plain(url, quality, staging)
    };
    read_asked(client, &ask).await
}

/// The sites, in the order they are asked.
static PROVIDERS: [&dyn Provider; 1] = [&YouTube];

/// The site whose video page `url` is, if any.
pub fn for_page(url: &str) -> Option<&'static dyn Provider> {
    PROVIDERS.iter().copied().find(|p| p.matches(url))
}

/// The site whose playlist `url` is, if any.
pub fn for_list(url: &str) -> Option<&'static dyn Provider> {
    PROVIDERS.iter().copied().find(|p| p.is_list(url))
}

/// Whether `url` is a video page of a site EDM reads itself.
pub fn is_page(url: &str) -> bool {
    for_page(url).is_some()
}

/// Whether `url` is a playlist page of a site EDM reads itself.
pub fn is_list(url: &str) -> bool {
    for_list(url).is_some()
}

/// The playlist a video address names beside the video, where its site has one.
pub fn list_beside(url: &str) -> Option<String> {
    PROVIDERS.iter().find_map(|p| p.list_beside(url))
}

/// Whether `url` is a site's own live playlist.
pub fn is_live_playlist(url: &str) -> bool {
    PROVIDERS.iter().any(|p| p.is_live_playlist(url))
}
