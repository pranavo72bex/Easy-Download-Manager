// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What is asked of a video that offers several pictures and sounds: the quality, and the
//! language of its sound.

/// Which rendition to take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quality {
    /// The tallest on offer.
    #[default]
    Best,
    /// The tallest at or below this height.
    UpTo(u32),
    /// The smallest stream carrying no picture.
    Audio,
}

impl Quality {
    /// From its word in settings and hand-offs: "audio", a height such as
    /// "720", or anything else for the best on offer. A container after a
    /// slash ("720/mp4") is the panel's and is read by `container_of`.
    pub fn named(word: &str) -> Quality {
        let word = word.split('/').next().unwrap_or_default();
        match word.trim().to_ascii_lowercase().as_str() {
            "audio" => Quality::Audio,
            height => match height.parse::<u32>() {
                Ok(height) if height > 0 => Quality::UpTo(height),
                _ => Quality::Best,
            },
        }
    }

    /// The container in a panel's quality word ("720/mp4" is "mp4"), if any.
    pub fn container_of(word: &str) -> Option<String> {
        word.split('/')
            .nth(1)
            .map(|c| c.trim().to_ascii_lowercase())
            .filter(|c| !c.is_empty() && c.chars().all(|ch| ch.is_ascii_alphanumeric()))
    }

    /// The caption track a panel's quality word names ("caption/en" or
    /// "caption/en/asr", the second YouTube's own made by speech recognition):
    /// the language and whether it is the recognised one.
    pub fn caption_of(word: &str) -> Option<(String, bool)> {
        let rest = word.trim().strip_prefix("caption/")?;
        let mut parts = rest.split('/');
        let language = parts.next()?.trim();
        let ok = !language.is_empty()
            && language.len() <= 20
            && language
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        ok.then(|| (language.to_string(), parts.next() == Some("asr")))
    }

    /// The frame rate in a panel's quality word ("720/mp4/60" is 60), where
    /// its height is listed twice, at two frame rates.
    pub fn frame_rate_of(word: &str) -> Option<u32> {
        word.split('/')
            .nth(2)
            .and_then(|r| r.trim().parse::<u32>().ok())
            .filter(|r| *r > 0)
    }

    /// The format number a panel's picture line names, after its container and frame rate
    /// ("1080/mp4/f137" and "720/mp4/60/f298" name 137 and 298): the picture the list was
    /// built from, which the download takes where its own reading has it.
    pub fn format_of(word: &str) -> Option<u64> {
        let mut parts = word.trim().split('/');
        parts.next()?;
        parts.next()?;
        parts.find_map(format_number)
    }

    /// A panel's quality word without the format number [`Quality::format_of`] reads
    /// ("1080/mp4/f137" is "1080/mp4"), as it was written before the list carried one.
    pub fn without_format(word: &str) -> &str {
        match word.rsplit_once('/') {
            Some((head, last)) if head.contains('/') && format_number(last).is_some() => head,
            _ => word,
        }
    }

    /// The word `named` reads back.
    pub fn word(self) -> String {
        match self {
            Quality::Best => "best".into(),
            Quality::UpTo(height) => height.to_string(),
            Quality::Audio => "audio".into(),
        }
    }
}

/// A quality word's part that is a format number, "f137": 137.
fn format_number(part: &str) -> Option<u64> {
    let digits = part.trim().strip_prefix('f')?;
    let plain = digits.len() <= 9 && digits.bytes().all(|b| b.is_ascii_digit());
    digits.parse::<u64>().ok().filter(|_| plain)
}

/// Whether a track named `tag` (`es-US`, `es_419`, `ES`) speaks the language `want` asks: each
/// of `want`'s parts is the track's, in order, whatever their case. `es` is spoken by `es-US`
/// and `es-419`; `pt-BR` by `pt-BR` alone, not by `pt` or `pt-PT`.
pub fn speaks(tag: &str, want: &str) -> bool {
    let parts = |text: &str| {
        text.trim()
            .split(['-', '_'])
            .map(str::to_ascii_lowercase)
            .collect::<Vec<_>>()
    };
    let (tag, want) = (parts(tag), parts(want));
    !want.iter().all(String::is_empty) && tag.starts_with(&want)
}

/// How good a codec family is for the same picture size, for ordering formats of one height and
/// frame rate: AV1 over VP9 over H.264. Anything else ranks lowest.
pub fn codec_rank(codec: &str) -> u8 {
    let codec = codec.to_ascii_lowercase();
    if codec.starts_with("av01") || codec.starts_with("av1") {
        3
    } else if codec.starts_with("vp9") || codec.starts_with("vp09") {
        2
    } else if codec.starts_with("avc1") || codec.starts_with("h264") {
        1
    } else {
        0
    }
}

/// The word a person reads for a codec in a quality line: "H.264", "VP9" or
/// "AV1", from the format's `codecs=` or a reader's `vcodec`; `None` for a sound, or a codec not named.
pub fn codec_word(codec: &str) -> Option<&'static str> {
    match codec_rank(codec) {
        3 => Some("AV1"),
        2 => Some("VP9"),
        1 => Some("H.264"),
        _ => None,
    }
}

/// Whether a picture's colour data says it is HDR: the transfer function is PQ (SMPTE 2084) or
/// HLG (ARIB STD-B67), as YouTube words it in `colorInfo.transferCharacteristics`.
pub fn is_hdr_transfer(transfer: &str) -> bool {
    let transfer = transfer.to_ascii_uppercase();
    transfer.ends_with("SMPTEST2084") || transfer.ends_with("ARIB_STD_B67")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_spoken_by_its_regions_and_a_region_by_itself_alone() {
        assert!(speaks("es-US", "es"));
        assert!(speaks("es_419", "ES"));
        assert!(speaks("es", "es"));
        assert!(speaks("pt-BR", "pt-br"));
        assert!(!speaks("pt", "pt-BR"));
        assert!(!speaks("pt-PT", "pt-BR"));
        assert!(!speaks("en-US", "es"));
        assert!(!speaks("est", "es"), "Estonian is not Spanish");
        assert!(!speaks("es", ""));
        assert!(!speaks("", "es"));
    }

    #[test]
    fn at_one_size_av1_ranks_over_vp9_over_h264() {
        assert!(codec_rank("av01.0.08M.08") > codec_rank("vp9"));
        assert!(codec_rank("vp9") > codec_rank("avc1.640028"));
        assert!(codec_rank("avc1.640028") > codec_rank("mp4a.40.2"));
    }
}
