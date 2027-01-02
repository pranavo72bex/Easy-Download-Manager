// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Choosing a file name for a download.
//!
//! Reference A names a file from the page's title when the address or
//! Content-Disposition yields nothing meaningful. The order of preference:
//! 1. A `Content-Disposition` filename (already resolved elsewhere and
//!    passed in as `from_header`).
//! 2. The address's last path segment, unless `is_meaningless` says it
//!    carries no information.
//! 3. The page's title made safe, with the type's extension appended.
//! 4. The address's name as a fallback (always has something).

/// Whether a file name, as a stem (the part before the last `.`), carries
/// no information and the page title should be preferred.
///
/// True when:
/// - The stem is empty.
/// - The stem is one of the generic single-word names common in CDN URLs.
/// - The stem is all digits.
/// - The stem is hex-only or a UUID of 16 or more characters.
/// - The stem is 12 or more characters with no word separator, mixes
///   letters and digits, and 25–75 % of its letters are uppercase —
///   the fingerprint of a content hash masquerading as a filename.
pub fn is_meaningless(name: &str) -> bool {
    #[cfg(feature = "blood")]
    return crate::blood::is_meaningless(name);
    #[cfg(not(feature = "blood"))]
    is_meaningless_in_rust(name)
}

#[cfg_attr(feature = "blood", allow(dead_code))]
pub(crate) fn is_meaningless_in_rust(name: &str) -> bool {
    let stem = match name.rfind('.') {
        Some(pos) => &name[..pos],
        None => name,
    };
    if stem.is_empty() {
        return true;
    }
    const GENERIC: &[&str] = &[
        "video", "audio", "download", "file", "playback", "media", "index", "stream", "master",
        "manifest", "segment",
    ];
    if GENERIC.iter().any(|g| stem.eq_ignore_ascii_case(g)) {
        return true;
    }
    if stem.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    if stem.len() >= 16 {
        let lower = stem.to_ascii_lowercase();
        // UUID: 8-4-4-4-12 hex groups separated by hyphens.
        if is_uuid(&lower) {
            return true;
        }
        // All hex (no hyphens, no underscores).
        if lower.chars().all(|c| c.is_ascii_hexdigit()) {
            return true;
        }
    }
    if stem.len() >= 12 {
        let no_sep = !stem
            .chars()
            .any(|c| c == ' ' || c == '.' || c == '-' || c == '_');
        let has_letter = stem.chars().any(|c| c.is_ascii_alphabetic());
        let has_digit = stem.chars().any(|c| c.is_ascii_digit());
        if no_sep && has_letter && has_digit {
            let letters: Vec<char> = stem.chars().filter(|c| c.is_ascii_alphabetic()).collect();
            let uppers = letters.iter().filter(|c| c.is_uppercase()).count();
            let ratio = uppers as f64 / letters.len() as f64;
            if (0.25..=0.75).contains(&ratio) {
                return true;
            }
        }
    }
    false
}

fn is_uuid(s: &str) -> bool {
    // 8-4-4-4-12 hex groups separated by hyphens: total 36 characters.
    if s.len() != 36 {
        return false;
    }
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 5 {
        return false;
    }
    let expected = [8usize, 4, 4, 4, 12];
    parts
        .iter()
        .zip(expected.iter())
        .all(|(p, &len)| p.len() == len && p.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Windows reserved names, case-insensitive, with any extension.
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Builds a safe file name from a page title and a file extension.
///
/// Returns `None` when the title is empty or consists only of characters that
/// make a safe name impossible.
pub fn title_name(title: &str, extension: &str) -> Option<String> {
    #[cfg(feature = "blood")]
    return crate::blood::title_name(title, extension);
    #[cfg(not(feature = "blood"))]
    title_name_in_rust(title, extension)
}

#[cfg_attr(feature = "blood", allow(dead_code))]
pub(crate) fn title_name_in_rust(title: &str, extension: &str) -> Option<String> {
    // Trim whitespace.
    let s = title.trim();
    // Replace `:` with ` -`.
    let s = s.replace(':', " -");
    // Remove control characters and the characters forbidden in Windows names.
    let forbidden: &[char] = &['\\', '/', '*', '?', '"', '<', '>', '|'];
    let s: String = s
        .chars()
        .filter(|c| !c.is_control() && !forbidden.contains(c))
        .collect();
    // Collapse runs of spaces.
    let mut out = String::with_capacity(s.len());
    let mut last_space = false;
    for c in s.chars() {
        if c == ' ' {
            if !last_space {
                out.push(' ');
            }
            last_space = true;
        } else {
            out.push(c);
            last_space = false;
        }
    }
    // Strip trailing dots and spaces.
    let out = out.trim_end_matches(['.', ' ']).to_string();
    // Cut to 120 characters at a word boundary.
    let out = if out.len() > 120 {
        let mut end = 120;
        while !out.is_char_boundary(end) {
            end -= 1;
        }
        let cut = &out[..end];
        // Step back to the last space.
        match cut.rfind(' ') {
            Some(pos) => cut[..pos].trim_end_matches(['.', ' ']).to_string(),
            None => cut.to_string(),
        }
    } else {
        out
    };
    if out.is_empty() {
        return None;
    }
    // Refuse a Windows reserved name.
    let stem = match out.rfind('.') {
        Some(pos) => &out[..pos],
        None => out.as_str(),
    };
    if RESERVED.iter().any(|r| stem.eq_ignore_ascii_case(r)) {
        return None;
    }
    Some(format!("{out}.{extension}"))
}

/// Chooses a file name for a download, in order of reliability.
///
/// 1. `from_header`: a `Content-Disposition` filename (already extracted).
/// 2. The address's last path segment, unless `is_meaningless`.
/// 3. The page's `title`, sanitised and extended.
/// 4. The address's name, whatever it is.
pub fn choose(
    from_header: Option<&str>,
    from_url: &str,
    title: Option<&str>,
    extension: &str,
) -> String {
    // 1. Content-Disposition header name.
    if let Some(name) = from_header.filter(|s| !s.is_empty()) {
        return name.to_string();
    }
    // 2. URL name, if meaningful.
    let url_name = last_path_segment(from_url);
    if !url_name.is_empty() && !is_meaningless(url_name) {
        return url_name.to_string();
    }
    // 3. Page title.
    if let Some(t) = title.filter(|s| !s.is_empty()) {
        let ext = if extension.is_empty() {
            // Try to get the extension from the URL name.
            match url_name.rfind('.') {
                Some(pos) => &url_name[pos + 1..],
                None => extension,
            }
        } else {
            extension
        };
        if let Some(name) = title_name(t, ext) {
            return name;
        }
    }
    // 4. Fallback: URL name.
    if !url_name.is_empty() {
        return url_name.to_string();
    }
    format!("download.{extension}")
}

/// The last non-empty path segment of a URL, decoded minimally (no
/// full percent-decoding, which can introduce path separators).
fn last_path_segment(url: &str) -> &str {
    // Strip the query and fragment.
    let path = url
        .find('?')
        .or_else(|| url.find('#'))
        .map_or(url, |p| &url[..p]);
    path.rsplit('/').find(|s| !s.is_empty()).unwrap_or("")
}

#[cfg(test)]
mod tests;
