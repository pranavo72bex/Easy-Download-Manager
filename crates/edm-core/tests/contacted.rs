// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A download notes the host it asked, for View › What EDM connected to… (gaps row H25): the
//! name alone and how many times, never the address or the path.

mod common;

use edm_core::{client, DownloadList};

use common::tempdir;

#[tokio::test]
async fn a_download_notes_the_host_it_asked_and_nothing_more() {
    let app = axum::Router::new().route(
        "/files/note-me.bin",
        axum::routing::get(|| async { vec![7u8; 4096] }),
    );
    let address = common::serve(app).await;
    let dir = tempdir();
    let queue = DownloadList::new(client(), common::options(dir.path()), 1);
    let id = queue
        .add(&format!("http://{address}/files/note-me.bin"))
        .await
        .unwrap();
    queue.run().await;
    assert_eq!(
        queue.get(id).await.unwrap().state,
        edm_core::State::Completed
    );

    let host = address.ip().to_string();
    let noted = edm_core::contacted::recent();
    let found = noted.iter().find(|c| c.host == host);
    assert!(found.is_some_and(|c| c.requests >= 1), "{noted:?}");
    assert!(
        noted.iter().all(|c| !c.host.contains("note-me")),
        "a path was kept: {noted:?}"
    );
}
