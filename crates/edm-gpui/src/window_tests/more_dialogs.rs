// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! More of the windows over the list: a progress window whose row is gone, Update download
//! link given what is no link, About's pages.

use edm_shell::app::commands::Command;

use crate::harness::world::world;
use crate::harness::Harness;

/// `name` added for later through the port, and selected.
fn later(h: &mut Harness, url: String, name: &str) {
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [url], "later": true }),
    )
    .unwrap();
    h.until("the row", |h| !h.rows().is_empty());
    h.select(name);
}

/// A progress window whose row is taken out of the list closes.
#[test]
fn a_progress_window_whose_row_is_gone_closes() {
    let world = world();
    let mut h = world.harness();
    later(&mut h, world.url("gone.bin"), "gone.bin");
    let id = h.row("gone.bin").id;
    h.run(Command::ShowProgress);
    h.until("its progress window", |h| {
        h.dialog_names().iter().any(|d| d == "Download progress")
    });
    h.view(|view| view.backend.remove(id));
    h.until("the window to close", |h| {
        !h.dialog_names().iter().any(|d| d == "Download progress")
    });
}

/// Update download link: an address that is no link is said and the dialog stays; Cancel
/// closes it and the row keeps its own.
#[test]
fn a_new_address_that_is_no_link_is_said_and_cancel_closes() {
    let world = world();
    let mut h = world.harness();
    later(&mut h, world.url("old.bin"), "old.bin");
    let row = h.row("old.bin");
    h.run(Command::UpdateLink);
    h.until("Update download link", |h| {
        h.dialog_open("Update download link")
    });
    h.type_text("not a link");
    h.click("Update link");
    h.until("the refusal", |h| h.shows_part("EDM can download"));
    assert!(h.dialog_open("Update download link"));
    h.click("Cancel");
    h.until("the dialog to close", |h| {
        !h.dialog_open("Update download link")
    });
    assert_eq!(
        h.view(|view| view.backend.row(row.id)).unwrap().url,
        row.url
    );
}

/// About opens the project's privacy page.
#[test]
fn about_opens_its_privacy_page() {
    let world = world();
    let mut h = world.harness();
    h.run(Command::About);
    h.until_shown("Privacy");
    h.click("Privacy");
    h.until("the privacy page", |h| {
        h.fake
            .opened
            .lock()
            .unwrap()
            .iter()
            .any(|o| o == edm_desktop_base::project::PRIVACY)
    });
}

/// Add trackers (gaps row C6e): offered for a torrent, not for a plain download; an address
/// that is no tracker's is said and the dialog stays; good ones are kept on the row and the
/// dialog closes.
#[test]
fn add_trackers_keeps_addresses_on_a_torrents_row() {
    let world = world();
    let mut h = world.harness();
    let later = || edm_core::AddOptions {
        later: true,
        ..Default::default()
    };
    h.view(|view| {
        view.backend
            .add_with(&world.url("plain.bin"), later())
            .unwrap();
        view.backend
            .add_with(
                "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=kept",
                later(),
            )
            .unwrap();
    });
    h.until("both rows", |h| h.rows().len() == 2);
    let torrent = h
        .rows()
        .into_iter()
        .find(|r| r.url.starts_with("magnet:"))
        .unwrap();
    h.select("plain.bin");
    assert!(
        !h.enabled(Command::AddTrackers),
        "no trackers for a plain download"
    );
    h.call("ui.select", serde_json::json!({ "ids": [torrent.id] }))
        .unwrap();
    assert!(h.enabled(Command::AddTrackers));
    h.run(Command::AddTrackers);
    h.until("Add trackers", |h| h.dialog_open("Add trackers"));

    h.type_text("gopher://nope.example");
    h.click("Add");
    h.until("the refusal", |h| h.shows_part("is not a tracker"));
    assert!(h.dialog_open("Add trackers"));
    h.view(|view| assert!(view.backend.row(torrent.id).unwrap().trackers.is_empty()));

    h.fill(
        "Tracker addresses, separated by spaces or commas. They are used from the torrent’s next start:",
        "udp://t.example:69 http://u.example/announce",
    );
    h.click("Add");
    h.until("the dialog to close", |h| !h.dialog_open("Add trackers"));
    h.until("the trackers kept", |h| {
        h.rows()
            .iter()
            .any(|r| r.id == torrent.id && r.trackers.len() == 2)
    });
}
