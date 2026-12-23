// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The framed stream in a reading: whether a player's answer names one, which of its formats are
//! kept beside those with an address, and how the reading says it. [`framed`] fetches it.

use super::*;
use edm_connector::reading::{Framed, Pick, FRAMED};

/// The framed stream `player`'s answer names, asked as `client`. `None` where it names none,
/// no config to ask with, or an address that is not on the web: plain `http` only where
/// YouTube is a test's stand-in at such an address.
pub(super) fn session_of(player: &Value, client: &PlayerClient) -> Option<Framed> {
    let url = player
        .pointer("/streamingData/serverAbrStreamingUrl")?
        .as_str()?;
    let plain_allowed = super::origin().starts_with("http://");
    if !(url.starts_with("https://") || (plain_allowed && url.starts_with("http://"))) {
        return None;
    }
    let config = player
        .pointer("/playerConfig/mediaCommonConfig/mediaUstreamerRequestConfig")?
        .get("videoPlaybackUstreamerConfig")?
        .as_str()?;
    if framed::decoded(config).is_none_or(|bytes| bytes.is_empty()) {
        return None;
    }
    Some(Framed {
        url: url.to_string(),
        config: config.to_string(),
        client_name: client.id.trim().parse().unwrap_or(0),
        client_version: client.version.clone(),
        agent: client.agent.clone(),
    })
}

/// Whether `player`'s answer names a framed stream EDM can ask.
pub(super) fn named(player: &Value) -> bool {
    session_of(player, &PlayerClient::default()).is_some()
}

/// Whether `a` (with an address) offers the quality `b` (framed) does: the same kind and
/// container, a picture the same size and on the same side of 30 frames a second, a sound in
/// the same language at nine tenths of the rate or more.
fn same_quality(a: &Format, b: &Format) -> bool {
    if a.video != b.video || a.container != b.container {
        return false;
    }
    if a.video {
        a.height == b.height && a.width == b.width && (a.fps > 30) == (b.fps > 30)
    } else {
        a.lang == b.lang && a.bitrate.saturating_mul(10) >= b.bitrate.saturating_mul(9)
    }
}

/// The framed formats of `formats` kept only where the answer names a stream to fetch them
/// from (`streamed`), and only where no format with an address offers the same quality.
pub(super) fn keep_framed(formats: &mut Vec<Format>, streamed: bool) {
    let keep: Vec<bool> = formats
        .iter()
        .map(|f| {
            !f.framed
                || (streamed
                    && !formats
                        .iter()
                        .any(|other| !other.framed && same_quality(other, f)))
        })
        .collect();
    let mut keep = keep.into_iter();
    formats.retain(|_| keep.next().unwrap_or(true));
}

/// The format as the stream's requests name it.
pub(super) fn pick_of(f: &Format) -> Pick {
    Pick {
        itag: u32::try_from(f.itag).unwrap_or(0),
        lmt: f.lmt,
        xtags: f.tags_written.clone(),
        video: f.video,
        height: u32::try_from(f.height).unwrap_or(0),
    }
}

/// The reading marked for the framed stream where any format `chosen` is framed: the stream
/// beside it (`dm_framed`), and each chosen format named by it (its protocol [`FRAMED`],
/// its pick), a format with an address among them too: one stream serves them all.
pub(super) fn mark_reading(reading: &mut Value, framed: Option<&Framed>, chosen: &[Format]) {
    let Some(framed) = framed.filter(|_| chosen.iter().any(|f| f.framed)) else {
        return;
    };
    reading["dm_framed"] = serde_json::to_value(framed).unwrap_or_default();
    let mark = |entry: &mut Value, f: &Format| {
        entry["protocol"] = json!(FRAMED);
        entry["url"] = Value::Null;
        entry["dm_framed"] = serde_json::to_value(pick_of(f)).unwrap_or_default();
    };
    match reading
        .get_mut("requested_formats")
        .and_then(Value::as_array_mut)
    {
        Some(pair) => {
            for (entry, f) in pair.iter_mut().zip(chosen) {
                mark(entry, f);
            }
        }
        None => {
            if let Some(f) = chosen.first() {
                mark(reading, f);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framed_formats_are_kept_only_where_nothing_with_an_address_is_the_same() {
        let read = |json: Value| Format::of(&json).unwrap();
        let mp4 = "video/mp4; codecs=\"avc1.640028\"";
        let plain = read(
            json!({"itag": 136, "mimeType": mp4, "width": 1280, "height": 720, "url": "https://r.example/v?itag=136"}),
        );
        let same = read(
            json!({"itag": 136, "mimeType": mp4, "width": 1280, "height": 720, "lastModified": "5"}),
        );
        let taller = read(
            json!({"itag": 137, "mimeType": mp4, "width": 1920, "height": 1080, "lastModified": "6"}),
        );
        assert!(same.framed && taller.framed && !plain.framed);
        assert_eq!(taller.lmt, Some(6));
        let mut formats = vec![plain.clone(), same.clone(), taller.clone()];
        keep_framed(&mut formats, true);
        let itags: Vec<u64> = formats.iter().map(|f| f.itag).collect();
        assert_eq!(itags, [136, 137]);
        assert!(!formats[0].framed);
        // With no framed stream named, none of them is kept.
        let mut formats = vec![plain, same, taller];
        keep_framed(&mut formats, false);
        assert_eq!(formats.len(), 1);
    }
}
