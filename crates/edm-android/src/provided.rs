// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The files EDM offered to share this run (gaps rows N23b, N23c), served by
//! `EdmFileProvider` under their own names: the share sheet and the app picked ask the
//! provider for `_display_name` and read the file through it. Only a file EDM offered is
//! given; an address is its number in the list, so no other app can name a path of EDM's.
//!
//! shortcut: the list lives as long as EDM's process; an app that reads the file after the
//! process ended gets nothing. Keep it on disk if that is ever seen.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The provider's authority, as the manifest's `<provider>` names it.
pub(crate) const AUTHORITY: &str = "com.edm.android.files";

static OFFERED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The address `content://com.edm.android.files/<n>/<name>` for `path`, kept as offered.
pub(crate) fn offer(path: &Path) -> String {
    let mut offered = OFFERED.lock().unwrap_or_else(|e| e.into_inner());
    let n = match offered.iter().position(|p| p == path) {
        Some(n) => n,
        None => {
            offered.push(path.to_owned());
            offered.len() - 1
        }
    };
    format!("content://{AUTHORITY}/{n}/{}", encoded(&name_of(path)))
}

/// The file `address` names, only if EDM offered it and the name is its own.
pub(crate) fn file_for(address: &str) -> Option<PathBuf> {
    let rest = address.strip_prefix(&format!("content://{AUTHORITY}/"))?;
    let (n, name) = rest.split_once('/')?;
    let n: usize = n.parse().ok()?;
    let path = OFFERED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(n)?
        .clone();
    (encoded(&name_of(&path)) == name).then_some(path)
}

/// One row answering `columns` for `address`: `_display_name` the file's name, `_size` its
/// length, any other column (the preview's `flags`, `icon_uri`) null, never an error: an empty
/// text there is read as an address. None for an address not offered.
pub(crate) fn row(address: &str, columns: &[String]) -> Option<Vec<Option<String>>> {
    let path = file_for(address)?;
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    Some(
        columns
            .iter()
            .map(|c| match c.as_str() {
                "_display_name" => Some(name_of(&path)),
                "_size" => Some(size.to_string()),
                _ => None,
            })
            .collect(),
    )
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Percent-encoded but for RFC 3986's unreserved characters, so `Uri.parse` keeps it whole.
fn encoded(name: &str) -> String {
    name.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests;
