// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The folder a row's connector writes in, inside the row's parts folder.

use std::fs;
use std::io::Result;
use std::path::{Path, PathBuf};

/// Makes that folder, and moves in what the release before staged beside it: one file as it is,
/// several in a folder of the torrent's name.
pub(super) fn staging(parts_dir: &Path) -> Result<PathBuf> {
    let dir = parts_dir.join("files");
    if dir.is_dir() {
        return Ok(dir);
    }
    fs::create_dir_all(parts_dir)?;
    // A file goes by way of this one, so a stop halfway is taken up where it was.
    let half = parts_dir.join("files.new");
    let mut before = Vec::new();
    for entry in fs::read_dir(parts_dir)? {
        let entry = entry?;
        if entry.path() != half && !entry.file_name().to_string_lossy().starts_with('.') {
            before.push(entry);
        }
    }
    match before.as_slice() {
        [tree] if tree.path().is_dir() => fs::rename(tree.path(), &dir)?,
        [file] => {
            fs::create_dir_all(&half)?;
            fs::rename(file.path(), half.join(file.file_name()))?;
            fs::rename(&half, &dir)?;
        }
        _ if half.is_dir() => fs::rename(&half, &dir)?,
        _ => fs::create_dir(&dir)?,
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_last_release_staged_is_moved_in() {
        let home = tempfile::tempdir().unwrap();
        // A file, one called as the folder is, a tree, and a file a stop left halfway.
        for (row, was, now) in [
            ("a", "film.mkv", "film.mkv"),
            ("b", "files", "files"),
            ("c", "Album/01.mp3", "01.mp3"),
            ("d", "files.new/film.mkv", "film.mkv"),
        ] {
            let parts = home.path().join(row);
            fs::create_dir_all(parts.join(was).parent().unwrap()).unwrap();
            fs::write(parts.join(was), row).unwrap();
            for _ in 0..2 {
                let dir = staging(&parts).unwrap();
                assert_eq!(fs::read_to_string(dir.join(now)).unwrap(), row);
                assert_eq!(fs::read_dir(&parts).unwrap().count(), 1);
            }
        }
    }
}
