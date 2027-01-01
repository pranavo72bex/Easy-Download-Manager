// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

#[test]
fn only_a_file_edm_offered_is_given_and_every_column_asked_is_answered() {
    let folder = std::env::temp_dir().join("edm-provided-test");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("report one.pdf");
    std::fs::write(&file, b"12345").unwrap();
    let address = offer(&file);
    assert_eq!(file_for(&address), Some(file.clone()));
    let columns = ["_display_name", "_size", "flags"].map(String::from);
    assert_eq!(
        row(&address, &columns),
        Some(vec![Some("report one.pdf".into()), Some("5".into()), None])
    );
    let base = format!("content://{AUTHORITY}");
    for guessed in [
        format!("{base}/9999/report%20one.pdf"),
        format!("{base}/0/..%2F..%2Fsecret"),
        format!("{base}/../report%20one.pdf"),
        format!("{base}/x/report%20one.pdf"),
        "content://other/0/report%20one.pdf".to_string(),
    ] {
        assert_eq!(file_for(&guessed), None, "{guessed}");
        assert_eq!(row(&guessed, &columns), None, "{guessed}");
    }
}

#[test]
fn a_share_address_names_the_file_and_not_its_path() {
    let file = std::env::temp_dir()
        .join("edm-secret-folder")
        .join("film.mkv");
    let address = offer(&file);
    assert!(address.ends_with("/film.mkv"), "{address}");
    assert!(!address.contains("edm-secret-folder"), "{address}");
    assert_eq!(offer(&file), address, "the same file keeps its address");
}
