// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! YouTube's addresses, told apart without asking it: a video's, a playlist's, a channel's, and
//! where YouTube is. Here because the core and the video connector both read them, and neither
//! may use the other for long.

/// The video's id in a watch, short, shorts, embed or live address, on YouTube, its
/// no-cookie host or YouTube Music.
pub fn video_id(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let host = host.strip_prefix("m.").unwrap_or(host);
    let host = host.strip_prefix("music.").unwrap_or(host);
    let id = match host {
        "youtu.be" => parsed.path().trim_start_matches('/').to_string(),
        "youtube.com" | "youtube-nocookie.com" => {
            if parsed.path() == "/watch" {
                parsed
                    .query_pairs()
                    .find(|(k, _)| k == "v")
                    .map(|(_, v)| v.into_owned())?
            } else {
                let mut parts = parsed.path().trim_start_matches('/').split('/');
                match (parts.next(), parts.next()) {
                    (Some("shorts" | "embed" | "live" | "v"), Some(id)) => id.to_string(),
                    _ => return None,
                }
            }
        }
        _ => return None,
    };
    let id: String = id.chars().take_while(|c| *c != '&' && *c != '?').collect();
    (id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
    .then_some(id)
}

/// YouTube's host in `url`, without `www.`, `m.` or `music.`: `youtube.com` for any of them.
fn youtube_host(parsed: &url::Url) -> Option<String> {
    let host = parsed.host_str()?.to_ascii_lowercase();
    let host = ["www.", "m.", "music."]
        .iter()
        .find_map(|p| host.strip_prefix(p))
        .unwrap_or(&host)
        .to_string();
    (host == "youtube.com").then_some(host)
}

/// A playlist's id in a playlist address (`/playlist?list=…`, on YouTube or YouTube Music). A
/// watch address with a list beside its video is that video's: `None`.
pub fn playlist_id(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    youtube_host(&parsed)?;
    if parsed.path() != "/playlist" {
        return None;
    }
    parsed
        .query_pairs()
        .find(|(k, _)| k == "list")
        .map(|(_, v)| v.into_owned())
        .filter(|id| {
            !id.is_empty()
                && id.len() <= 64
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
}

/// The playlist's own address where `url` is a video watched in a playlist (a watch, short or
/// `youtu.be` address with `list=` beside its video), for Add URL to offer the whole list
///. `None` for a playlist's own address, a video alone, and the lists EDM cannot
/// read as a playlist: a mix (`RD…`, made for the one who watches), Watch later (`WL`) and
/// Liked videos (`LL`), which need the person's sign-in.
pub fn list_beside_video(url: &str) -> Option<String> {
    video_id(url)?;
    let parsed = url::Url::parse(url.trim()).ok()?;
    let list = parsed
        .query_pairs()
        .find(|(k, _)| k == "list")
        .map(|(_, v)| v.into_owned())?;
    let readable = !list.starts_with("RD") && list != "WL" && list != "LL";
    let address = format!("https://www.youtube.com/playlist?list={list}");
    (readable && playlist_id(&address).is_some()).then_some(address)
}

/// A channel in a channel's address: its id where the address names it (`/channel/UC…`), else
/// the path of its page (`/@name`, `/c/name`, `/user/name`), with any tab after it (`/videos`,
/// `/shorts`, `/streams`, `/featured`). Each is read as the channel's uploads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Channel {
    /// The channel's id, `UC` and 22 more.
    Id(String),
    /// The channel page's path, to read its id from.
    Page(String),
}

/// The channel `url` is the page of, or one of its tabs; `None` for any other address.
pub fn channel_of(url: &str) -> Option<Channel> {
    const TABS: [&str; 6] = [
        "videos", "shorts", "streams", "featured", "live", "podcasts",
    ];
    let parsed = url::Url::parse(url.trim()).ok()?;
    youtube_host(&parsed)?;
    let parts: Vec<&str> = parsed.path_segments()?.filter(|p| !p.is_empty()).collect();
    let plain = |p: &str| {
        !p.is_empty()
            && p.len() <= 100
            && p.chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '%'))
    };
    // The channel's own parts, then at most one of its tabs.
    let (own, tab) = match parts.as_slice() {
        [first, ..] if first.starts_with('@') => parts.split_at(1),
        ["channel" | "c" | "user", ..] if parts.len() >= 2 => parts.split_at(2),
        _ => return None,
    };
    if tab.len() > 1 || tab.first().is_some_and(|t| !TABS.contains(t)) {
        return None;
    }
    match own {
        [handle] => {
            let name = handle.strip_prefix('@')?;
            plain(name).then(|| Channel::Page(format!("/@{name}")))
        }
        ["channel", id] => (id.len() == 24 && id.starts_with("UC") && plain(id))
            .then(|| Channel::Id((*id).to_string())),
        [kind, name] => plain(name).then(|| Channel::Page(format!("/{kind}/{name}"))),
        _ => None,
    }
}

/// Whether `url` is a list of videos EDM reads itself: a playlist, or a channel's uploads.
pub fn is_list(url: &str) -> bool {
    playlist_id(url).is_some() || channel_of(url).is_some()
}

/// Where YouTube is: its own host, or a test's stand-in.
pub fn origin() -> String {
    crate::env::get("EDM_YOUTUBE_HOST")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "https://www.youtube.com".to_string())
}

/// Whether `address` is one a live stream or one just ended is played from: an `https` one, or
/// one on the stand-in a test names for YouTube (`EDM_YOUTUBE_HOST`), which is plain HTTP.
pub fn playlist_address(address: &str) -> bool {
    address.starts_with("https://") || address.starts_with(&format!("{}/", origin()))
}

/// `text` as base64, URL-safe or not, padded or not.
pub fn decoded(text: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    let trimmed = text.trim().trim_end_matches('=');
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(trimmed)
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(trimmed))
        .ok()
}
