// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use std::path::Path;

use super::*;

/// A publisher that moves a file into `shared`, as the phone's media store does.
fn into(shared: &Path) -> impl Fn(&Path) -> Result<Option<PathBuf>, String> + Send + Sync {
    let shared = shared.to_path_buf();
    move |file: &Path| {
        let to = shared.join(file.file_name().unwrap());
        std::fs::rename(file, &to).map_err(|e| e.to_string())?;
        Ok(Some(to))
    }
}

/// The moves are shared by the process: a test takes its own out of what it finds.
fn mine(from: &Path) -> Option<PathBuf> {
    let mut mine = None;
    let mut others = Vec::new();
    for (was, now) in take_moved() {
        if was == from {
            mine = Some(now);
        } else {
            others.push((was, now));
        }
    }
    crate::lock(&MOVED).extend(others);
    mine
}

/// A torrent of one file, its sharing over, is put where the publisher says, and the move is kept
/// for its row.
#[test]
fn a_shared_file_is_published_and_its_move_kept_for_the_row() {
    let dir = tempfile::tempdir().unwrap();
    let shared = dir.path().join("Download");
    std::fs::create_dir_all(&shared).unwrap();
    let file = dir.path().join("sintel.mkv");
    std::fs::write(&file, b"film").unwrap();
    assert_eq!(publish(&file, &into(&shared)), None);
    assert_eq!(mine(&file), Some(shared.join("sintel.mkv")));
    assert_eq!(std::fs::read(shared.join("sintel.mkv")).unwrap(), b"film");
    assert!(!file.exists());
}

/// A folder of files goes file by file, and its row is pointed at the folder's new place.
#[test]
fn a_shared_folder_is_published_file_by_file() {
    let dir = tempfile::tempdir().unwrap();
    let shared = dir.path().join("Download");
    std::fs::create_dir_all(&shared).unwrap();
    let folder = dir.path().join("Sintel");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("a.mkv"), b"a").unwrap();
    std::fs::write(folder.join("b.srt"), b"b").unwrap();
    assert_eq!(publish(&folder, &into(&shared)), None);
    assert!(mine(&folder).is_some());
    assert!(shared.join("a.mkv").is_file() && shared.join("b.srt").is_file());
}

/// A file the publisher refuses stays whole where it was, nothing is moved, and the reason is
/// answered for the person.
#[test]
fn a_file_that_cannot_be_published_stays_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("kept.bin");
    std::fs::write(&file, b"kept").unwrap();
    let refused = |_: &Path| -> Result<Option<PathBuf>, String> { Err("no room".into()) };
    let why = publish(&file, &refused).expect("a reason");
    assert!(why.contains("no room"));
    assert_eq!(mine(&file), None);
    assert!(file.is_file());
}

/// A file the publisher leaves where it is (not in EDM's own folder), and one that is gone,
/// move nothing.
#[test]
fn a_file_left_alone_or_gone_moves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("there.bin");
    std::fs::write(&file, b"x").unwrap();
    let left = |_: &Path| -> Result<Option<PathBuf>, String> { Ok(None) };
    assert_eq!(publish(&file, &left), None);
    assert_eq!(mine(&file), None);
    let gone = dir.path().join("gone.bin");
    assert_eq!(publish(&gone, &left), None);
    assert_eq!(mine(&gone), None);
}
