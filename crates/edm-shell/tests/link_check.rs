// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The link check (gaps row C4a): each link said Online, Offline, Needs sign-in or Busy.

use axum::http::StatusCode;
use axum::routing::get;
use edm_shell::lists::{check_links, Health};

#[tokio::test]
async fn each_link_is_said_online_offline_sign_in_or_busy() {
    let app = axum::Router::new()
        .route("/file.zip", get(|| async { "twelve bytes" }))
        .route("/gone", get(|| async { StatusCode::NOT_FOUND }))
        .route("/removed", get(|| async { StatusCode::GONE }))
        .route("/private", get(|| async { StatusCode::UNAUTHORIZED }))
        .route("/forbidden", get(|| async { StatusCode::FORBIDDEN }))
        .route(
            "/slow-down",
            get(|| async { StatusCode::TOO_MANY_REQUESTS }),
        )
        .route("/busy", get(|| async { StatusCode::SERVICE_UNAVAILABLE }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    // A port nobody listens on: as a host that does not answer.
    let closed = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let nobody = closed.local_addr().unwrap();
    drop(closed);

    let at = |path: &str| format!("http://{addr}{path}");
    let links = vec![
        at("/file.zip"),
        at("/gone"),
        at("/removed"),
        at("/private"),
        at("/forbidden"),
        at("/slow-down"),
        at("/busy"),
        format!("http://{nobody}/x.zip"),
    ];
    let client = edm_core::client();
    let said = check_links(&client, &links, 3).await;
    assert_eq!(
        said,
        vec![
            Health::Online {
                name: "file.zip".into(),
                size: Some(12)
            },
            Health::Offline,
            Health::Offline,
            Health::NeedsSignIn,
            Health::NeedsSignIn,
            Health::Busy,
            Health::Busy,
            Health::Offline,
        ]
    );
}
