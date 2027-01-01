// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! EDM's files that are not code, compiled in from one folder, `assets/`:
//! a program that cannot find its own files has none to show, so they travel inside it.
//!
//! - `icons/`: the window's pictures ([`ICONS`], [`icon`]).
//! - `i18n/`: the words in each language EDM speaks ([`CATALOGS`]).
//! - `rules/`: the site rules shipped in the app ([`RULES`]).
//! - `app-icons/`: the program's own picture, for the installers and Windows' resources; the
//!   tray's is compiled in ([`APP_ICON_32`]).
//!
//! And the pages of `docs/guide/` that EDM shows offline ([`GUIDE`]). They and the words travel
//! packed ([`unpacked`]).
//!
//! Beside them, read by the packaging alone: `macos/` (what is merged into EDM.app's
//! `Info.plist`).

use std::io::Read as _;

/// The pictures named, each at `icons/<name>.svg`, compiled in.
macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        &[$((
            concat!("icons/", $name, ".svg"),
            include_bytes!(concat!("../../../assets/icons/", $name, ".svg")) as &[u8],
        )),*]
    };
}

/// Every picture of the window, by the path a view asks for.
pub const ICONS: &[(&str, &[u8])] = icons!(
    // A side-panel group's heading: open (up, to close it) or shut (down, to open it).
    "chevron-up",
    "chevron-down",
    // A password field's show and hide (gpui-component's `IconName::Eye` and `EyeOff`, V20).
    "eye",
    "eye-off",
    // The toolbar's.
    "add",
    "resume",
    "stop",
    "stop-all",
    "delete",
    "delete-completed",
    // A row's own Details button (its progress window).
    "details",
    "options",
    "scheduler",
    "start-queue",
    "stop-queue",
    "grabber",
    // The toolbar's More, where the buttons do not fit.
    "more",
    // The toolbar's list button: what is not on the bar (2026-12-14).
    "list-check",
    "menu",
    // Options › General's page: sliders, the gear being Options' own and Advanced's.
    "sliders",
    // A phone's top bar's overflow menu, dots stood up as the system's.
    "more-vertical",
    // Each file kind's, before a row's name (B45).
    "kind-videos",
    "kind-audio",
    "kind-documents",
    "kind-apps",
    "kind-archives",
    "kind-pictures",
    "kind-other",
    // A pop-up button's, as the system draws one (up and down).
    "chevron-up-down",
    // The top bar's search box.
    "search",
    // The top bar's button that shows or hides the categories, as the
    // system's sidebar button.
    "sidebar",
    // The floating drop target's.
    "drop",
    // The side panel's places that are not a kind: All, Unfinished, Finished, a queue, a
    // person's own category.
    "place-all",
    "place-unfinished",
    "place-finished",
    "place-queue",
    "place-torrents",
    "place-folder",
    // Options' pages that no other picture stands for: Advanced and Sign-ins.
    "page-advanced",
    "page-sign-ins",
    // A row's own Open button.
    "open",
    // A phone's dialog: its top bar's Back.
    "back",
    // A phone's floating Add URL button.
    "plus",
    // A phone's card menu: Share, and Copy link.
    "share",
    "link",
    // A phone's card menu: Move/Rename, Move up and Move down, beside their neighbours'
    // pictures (the unslop review: those three alone had none, holes in the column).
    "rename",
    "move-up",
    "move-down",
    // A phone's bottom bar: the lit tab's picture filled, as a phone's own tab bars mark it
    // (better-ui: outline is the default, fill marks the active state).
    "place-all-filled",
    "place-unfinished-filled",
    "place-finished-filled",
    "sidebar-filled",
    "options-filled",
    // A phone's card menu: Copy link and Copy details (Copy link drew Update download link's
    // picture, two items alike for two acts).
    "copy",
    // Drawn marks, not the font's characters: a sheet's Close, a tick, and the
    // chevrons that lead on, back, or open what is shut below.
    "close",
    "check",
    "chevron-right",
    "chevron-left",
    // The window's own minimize, maximize (restore while maximized) and close, drawn in EDM's
    // top bar where it is the window's title bar on Linux.
    "window-minimize",
    "window-maximize",
    "window-restore",
    "window-close",
    // The small progress window's Always on top.
    "pin",
);

/// The picture at `path` (`icons/<name>.svg`), if EDM has it.
pub fn icon(path: &str) -> Option<&'static [u8]> {
    ICONS
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, bytes)| *bytes)
}

/// EDM's own picture at 32 by 32 pixels, a PNG: the tray's on Windows and Linux.
pub const APP_ICON_32: &[u8] = include_bytes!("../../../assets/app-icons/32x32.png");

/// The catalogs, as written: each language's English-to-translation map, in JSON. For the tests:
/// the program reads [`TRANSLATIONS`], and carries none of these while nothing in it names them.
pub const CATALOGS: [(&str, &str); 15] = [
    ("es", include_str!("../../../assets/i18n/es.json")),
    ("pt-BR", include_str!("../../../assets/i18n/pt-BR.json")),
    ("fr", include_str!("../../../assets/i18n/fr.json")),
    ("de", include_str!("../../../assets/i18n/de.json")),
    ("it", include_str!("../../../assets/i18n/it.json")),
    ("nl", include_str!("../../../assets/i18n/nl.json")),
    ("pl", include_str!("../../../assets/i18n/pl.json")),
    ("ru", include_str!("../../../assets/i18n/ru.json")),
    ("id", include_str!("../../../assets/i18n/id.json")),
    ("tr", include_str!("../../../assets/i18n/tr.json")),
    ("zh-CN", include_str!("../../../assets/i18n/zh-CN.json")),
    ("ja", include_str!("../../../assets/i18n/ja.json")),
    ("ko", include_str!("../../../assets/i18n/ko.json")),
    ("ar", include_str!("../../../assets/i18n/ar.json")),
    ("he", include_str!("../../../assets/i18n/he.json")),
];

/// Every English text of the catalogs, once, as a JSON list, packed (`build.rs`).
pub const ENGLISH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/english.json.gz"));

/// Each language's translations of [`ENGLISH`], in its order, as a JSON list, packed; empty for
/// one it does not have.
pub const TRANSLATIONS: [(&str, &[u8]); 15] = [
    (
        "es",
        include_bytes!(concat!(env!("OUT_DIR"), "/es.json.gz")),
    ),
    (
        "pt-BR",
        include_bytes!(concat!(env!("OUT_DIR"), "/pt-BR.json.gz")),
    ),
    (
        "fr",
        include_bytes!(concat!(env!("OUT_DIR"), "/fr.json.gz")),
    ),
    (
        "de",
        include_bytes!(concat!(env!("OUT_DIR"), "/de.json.gz")),
    ),
    (
        "it",
        include_bytes!(concat!(env!("OUT_DIR"), "/it.json.gz")),
    ),
    (
        "nl",
        include_bytes!(concat!(env!("OUT_DIR"), "/nl.json.gz")),
    ),
    (
        "pl",
        include_bytes!(concat!(env!("OUT_DIR"), "/pl.json.gz")),
    ),
    (
        "ru",
        include_bytes!(concat!(env!("OUT_DIR"), "/ru.json.gz")),
    ),
    (
        "id",
        include_bytes!(concat!(env!("OUT_DIR"), "/id.json.gz")),
    ),
    (
        "tr",
        include_bytes!(concat!(env!("OUT_DIR"), "/tr.json.gz")),
    ),
    (
        "zh-CN",
        include_bytes!(concat!(env!("OUT_DIR"), "/zh-CN.json.gz")),
    ),
    (
        "ja",
        include_bytes!(concat!(env!("OUT_DIR"), "/ja.json.gz")),
    ),
    (
        "ko",
        include_bytes!(concat!(env!("OUT_DIR"), "/ko.json.gz")),
    ),
    (
        "ar",
        include_bytes!(concat!(env!("OUT_DIR"), "/ar.json.gz")),
    ),
    (
        "he",
        include_bytes!(concat!(env!("OUT_DIR"), "/he.json.gz")),
    ),
];

/// The pages of `docs/guide/` EDM shows offline, by name, each packed (`build.rs`).
pub const GUIDE: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/guide.rs"));

/// The text of one of [`ENGLISH`], [`TRANSLATIONS`] or [`GUIDE`]; empty for bytes that are none.
pub fn unpacked(packed: &[u8]) -> String {
    let mut text = String::new();
    match flate2::read::GzDecoder::new(packed).read_to_string(&mut text) {
        Ok(_) => text,
        Err(_) => String::new(),
    }
}

/// The site rules shipped inside the app (`rules.json`), served to the extension and the
/// engine until a newer document reaches EDM's home folder.
pub const RULES: &str = include_str!("../../../assets/rules/rules.json");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_an_svg_found_by_its_path() {
        for (path, bytes) in ICONS {
            assert!(
                path.starts_with("icons/") && path.ends_with(".svg"),
                "{path}"
            );
            let text = std::str::from_utf8(bytes).expect(path);
            assert!(text.contains("<svg"), "{path} is not an SVG");
            assert_eq!(icon(path), Some(*bytes));
        }
        assert_eq!(icon("icons/none.svg"), None);
    }

    #[test]
    fn every_packed_text_is_read_and_other_bytes_are_none() {
        assert!(unpacked(ENGLISH).starts_with("[\""));
        for (name, packed) in TRANSLATIONS.iter().chain(GUIDE) {
            assert!(!unpacked(packed).is_empty(), "{name}");
        }
        assert_eq!(unpacked(b"plain"), "");
        assert_eq!(unpacked(&ENGLISH[..ENGLISH.len() / 2]), "");
    }

    #[test]
    fn every_catalog_is_a_json_object_and_the_rules_are_json() {
        for (language, text) in CATALOGS {
            let trimmed = text.trim_start_matches('\u{feff}').trim_start();
            assert!(
                trimmed.starts_with('{'),
                "{language}'s catalog is not an object"
            );
        }
        assert!(RULES.trim_start().starts_with('{'));
        assert!(APP_ICON_32.starts_with(b"\x89PNG"));
    }
}
