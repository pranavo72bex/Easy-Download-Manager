// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The settings of the Video pages connector: under it on the Connectors page, and on a phone,
//! which has no such page, on General and Downloads.

use super::*;

pub(super) fn video(o: &Options, p: &mut Page, cx: &mut Context<Options>) {
    let (theme, screen) = (p.theme, p.screen.clone());
    let qualities = edm_desktop_base::file_info::QUALITIES;
    let quality_at = qualities
        .iter()
        .position(|(v, _)| *v == o.draft.downloads.stream_quality);
    let quality_words = quality_at
        .map(|i| t(qualities[i].1))
        .unwrap_or_else(|| t("Best available"));
    p.setting(
        t("Video quality"),
        true,
        popup::button(
            "quality",
            quality_words.into(),
            qualities
                .iter()
                .map(|(_, l)| SharedString::from(t(l)))
                .collect(),
            quality_at,
            theme,
            &screen,
        ),
    );
    sound_language(o, p);
    let s = &o.draft;
    check(
        p,
        cx,
        "subtitles",
        t("Embed subtitles in videos from player pages"),
        s.downloads.subtitles,
        true,
        |s| s.downloads.subtitles = !s.downloads.subtitles,
    );
    p.hint(t(
        "A video’s subtitles are saved inside its file, to turn on in your player.",
    ));
    check(
        p,
        cx,
        "remux-ts",
        t("Save streams that arrive as .ts as MP4"),
        s.downloads.remux_ts,
        true,
        |s| s.downloads.remux_ts = !s.downloads.remux_ts,
    );
    p.hint(t(
        "Streamed videos are saved as MP4 files, which more players open.",
    ));
    check(
        p,
        cx,
        "prefer-h264",
        t("Prefer H.264"),
        s.downloads.prefer_h264,
        true,
        |s| s.downloads.prefer_h264 = !s.downloads.prefer_h264,
    );
    p.hint(t(
        "Above 1080p a video often comes as AV1 or VP9, which some players cannot open. With this on, the tallest H.264 picture is taken instead.",
    ));
}

/// Whether Download details opens before a video starts.
pub(super) fn ask_where(p: &mut Page, cx: &mut Context<Options>, on: bool) {
    check(
        p,
        cx,
        "ask-panel",
        t("Ask where to save videos"),
        on,
        true,
        |s| s.general.ask_panel_downloads = !s.general.ask_panel_downloads,
    );
    p.hint(t(
        "Shows Download details before a video from a page starts.",
    ));
}

/// The language a video's sound is taken in, under its quality: the video's own
/// first, then each language by its own name. A value `settings.json` has that the list lacks
/// is shown as itself, and kept until another is picked.
fn sound_language(o: &Options, p: &mut Page) {
    let (theme, screen) = (p.theme, p.screen.clone());
    let now = &o.draft.downloads.sound_language;
    let at = options::sound_language_at(now);
    let words: SharedString = match at {
        Some(0) => t("The video’s own").into(),
        Some(i) => options::SOUND_LANGUAGES
            .get(i - 1)
            .map_or_else(|| now.clone(), |(_, name)| name.to_string())
            .into(),
        None => now.clone().into(),
    };
    let choices: Vec<SharedString> = std::iter::once(SharedString::from(t("The video’s own")))
        .chain(
            options::SOUND_LANGUAGES
                .iter()
                .map(|(_, name)| SharedString::from(*name)),
        )
        .collect();
    p.setting(
        t("Sound language"),
        true,
        popup::button("sound-language", words, choices, at, theme, &screen),
    );
    p.hint(t("Where a video has its sound in several languages, this one is taken; where none speaks it, the video’s own."));
}
