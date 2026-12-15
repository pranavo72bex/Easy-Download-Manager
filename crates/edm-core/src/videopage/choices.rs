// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The qualities a page offers, for the "Download video" panel's list.

use super::*;

/// One choice the "Download video" panel offers:
/// a quality and the size it comes to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Choice {
    /// What the list says, such as "MP4 1280×720" or "M4A audio".
    pub label: String,
    /// The quality to download it at, in `Quality::named`'s words.
    pub quality: String,
    /// Bytes, where the reader knows or estimates them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// The choices in a reader's JSON description of a page: one per picture
/// height, tallest first, each with the biggest file at that height (and the
/// sound it would be joined with), then the best sound alone. A height with
/// pictures above 30 frames a second and at or below it has a line for each,
/// the faster first, as reference A lists "720p HD 60 fps" and "720p HD". Nothing it
/// cannot read is listed; garbage gives an empty list, not an error.
pub fn choices(described: &str) -> Vec<Choice> {
    let Ok(page) = serde_json::from_str::<serde_json::Value>(described) else {
        return Vec::new();
    };
    let formats = page
        .get("formats")
        .and_then(|f| f.as_array())
        .cloned()
        .unwrap_or_default();
    // The sound on its own that a picture-only format is joined with: M4A
    // first, as MP4 is what the list offers first, then the best of the rest.
    let audio = formats
        .iter()
        .filter(|f| has(f, "acodec") && !has(f, "vcodec"))
        .max_by_key(|f| {
            (
                is(f, "m4a"),
                f.get("abr").and_then(|v| v.as_f64()).unwrap_or(0.0) as u64,
            )
        });
    let audio_size = audio.and_then(size_of);

    // Height, faster than 30 frames a second, label, container, size, frame rate, format number.
    let mut by_height: Vec<Slot> = Vec::new();
    for f in &formats {
        let Some(height) = f.get("height").and_then(|v| v.as_u64()).map(|h| h as u32) else {
            continue;
        };
        // A picture where it has a height, unless the reading says it has none:
        // an HLS master's renditions list no codecs, and come as
        // `vcodec: null`, which left a stream with no list.
        let no_picture = f.get("vcodec").and_then(|v| v.as_str()) == Some("none");
        if height == 0 || no_picture {
            continue;
        }
        let width = f.get("width").and_then(|v| v.as_u64()).unwrap_or(0);
        let ext = f.get("ext").and_then(|v| v.as_str()).unwrap_or("video");
        let label = if width > 0 {
            format!("{} {width}×{height}", ext.to_ascii_uppercase())
        } else {
            format!("{} {height}p", ext.to_ascii_uppercase())
        };
        // A picture alone is joined with the sound, so its size counts both.
        let size = match (size_of(f), has(f, "acodec")) {
            (Some(s), true) => Some(s),
            (Some(s), false) => Some(s + audio_size.unwrap_or(0)),
            (None, _) => None,
        };
        let ext = ext.to_ascii_lowercase();
        // A reader's `vcodec` ("avc1.640028") and `dynamic_range` ("HDR10", "HLG", "SDR").
        let look = Look {
            codec: f
                .get("vcodec")
                .and_then(|v| v.as_str())
                .and_then(crate::youtube::codec_word),
            hdr: f
                .get("dynamic_range")
                .and_then(|v| v.as_str())
                .is_some_and(|r| {
                    r.to_ascii_uppercase().contains("HDR") || r.eq_ignore_ascii_case("HLG")
                }),
        };
        let fps = f.get("fps").and_then(|v| v.as_f64()).unwrap_or(0.0).round() as u64;
        let fast = fps > 30;
        // YouTube's format numbers: another reader's names ("hls-720") are not carried.
        let itag = f
            .get("format_id")
            .and_then(|v| v.as_str())
            .and_then(|id| id.parse::<u64>().ok());
        // MP4 at a height wherever there is one; another container only where MP4 has nothing that tall.
        let rank = |ext: &str, size: Option<u64>| (ext == "mp4", size);
        match by_height
            .iter_mut()
            .find(|slot| slot.0 == height && slot.1 == fast)
        {
            Some(slot) if rank(&ext, size) > rank(&slot.3, slot.4) => {
                *slot = (height, fast, label, ext, size, fps, itag, look)
            }
            Some(_) => {}
            None => by_height.push((height, fast, label, ext, size, fps, itag, look)),
        }
    }
    by_height.sort_by_key(|slot| (std::cmp::Reverse(slot.0), std::cmp::Reverse(slot.1)));
    let twice: Vec<u32> = by_height
        .iter()
        .filter(|slot| slot.1)
        .map(|slot| slot.0)
        .filter(|h| by_height.iter().any(|slot| slot.0 == *h && !slot.1))
        .collect();
    let mut list: Vec<Choice> = by_height
        .into_iter()
        .map(|slot| choice_of(slot, &twice))
        .collect();
    if let Some(audio) = audio {
        audio_choices(&formats, audio, audio_size, &mut list);
    }
    list
}

/// The line a height's best picture is listed as, `twice` being the heights listed at both
/// frame rates.
pub(super) fn choice_of(slot: Slot, twice: &[u32]) -> Choice {
    let (height, fast, label, ext, size, fps, itag, look) = slot;
    // The quality word is the picture's shorter side, which is what
    // the chooser and the selector measure: a portrait video's
    // width (720 for 720x1280).
    let side = label
        .rsplit(' ')
        .next()
        .and_then(|wh| wh.split_once('×'))
        .and_then(|(w, _)| w.parse::<u32>().ok())
        .filter(|w| *w > 0 && *w < height)
        .unwrap_or(height);
    // A height listed twice says which of its frame rates each line is.
    let (label, quality) = if fast {
        (
            format!(
                "{} {fps} fps{}",
                shown_label(&label, &ext, height),
                look.words()
            ),
            format!("{side}/{ext}/{fps}"),
        )
    } else if twice.contains(&height) {
        (
            format!("{}{}", shown_label(&label, &ext, height), look.words()),
            format!("{side}/{ext}/30"),
        )
    } else {
        (
            format!("{}{}", shown_label(&label, &ext, height), look.words()),
            format!("{side}/{ext}"),
        )
    };
    Choice {
        label,
        quality: with_format(quality, itag),
        size,
    }
}

/// The sound's own lines, after the pictures': the best sound alone, and the WebM one beside an
/// M4A.
fn audio_choices(
    formats: &[serde_json::Value],
    audio: &serde_json::Value,
    audio_size: Option<u64>,
    list: &mut Vec<Choice>,
) {
    let ext = audio.get("ext").and_then(|v| v.as_str()).unwrap_or("audio");
    list.push(Choice {
        label: format!("{} audio", ext.to_ascii_uppercase()),
        quality: format!("audio/{}", ext.to_ascii_lowercase()),
        size: audio_size,
    });
    // Where the video's sound comes in M4A and in WebM (Opus), the WebM sound is a line too,
    // saved as it comes and tagged as the M4A is (gaps row W20); `audio/webm` is the
    // engine's own word for it.
    if is(audio, "m4a") {
        let webm = formats
            .iter()
            .filter(|f| has(f, "acodec") && !has(f, "vcodec") && is(f, "webm"))
            .max_by_key(|f| f.get("abr").and_then(|v| v.as_f64()).unwrap_or(0.0) as u64);
        if let Some(webm) = webm {
            list.push(Choice {
                label: "WEBM audio".into(),
                quality: "audio/webm".into(),
                size: size_of(webm),
            });
        }
    }
}

/// A format's size in bytes, exact or approximate.
fn size_of(f: &serde_json::Value) -> Option<u64> {
    f.get("filesize")
        .and_then(|v| v.as_u64())
        .or_else(|| f.get("filesize_approx").and_then(|v| v.as_u64()))
}

/// Whether the format has a codec under `key`.
fn has(f: &serde_json::Value, key: &str) -> bool {
    f.get(key)
        .and_then(|v| v.as_str())
        .is_some_and(|c| c != "none")
}

/// Whether the format's container is `ext`.
fn is(f: &serde_json::Value, ext: &str) -> bool {
    f.get("ext").and_then(|v| v.as_str()) == Some(ext)
}

/// What a picture line says of the picture beyond its size: its codec's
/// word and whether its colour is HDR, said after the line as " · H.264", " · AV1 HDR" or " · HDR".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Look {
    pub codec: Option<&'static str>,
    pub hdr: bool,
}

impl Look {
    /// The picture's codec word and "HDR" from a player's format entry
    /// (`mimeType`'s `codecs=` and `colorInfo.transferCharacteristics`).
    pub(super) fn of_player_format(f: &serde_json::Value) -> Look {
        let codec = f
            .get("mimeType")
            .and_then(|v| v.as_str())
            .and_then(|mime| mime.split_once("codecs="))
            .map(|(_, c)| c.trim_matches(|ch| ch == '"' || ch == '\'' || ch == ' '))
            .and_then(crate::youtube::codec_word);
        let hdr = f
            .pointer("/colorInfo/transferCharacteristics")
            .and_then(|v| v.as_str())
            .is_some_and(crate::youtube::is_hdr_transfer);
        Look { codec, hdr }
    }

    /// The words after a line's container and frame rate, with their separator; empty where
    /// nothing is known.
    pub(super) fn words(self) -> String {
        match (self.codec, self.hdr) {
            (Some(codec), true) => format!(" · {codec} HDR"),
            (Some(codec), false) => format!(" · {codec}"),
            (None, true) => " · HDR".to_string(),
            (None, false) => String::new(),
        }
    }
}

/// One picture line while a list is built: height, faster than 30 frames a second, label,
/// container, size, frame rate, format number and its look.
pub(super) type Slot = (
    u32,
    bool,
    String,
    String,
    Option<u64>,
    u64,
    Option<u64>,
    Look,
);

/// A picture line's quality word with the format number of the picture it was listed from
/// ("1080/mp4/f137"), so the download takes that very picture where its own reading has it
/// (`Quality::format_of`, gaps row Y9).
pub(super) fn with_format(word: String, itag: Option<u64>) -> String {
    match itag {
        Some(itag) => format!("{word}/f{itag}"),
        None => word,
    }
}

/// A picture's line as a person reads it: its class ("4K", "1080p") and
/// its container, from the "EXT WxH" (or "EXT Hp") the list is built with.
pub(crate) fn shown_label(built: &str, ext: &str, height: u32) -> String {
    let width = built
        .rsplit(' ')
        .next()
        .and_then(|wh| wh.split_once('×'))
        .and_then(|(w, _)| w.parse::<u32>().ok())
        .unwrap_or(0);
    format!("{} {}", class_name(width, height), ext.to_ascii_uppercase())
}

/// The class a picture is known by: the larger of its shorter side and its
/// longer side's 16:9 height, snapped to the nearest of 144p ... 4K, 8K
/// (3840x2026 is 4K, a portrait 720x1280 is 720p); else its own lines.
pub fn class_name(width: u32, height: u32) -> String {
    // In u64: the sides come from a page's own numbers, which can be any.
    let (short, long) = if width == 0 {
        (u64::from(height), u64::from(height) * 16 / 9)
    } else {
        (u64::from(width.min(height)), u64::from(width.max(height)))
    };
    let value = short.max(long * 9 / 16) as f64;
    let classes = [144u32, 240, 360, 480, 720, 1080, 1440, 2160, 4320];
    let nearest = classes
        .iter()
        .copied()
        .min_by(|a, b| {
            let d = |c: u32| (f64::from(c) - value).abs();
            d(*a).total_cmp(&d(*b))
        })
        .unwrap_or(0);
    if (f64::from(nearest) - value).abs() > value * 0.1 {
        return format!("{short}p");
    }
    match nearest {
        2160 => "4K".into(),
        4320 => "8K".into(),
        n => format!("{n}p"),
    }
}

/// What a page offers, for the panel's list. A YouTube watch page is read
/// from its own player data ([`list_choices_fast`], under a second), and
/// where that holds no list, from EDM's own reading of the video, the one a
/// download makes (gaps row Y9). Non-YouTube sites have no quality list:
/// their video comes from the browser extension's caught player requests.
pub async fn list_choices(
    url: &str,
    referrer: Option<&str>,
    proxy: Option<&str>,
    sign_in: Option<&crate::cookies::SignIn>,
) -> Result<Vec<Choice>, Error> {
    list_choices_previewed(url, referrer, proxy, sign_in)
        .await
        .map(|(list, _)| list)
}

/// [`list_choices`] with the video's card (title, site, length, picture address) where the
/// same read names it; the picture itself is fetched by [`super::fetch_picture`].
pub async fn list_choices_previewed(
    url: &str,
    _referrer: Option<&str>,
    proxy: Option<&str>,
    sign_in: Option<&crate::cookies::SignIn>,
) -> Result<(Vec<Choice>, Option<super::Preview>), Error> {
    if let Some(watch) = page_data::watch_address(url) {
        if let Some((list, preview)) = page_data::fetch_page(&watch, proxy, sign_in).await {
            return Ok((with_mp3(list), preview));
        }
    }
    if page_data::is_watch_page(url) {
        return Ok(list_from_reading(url, proxy, sign_in).await);
    }
    // Another site: no qualities from here, but the card its page names (gaps row D17).
    let client = match crate::proxy::route_for(proxy, url) {
        Some(proxy) => reqwest::Proxy::all(proxy)
            .and_then(|proxy| crate::builder().proxy(proxy).build())
            .ok(),
        None => Some(crate::client()),
    };
    let card = match client {
        Some(client) => crate::pagemedia::card_at(&client, url).await,
        None => None,
    };
    Ok((Vec::new(), card))
}

/// How long the list waits for EDM's own reading of a video whose page held none.
const READING_WITHIN: std::time::Duration = std::time::Duration::from_secs(30);

/// The list from EDM's own reading of a YouTube video, as a download reads it: empty where it
/// cannot be read in [`READING_WITHIN`], or is live.
async fn list_from_reading(
    url: &str,
    proxy: Option<&str>,
    sign_in: Option<&crate::cookies::SignIn>,
) -> (Vec<Choice>, Option<super::Preview>) {
    let client = match crate::proxy::route_for(proxy, url) {
        Some(proxy) => {
            let built =
                reqwest::Proxy::all(proxy).and_then(|proxy| crate::builder().proxy(proxy).build());
            match built {
                Ok(client) => client,
                Err(_) => return (Vec::new(), None),
            }
        }
        None => crate::client(),
    };
    // The reading names the file it would save, which the list does not use.
    let staging = std::env::temp_dir();
    let reading = crate::youtube::read(
        &client,
        url,
        crate::Quality::Best,
        None,
        false,
        sign_in,
        &staging,
    );
    match tokio::time::timeout(READING_WITHIN, reading).await {
        Ok(Ok(text)) => (
            with_mp3(choices(&text)),
            super::preview::of_described(&text),
        ),
        Ok(Err(why)) => {
            crate::note!(warn, "EDM: {url}: its qualities could not be read: {why}");
            (Vec::new(), None)
        }
        Err(_) => (Vec::new(), None),
    }
}

/// `list` with the sound as MP3 offered after its M4A sound, where EDM can
/// make one (`crate::mp3::choice_after`).
pub fn with_mp3(mut list: Vec<Choice>) -> Vec<Choice> {
    if let Some(at) = list.iter().position(|c| c.quality == "audio/m4a") {
        if let Some(mp3) = crate::mp3::choice_after(list[at].size) {
            list.insert(at + 1, mp3);
        }
    }
    list
}

/// The panel's list from a YouTube watch page's own player data, with no
/// a reader run: `None` for another site or a page that does not give one.
pub async fn list_choices_fast(
    url: &str,
    proxy: Option<&str>,
    sign_in: Option<&crate::cookies::SignIn>,
) -> Option<Vec<Choice>> {
    let watch = page_data::watch_address(url)?;
    page_data::fetch_choices(&watch, proxy, sign_in)
        .await
        .map(with_mp3)
}

#[cfg(test)]
mod mp3_tests {
    use super::*;

    #[test]
    fn the_sound_as_mp3_follows_the_m4a_where_edm_can_make_one() {
        let list = vec![
            Choice {
                label: "MP4 1280×720".into(),
                quality: "720/mp4".into(),
                size: Some(9),
            },
            Choice {
                label: "M4A audio".into(),
                quality: "audio/m4a".into(),
                size: Some(100),
            },
        ];
        let with = with_mp3(list.clone());
        if crate::mp3::possible() {
            assert_eq!(with.len(), 3);
            assert_eq!(with[2].quality, "audio/mp3");
            assert_eq!(with[2].size, Some(150));
        } else {
            assert_eq!(with, list);
        }
        // No M4A sound, no MP3 line.
        let only = vec![list[0].clone()];
        assert_eq!(with_mp3(only.clone()), only);
    }

    #[test]
    fn a_picture_is_named_by_its_class_whatever_its_shape() {
        assert_eq!(class_name(3840, 2026), "4K");
        assert_eq!(class_name(2560, 1350), "1440p");
        assert_eq!(class_name(1920, 1014), "1080p");
        assert_eq!(class_name(1920, 1080), "1080p");
        assert_eq!(class_name(720, 1280), "720p");
        assert_eq!(class_name(426, 224), "240p");
        assert_eq!(class_name(7680, 4320), "8K");
        assert_eq!(class_name(0, 720), "720p");
        // Nothing near a class: its own lines.
        assert_eq!(class_name(1000, 900), "900p");
        // A page's numbers out of all proportion: named, not a panic.
        assert_eq!(class_name(0, u32::MAX), format!("{}p", u32::MAX));
        assert_eq!(class_name(u32::MAX, u32::MAX), format!("{}p", u32::MAX));
    }
}
