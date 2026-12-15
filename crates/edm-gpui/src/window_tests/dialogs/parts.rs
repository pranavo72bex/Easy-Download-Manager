// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What Download details sets for a download as it is saved, and what it no longer offers.

use super::*;

/// "Delete file after" is chosen as a download is saved, in Download details, and goes with it
/// to its row.
#[test]
fn delete_file_after_is_chosen_when_saving() {
    let world = world();
    let mut h = world.harness();
    details(&mut h, vec![world.url("file.zip")]);
    named(&mut h, "file.zip");
    h.click("Never");
    h.click("1 hour");
    h.until_shown("1 hour");
    h.click("Add for later");
    h.until("the row", |h| !h.rows().is_empty());
    assert_eq!(h.rows()[0].delete_after, Some(3600));
}

/// EDM downloads whole files: Download details has no "Part" line and a part a browser still
/// hands over is not kept (contract row B59, removed 2026-12-15).
#[test]
fn download_details_offers_no_part_of_a_video() {
    let world = world();
    let mut h = world.harness();
    details(&mut h, vec![world.url("file.zip")]);
    named(&mut h, "file.zip");
    let texts = h.texts();
    for gone in ["Part", "Only a part of the video", "Shape"] {
        assert!(
            !texts.iter().any(|t| t == gone),
            "{gone} is still shown: {texts:?}"
        );
    }
}
