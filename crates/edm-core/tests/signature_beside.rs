// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A signature published beside a file (`EDM.zip.minisig`) is checked against the key the
//! person keeps for the site (gaps row H4): a match passes, a mismatch fails the download and
//! leaves no file, a site with no key kept or a file with no signature beside it is let be.

mod common;

use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::State;
use axum::http::{StatusCode, Uri};
use axum::response::Response;
use base64::Engine as _;
use edm_core::signature::{parse_site_keys, SiteKey};
use edm_core::{client, DownloadList, State as DownloadState};
use ring::signature::{Ed25519KeyPair, KeyPair};

use common::tempdir;

const FILE: &[u8] = b"the release, as the publisher made it";

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn pair() -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap()
}

/// The key as a `.pub` file's base64 line.
fn key_line() -> String {
    let mut raw = b"Ed".to_vec();
    raw.extend_from_slice(&[1u8; 8]);
    raw.extend_from_slice(pair().public_key().as_ref());
    b64(&raw)
}

/// A signify-style signature file over `content`.
fn signature_over(content: &[u8]) -> String {
    let mut raw = b"Ed".to_vec();
    raw.extend_from_slice(&[1u8; 8]);
    raw.extend_from_slice(pair().sign(content).as_ref());
    format!("untrusted comment: signature\n{}\n", b64(&raw))
}

#[derive(Clone)]
struct Site {
    signature: Option<String>,
    asked: Arc<Mutex<Vec<String>>>,
}

async fn handler(State(site): State<Site>, uri: Uri) -> Response {
    site.asked.lock().unwrap().push(uri.path().to_owned());
    let body = match uri.path() {
        "/rel/EDM.zip" => Some(FILE.to_vec()),
        "/rel/EDM.zip.minisig" => site.signature.clone().map(String::into_bytes),
        _ => None,
    };
    match body {
        Some(body) => Response::builder()
            .header("content-type", "application/octet-stream")
            .body(Body::from(body))
            .unwrap(),
        None => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("not found"))
            .unwrap(),
    }
}

/// The file downloaded through a queue with `keys` kept, the signature the server publishes
/// (if any) and the paths it was asked for.
async fn fetched(
    signature: Option<String>,
    keys: Vec<SiteKey>,
) -> (edm_core::Entry, std::path::PathBuf, Vec<String>) {
    let site = Site {
        signature,
        asked: Arc::default(),
    };
    let addr = common::serve(
        axum::Router::new()
            .fallback(handler)
            .with_state(site.clone()),
    )
    .await;
    let dir = tempdir();
    let q = DownloadList::new(
        client(),
        edm_core::Options {
            signature_keys: keys,
            ..common::options(dir.path())
        },
        1,
    );
    let id = q.add(&format!("http://{addr}/rel/EDM.zip")).await.unwrap();
    q.run().await;
    let row = q.get(id).await.unwrap();
    let saved = dir.path().join("out/EDM.zip");
    // Kept for the caller to look at: the folder goes with the test's end.
    let asked = site.asked.lock().unwrap().clone();
    std::mem::forget(dir);
    (row, saved, asked)
}

fn kept() -> Vec<SiteKey> {
    parse_site_keys(&format!("# mine\n127.0.0.1 {}\n", key_line()))
}

#[tokio::test]
async fn a_file_signed_by_the_key_kept_is_kept() {
    let (row, saved, asked) = fetched(Some(signature_over(FILE)), kept()).await;
    assert_eq!(row.state, DownloadState::Completed, "{:?}", row.state);
    assert_eq!(std::fs::read(saved).unwrap(), FILE);
    assert!(asked.iter().any(|p| p.ends_with(".minisig")), "{asked:?}");
}

#[tokio::test]
async fn a_file_that_does_not_match_its_signature_fails_and_is_not_left() {
    let (row, saved, _) = fetched(Some(signature_over(b"another file")), kept()).await;
    match &row.state {
        DownloadState::Failed(why) => assert!(
            why.contains("signature") && why.contains("127.0.0.1"),
            "{why}"
        ),
        other => panic!("a file that failed its signature was {other:?}"),
    }
    assert!(!saved.exists(), "a file known to be wrong was left");
}

#[tokio::test]
async fn a_signature_by_another_key_fails_the_download() {
    let mut raw = b"Ed".to_vec();
    raw.extend_from_slice(&[9u8; 8]);
    raw.extend_from_slice(pair().sign(FILE).as_ref());
    let other = format!("untrusted comment: x\n{}\n", b64(&raw));
    let (row, saved, _) = fetched(Some(other), kept()).await;
    assert!(
        matches!(&row.state, DownloadState::Failed(why) if why.contains("another key")),
        "{:?}",
        row.state
    );
    assert!(!saved.exists());
}

#[tokio::test]
async fn no_key_kept_for_the_site_asks_for_no_signature() {
    let elsewhere = parse_site_keys(&format!("example.test {}\n", key_line()));
    let (row, saved, asked) = fetched(Some(signature_over(b"another file")), elsewhere).await;
    assert_eq!(row.state, DownloadState::Completed);
    assert!(saved.exists());
    assert!(!asked.iter().any(|p| p.contains("minisig")), "{asked:?}");
}

#[tokio::test]
async fn a_file_with_no_signature_beside_it_is_let_be() {
    let (row, saved, _) = fetched(None, kept()).await;
    assert_eq!(row.state, DownloadState::Completed, "{:?}", row.state);
    assert!(saved.exists());
}
