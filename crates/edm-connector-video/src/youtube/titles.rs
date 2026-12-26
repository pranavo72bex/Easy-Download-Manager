// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The title of a video: read from its watch page, and made safe to be a file name.

use serde_json::Value;

use super::{json_object_at, unescaped};

/// The player's own answer in a watch page: a JSON object, as it is written there.
pub fn player_in(html: &str) -> Option<&str> {
    const MARK: &str = "ytInitialPlayerResponse = ";
    json_object_at(html[html.find(MARK)? + MARK.len()..].trim_start())
}

/// The video's title as the watch page gives it: its player data's, else
/// the page's own `<title>` without the site's name.
pub(super) fn page_title(html: &str) -> Option<String> {
    let from_player = player_in(html).and_then(|object| {
        serde_json::from_str::<Value>(object)
            .ok()?
            .pointer("/videoDetails/title")?
            .as_str()
            .map(str::to_string)
    });
    from_player.or_else(|| {
        let start = html.find("<title>")? + "<title>".len();
        let end = html[start..].find("</title>")? + start;
        let title = html[start..end].trim_end();
        let title = title.strip_suffix(" - YouTube").unwrap_or(title).trim();
        let title = unescaped(title);
        (!title.is_empty()).then_some(title)
    })
}

/// The title as it is written in a file name: the
/// characters a file name cannot hold replaced, cut to 200 bytes whole.
pub(super) fn safe_title(title: &str) -> String {
    let mut out = String::new();
    for c in title.trim().chars() {
        let c = match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => ' ',
            c => c,
        };
        if out.len() + c.len_utf8() > 200 {
            break;
        }
        out.push(c);
    }
    let out = out.trim_end_matches(['.', ' ']).to_string();
    if out.is_empty() {
        "video".into()
    } else {
        out
    }
}
