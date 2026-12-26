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

use crate::connectors::rpc::{Hidden, Resolve, Resolved, TRY_LATER};
use crate::connectors::{self, Trouble, READS_PAGES};
use crate::cookies::SignIn;
use crate::download::Options;
use crate::youtube::Playlist;
use crate::{Error, Quality};
use serde_json::{json, Map};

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
    /// What the page of the video `url` names says of it, as it came: what lists its qualities
    /// fastest.
    fn player<'a>(
        &'a self,
        url: &'a str,
        proxy: Option<&'a str>,
        sign_in: Option<&'a SignIn>,
    ) -> Boxed<'a, Result<String, Error>>;
    /// The page read for the list of what it offers, not for a download.
    fn read_for_list<'a>(
        &'a self,
        url: &'a str,
        proxy: Option<&'a str>,
        sign_in: Option<&'a SignIn>,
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
        url: &'a str,
        proxy: Option<&'a str>,
        sign_in: Option<&'a SignIn>,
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
    fn player<'a>(
        &'a self,
        url: &'a str,
        proxy: Option<&'a str>,
        sign_in: Option<&'a SignIn>,
    ) -> Boxed<'a, Result<String, Error>> {
        Box::pin(async move {
            let mut ask = plain(url, crate::proxy::route_for(proxy, url), sign_in);
            set(&mut ask, "player_only", true);
            asked(ask).await
        })
    }
    fn read_for_list<'a>(
        &'a self,
        url: &'a str,
        proxy: Option<&'a str>,
        sign_in: Option<&'a SignIn>,
        staging: &'a Path,
    ) -> Boxed<'a, Result<String, Error>> {
        Box::pin(async move {
            let proxy = crate::proxy::route_for(proxy, url);
            let proxy = proxy.as_deref();
            read(proxy, url, Quality::Best, None, false, sign_in, staging).await
        })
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
        url: &'a str,
        proxy: Option<&'a str>,
        sign_in: Option<&'a SignIn>,
    ) -> Boxed<'a, Result<Playlist, Error>> {
        Box::pin(async move {
            let proxy = crate::proxy::route_for(proxy, url);
            read_playlist(proxy.as_deref(), url, sign_in).await
        })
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
    let mut ask = plain(url, options.proxy_for(url), options.sign_in.as_ref());
    ask.quality = Some(worded(
        options.quality,
        options.container.as_deref(),
        options.frame_rate,
        options.format,
        options.caption.as_ref(),
    ));
    set(&mut ask, "staging", staging.to_string_lossy());
    set(&mut ask, "without_numbered", without_numbered);
    asked(ask).await
}

/// `url` asked for with nothing said but what Options has: the sound's language, and H.264.
fn plain(url: &str, proxy: Option<String>, sign_in: Option<&SignIn>) -> Resolve {
    // Those of where YouTube is asked: `url` may be a short link on another host.
    let asked_at = format!("{}/", crate::youtube::origin());
    let mut ask = Resolve {
        url: url.into(),
        settings: Hidden(Map::new()),
        quality: None,
        cookies: crate::cookies::header_with(sign_in, &asked_at).map(Hidden),
        page: false,
    };
    // None is said too: the connector then goes out as this address does, not as it was told first.
    set(&mut ask, "proxy", proxy);
    set(&mut ask, "language", crate::sound_language::wanted());
    set(&mut ask, "prefer_h264", crate::prefer_h264::wanted());
    ask
}

fn set(ask: &mut Resolve, key: &str, value: impl serde::Serialize) {
    ask.settings.0.insert(key.into(), json!(value));
}

/// The one word for all of these, as a list's line has it and [`Quality`] reads it back.
fn worded(
    quality: Quality,
    container: Option<&str>,
    frame_rate: Option<u32>,
    format: Option<u64>,
    caption: Option<&(String, bool)>,
) -> String {
    if let Some((language, recognised)) = caption {
        return format!(
            "caption/{language}{}",
            if *recognised { "/asr" } else { "" }
        );
    }
    let container = container.unwrap_or_default();
    let rate = frame_rate.map(|r| r.to_string()).unwrap_or_default();
    let format = format.map(|f| format!("/f{f}")).unwrap_or_default();
    format!("{}/{container}/{rate}{format}", quality.word())
}

/// What the connector for video pages reads for `ask`.
async fn asked(ask: Resolve) -> Result<String, Error> {
    match connectors::ask(READS_PAGES, ask).await {
        Ok(Resolved::Reading(text)) => Ok(text),
        Ok(_) => {
            let why = "it is no reading";
            Err(Error::Internal(format!(
                "EDM's own reading of the page could not be read ({why})"
            )))
        }
        Err((why, name)) => Err(as_error(&why, &name)),
    }
}

/// What went wrong in the connector, as the failure the engine acts on: tried again, or its row
/// asked about, by its kind.
pub(crate) fn as_error(why: &Trouble, name: &str) -> Error {
    let words = why.words(name);
    let refused = words
        .strip_prefix("the server answered ")
        .and_then(|rest| rest.split_once(" for "))
        .and_then(|(status, rest)| Some((status.split(' ').next()?.parse().ok()?, rest)));
    if let Some((status, rest)) = refused {
        let (url, body) = rest.split_once(" — ").unwrap_or((rest, ""));
        return Error::Refused {
            status,
            url: url.into(),
            body: body.into(),
            retry_after: None,
        };
    }
    match why {
        Trouble::Said(fault) if fault.code == TRY_LATER => {
            Error::Connection(words.trim_start_matches("network: ").into())
        }
        Trouble::Ended | Trouble::Silent => Error::Connection(words),
        _ => Error::Internal(words),
    }
}

/// A YouTube watch page read through `proxy`, as `videopage::download_page` wants a reading:
/// the JSON a reader of the page prints for it, chosen at `quality`.
pub async fn read(
    proxy: Option<&str>,
    url: &str,
    quality: Quality,
    container: Option<&str>,
    mp4_only: bool,
    sign_in: Option<&SignIn>,
    staging: &Path,
) -> Result<String, Error> {
    read_at(
        proxy, url, quality, container, None, None, mp4_only, None, sign_in, staging,
    )
    .await
}

/// [`read`], at the frame rate a list line named (`Options::frame_rate`), or the caption
/// track it named (`Options::caption`).
#[allow(clippy::too_many_arguments)]
pub async fn read_at(
    proxy: Option<&str>,
    url: &str,
    quality: Quality,
    container: Option<&str>,
    frame_rate: Option<u32>,
    caption: Option<(String, bool)>,
    mp4_only: bool,
    codec: Option<&str>,
    sign_in: Option<&SignIn>,
    staging: &Path,
) -> Result<String, Error> {
    let mut ask = plain(url, proxy.map(str::to_owned), sign_in);
    let caption = caption.as_ref();
    ask.quality = Some(worded(quality, container, frame_rate, None, caption));
    set(&mut ask, "staging", staging.to_string_lossy());
    set(&mut ask, "mp4_only", mp4_only);
    set(&mut ask, "codec", codec);
    asked(ask).await
}

/// The videos the playlist or channel at `url` lists, read through `proxy`.
pub async fn read_playlist(
    proxy: Option<&str>,
    url: &str,
    sign_in: Option<&SignIn>,
) -> Result<Playlist, Error> {
    if !crate::youtube::is_list(url) {
        return Err(Error::Internal("not a YouTube playlist address".into()));
    }
    let text = asked(plain(url, proxy.map(str::to_owned), sign_in)).await?;
    serde_json::from_str(&text).map_err(|why| {
        Error::Internal(format!(
            "EDM's own reading of the page could not be read ({why})"
        ))
    })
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

#[cfg(test)]
mod tests;
