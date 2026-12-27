// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A finished file's SHA-256 is kept on its row, worked out just after it says Completed,
//! so a check years later can say whether the file changed.

use std::time::Duration;

use axum::routing::get;
use edm_core::{client, Checksum, DownloadList, State};
use sha2::{Digest, Sha256, Sha512};

mod common;
use common::{options, serve, tempdir};

#[tokio::test]
async fn a_finished_files_digest_is_kept_on_its_row() {
    kept_with(|_| None).await;
}

/// Checked against its SHA-256 that digest is kept; against another hash, still the SHA-256.
#[tokio::test]
async fn a_checked_files_sha256_is_kept_whatever_it_was_checked_with() {
    kept_with(|body| Checksum::parse(&hex(&Sha256::digest(body)))).await;
    kept_with(|body| Checksum::parse(&hex(&Sha512::digest(body)))).await;
}

fn hex(digest: &[u8]) -> String {
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

async fn kept_with(given: impl Fn(&[u8]) -> Option<Checksum>) {
    let body: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
    let served = body.clone();
    let addr = serve(axum::Router::new().route(
        "/kept.bin",
        get(move || {
            let body = served.clone();
            async move { body }
        }),
    ))
    .await;
    let dir = tempdir();
    let q = DownloadList::new(client(), options(dir.path()), 1);
    let id = q.add(&format!("http://{addr}/kept.bin")).await.unwrap();
    let given = given(&body);
    let checked = given.is_some();
    q.set_checksum(id, given).await;
    q.run().await;
    let row = q.get(id).await.unwrap();
    assert_eq!(row.state, State::Completed, "{row:?}");
    assert_eq!(row.verified, checked);
    let wanted = hex(&Sha256::digest(&body));
    let began = std::time::Instant::now();
    let kept = loop {
        if let Some(kept) = q.get(id).await.and_then(|r| r.kept_sha256.clone()) {
            break kept;
        }
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "no digest kept on the row"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(kept, wanted);

    if checked {
        return;
    }
    // Finished in the usual way, a row has no block of its own for what few rows have.
    let row = q.get(id).await.unwrap();
    let read: edm_core::Entry =
        serde_json::from_str(&serde_json::to_string(&row).unwrap()).unwrap();
    assert!(std::sync::Arc::ptr_eq(&row.rare, &read.rare));
}
