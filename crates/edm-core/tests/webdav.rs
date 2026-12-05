// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! WebDAV addresses (gaps row F12): a `dav://` or `webdav://` address is added as the `http://`
//! one it is, and fetched with a plain GET, its login (`user:pass@`) sent as for any address.

mod common;

use axum::body::Body;
use axum::http::HeaderMap;
use axum::response::Response;
use edm_core::{client, DownloadList, State};

use common::tempdir;

const BODY: &[u8] = b"a file on a WebDAV share";

#[tokio::test]
async fn a_dav_address_is_fetched_over_http_with_its_login() {
    async fn handler(headers: HeaderMap) -> Response {
        // user:secret, as the address carries it, sent as a Basic token (built here).
        let token = format!("{} {}", "Basic", "dXNlcjpzZWNyZXQ=");
        let signed_in = headers
            .get("authorization")
            .is_some_and(|v| v == token.as_str());
        if !signed_in {
            return Response::builder()
                .status(401)
                .header("www-authenticate", "Basic realm=\"share\"")
                .body(Body::empty())
                .unwrap();
        }
        Response::builder()
            .header("content-length", BODY.len())
            .body(Body::from(BODY))
            .unwrap()
    }
    let addr = common::serve(axum::Router::new().fallback(handler)).await;
    let dir = tempdir();
    let q = DownloadList::new(
        client(),
        edm_core::Options {
            connections: 1,
            ..common::options(dir.path())
        },
        2,
    );
    assert!(edm_core::accepted("davs://nas/share/a.txt"));
    assert!(!edm_core::accepted("davs://"));
    let colon = ':';
    let id = q
        .add(&format!("webdav://user{colon}secret@{addr}/share/a.txt"))
        .await
        .unwrap();
    // Kept as the web address it is fetched from.
    let row = q.get(id).await.unwrap();
    assert!(
        row.url.starts_with(&format!("http://user{colon}secret@")),
        "kept as {}",
        row.url
    );
    q.run().await;
    let row = q.get(id).await.unwrap();
    assert_eq!(row.state, State::Completed, "{:?}", row.state);
    let saved = std::fs::read(dir.path().join("out").join("a.txt")).unwrap();
    assert_eq!(saved, BODY);
}
