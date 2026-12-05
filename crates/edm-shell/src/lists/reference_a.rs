// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Reference A's text export: a block of lines per download, opened by a line
//! that is only `<` and closed by one that is only `>`. The block's first line
//! is the address; the lines after it are `field: value`.
//!
//! Read: `referer`, `filename` and `note` (also `comment`, `description`). Everything
//! else (cookies, the browser's name, the sign-in's `login` and `password`) is left
//! out: the sign-in is never kept, and an address's own `user:password@` is taken off.

use super::Listed;

/// Whether a line of a text belongs to an export's block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    /// Outside every block.
    Outside,
    /// A marker (`<` or `>`) or a line inside a block.
    Block,
}

/// The lines of `text`, each with whether it belongs to an export's block,
/// and whether the text holds a block at all: a block needs its `<` line and
/// an address on the first line after it.
fn parts(text: &str) -> (bool, Vec<(&str, Part)>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut inside = false;
    let mut found = false;
    let mut out = Vec::with_capacity(lines.len());
    for (at, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if !inside && trimmed == "<" {
            let next = lines
                .iter()
                .skip(at + 1)
                .map(|l| l.trim())
                .find(|l| !l.is_empty());
            if next.is_some_and(edm_core::accepted) {
                inside = true;
                found = true;
                out.push((*line, Part::Block));
                continue;
            }
        }
        if inside {
            if trimmed == ">" {
                inside = false;
            }
            out.push((*line, Part::Block));
        } else {
            out.push((*line, Part::Outside));
        }
    }
    (found, out)
}

/// The rows of a reference A export, or `None` when `text` is not one.
pub(super) fn read(text: &str) -> Option<Vec<Listed>> {
    let (found, lines) = parts(text);
    if !found {
        return None;
    }
    let mut rows = Vec::new();
    let mut row: Option<Listed> = None;
    let mut first = false;
    for (line, part) in lines {
        let trimmed = line.trim();
        if part == Part::Outside {
            continue;
        }
        if trimmed == "<" {
            row = Some(Listed::default());
            first = true;
            continue;
        }
        if trimmed == ">" {
            rows.extend(row.take().filter(|r| !r.url.is_empty()));
            continue;
        }
        let Some(open) = row.as_mut() else { continue };
        if trimmed.is_empty() {
            continue;
        }
        if first {
            first = false;
            if edm_core::accepted(trimmed) {
                open.url = without_login(trimmed);
            }
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "referer" | "referrer" if edm_core::accepted(value) => {
                open.referrer = without_login(value);
            }
            "filename" | "file name" => open.name = file_name(value),
            "note" | "comment" | "description" => open.note = value.to_string(),
            _ => {}
        }
    }
    // A block never closed still counts.
    rows.extend(row.filter(|r| !r.url.is_empty()));
    Some(rows)
}

/// The lines of `text` that are not in an export's block: all of them when
/// it holds none. What Import counts as lines it could not read.
pub(crate) fn outside(text: &str) -> Vec<&str> {
    parts(text)
        .1
        .into_iter()
        .filter(|(_, part)| *part == Part::Outside)
        .map(|(line, _)| line)
        .collect()
}

/// A name with no folder in it: only the last part, as a row's name may not
/// climb out of the download folder.
fn file_name(value: &str) -> String {
    value
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// An address with no user or password in it.
fn without_login(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(mut parsed) if !parsed.username().is_empty() || parsed.password().is_some() => {
            let _ = parsed.set_username("");
            let _ = parsed.set_password(None);
            parsed.to_string()
        }
        _ => url.to_string(),
    }
}
