// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a video is, for the card Download details shows over its qualities: its title, the
//! site, its length and a small picture of it (the maintainer's design, 2026-12-14). Read from
//! the same player data as the qualities, so it costs no request of its own but the picture's.

use serde_json::Value;

/// A video's card: what Download details shows once a link is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Preview {
    /// The video's title, as the site names it.
    pub title: String,
    /// The site it is on, such as "YouTube".
    pub site: String,
    /// Its length in seconds, where the site says.
    pub seconds: Option<u64>,
    /// The address of its picture, where the site names one.
    pub thumbnail: Option<String>,
    /// The picture itself (JPEG, PNG or WebP), once fetched.
    pub picture: Option<Vec<u8>>,
}

/// The width the card's picture is asked at: the smallest of the site's at least this wide,
/// which fills the card's 160 points on a 2x screen without a megabyte's download.
const PICTURE_WIDTH: u64 = 320;

/// The most of a picture read: a thumbnail is tens of kilobytes; more is not one.
const PICTURE_MOST: usize = 2 * 1024 * 1024;

/// How long the picture is waited for: the card is shown without it after that.
const PICTURE_WITHIN: std::time::Duration = std::time::Duration::from_secs(8);

/// The card in a YouTube player response (`ytInitialPlayerResponse`): None where it names no
/// title.
pub(crate) fn of_player(player: &Value) -> Option<Preview> {
    let details = player.get("videoDetails")?;
    let title = details.get("title")?.as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let seconds = details
        .get("lengthSeconds")
        .and_then(|s| {
            s.as_str()
                .and_then(|s| s.parse().ok())
                .or_else(|| s.as_u64())
        })
        .filter(|&s| s > 0);
    let thumbnail = details
        .pointer("/thumbnail/thumbnails")
        .and_then(Value::as_array)
        .and_then(|all| picture_of(all, "width", "url"));
    Some(Preview {
        title: title.to_string(),
        site: "YouTube".into(),
        seconds,
        thumbnail,
        picture: None,
    })
}

/// The card in a reader's JSON description of a page (`title`, `duration`, `thumbnails` or
/// `thumbnail`, `extractor_key`), as EDM's own reading writes it.
pub(crate) fn of_described(described: &str) -> Option<Preview> {
    let page: Value = serde_json::from_str(described).ok()?;
    let title = page.get("title")?.as_str()?.trim();
    if title.is_empty() {
        return None;
    }
    let seconds = page
        .get("duration")
        .and_then(Value::as_f64)
        .filter(|s| *s > 0.0)
        .map(|s| s.round() as u64);
    let thumbnail = page
        .get("thumbnails")
        .and_then(Value::as_array)
        .and_then(|all| picture_of(all, "width", "url"))
        .or_else(|| page.get("thumbnail")?.as_str().map(str::to_string));
    let site = page
        .get("extractor_key")
        .and_then(Value::as_str)
        .unwrap_or("YouTube")
        .to_string();
    Some(Preview {
        title: title.to_string(),
        site,
        seconds,
        thumbnail,
        picture: None,
    })
}

/// Of the pictures listed, the smallest at least [`PICTURE_WIDTH`] wide, else the widest.
fn picture_of(all: &[Value], width: &str, url: &str) -> Option<String> {
    let sized: Vec<(u64, &str)> = all
        .iter()
        .filter_map(|t| Some((t.get(width)?.as_u64()?, t.get(url)?.as_str()?)))
        .collect();
    sized
        .iter()
        .filter(|(w, _)| *w >= PICTURE_WIDTH)
        .min_by_key(|(w, _)| *w)
        .or_else(|| sized.iter().max_by_key(|(w, _)| *w))
        .map(|(_, u)| u.to_string())
}

/// Which picture format `bytes` are: "png", "jpeg", "webp" or "gif", by their first bytes;
/// None for anything else, which is not drawn.
pub fn picture_format(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xff, 0xd8, 0xff, ..] => Some("jpeg"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        _ => None,
    }
}

/// The card's picture fetched: its bytes where they are a picture of at most
/// [`PICTURE_MOST`], read within [`PICTURE_WITHIN`]; None on any failure (the card stands
/// without it).
pub async fn fetch_picture(url: &str, proxy: Option<&str>) -> Option<Vec<u8>> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return None;
    }
    let mut builder = crate::builder().timeout(PICTURE_WITHIN);
    if let Some(proxy) = crate::proxy::route_for(proxy, url) {
        builder = builder.proxy(reqwest::Proxy::all(proxy).ok()?);
    }
    let client = builder.build().ok()?;
    let mut answer = client.get(url).send().await.ok()?;
    if !answer.status().is_success() {
        return None;
    }
    if answer
        .content_length()
        .is_some_and(|n| n as usize > PICTURE_MOST)
    {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = answer.chunk().await.ok()? {
        bytes.extend_from_slice(&chunk);
        if bytes.len() > PICTURE_MOST {
            return None;
        }
    }
    picture_format(&bytes).map(|_| bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_players_card_names_its_title_length_and_a_fitting_picture() {
        let player = serde_json::json!({
            "videoDetails": {
                "title": "  Big Buck Bunny  ",
                "lengthSeconds": "222",
                "thumbnail": { "thumbnails": [
                    { "url": "https://i.ytimg.com/a.jpg", "width": 168 },
                    { "url": "https://i.ytimg.com/b.jpg", "width": 336 },
                    { "url": "https://i.ytimg.com/c.jpg", "width": 1280 }
                ]}
            }
        });
        let card = of_player(&player).unwrap();
        assert_eq!(card.title, "Big Buck Bunny");
        assert_eq!(card.site, "YouTube");
        assert_eq!(card.seconds, Some(222));
        assert_eq!(card.thumbnail.as_deref(), Some("https://i.ytimg.com/b.jpg"));
    }

    #[test]
    fn a_player_with_no_title_has_no_card_and_small_pictures_give_the_widest() {
        assert_eq!(of_player(&serde_json::json!({ "videoDetails": {} })), None);
        assert_eq!(of_player(&serde_json::json!({})), None);
        let player = serde_json::json!({
            "videoDetails": {
                "title": "Sintel",
                "lengthSeconds": "0",
                "thumbnail": { "thumbnails": [
                    { "url": "https://x/a.jpg", "width": 120 },
                    { "url": "https://x/b.jpg", "width": 196 }
                ]}
            }
        });
        let card = of_player(&player).unwrap();
        assert_eq!(card.seconds, None, "a length of 0 is not known");
        assert_eq!(card.thumbnail.as_deref(), Some("https://x/b.jpg"));
    }

    #[test]
    fn a_described_page_gives_its_card() {
        let card = of_described(
            r#"{"title":"Tears of Steel","duration":734.4,"thumbnail":"https://x/t.webp","extractor_key":"Vimeo"}"#,
        )
        .unwrap();
        assert_eq!(card.title, "Tears of Steel");
        assert_eq!(card.seconds, Some(734));
        assert_eq!(card.thumbnail.as_deref(), Some("https://x/t.webp"));
        assert_eq!(card.site, "Vimeo");
        assert_eq!(of_described("not json"), None);
    }

    #[test]
    fn a_picture_is_told_by_its_first_bytes() {
        assert_eq!(picture_format(&[0xff, 0xd8, 0xff, 0xe0]), Some("jpeg"));
        assert_eq!(picture_format(b"\x89PNG\r\n"), Some("png"));
        assert_eq!(picture_format(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(picture_format(b"<html>"), None);
        assert_eq!(picture_format(&[]), None);
    }
}
