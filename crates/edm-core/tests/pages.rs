// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A link to a document that is itself a page — `notes.html`, `feed.xml` —
//! is that document; a watch page with no extension that is not YouTube is
//! refused (its video comes from the browser's caught player requests).
//!
//! One test at a time: the tests here share one server's state.

mod common;

use axum::routing::get;
use axum::Router;
use common::{options, serve, tempdir};

static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const PAGE: &str = "<!doctype html><title>notes</title><p>the page itself</p>";

async fn site() -> std::net::SocketAddr {
    let html = || async { ([("content-type", "text/html; charset=utf-8")], PAGE) };
    serve(
        Router::new()
            .route("/docs/notes.html", get(html))
            .route("/watch", get(html))
            .route("/view.php", get(html)),
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_named_as_a_document_is_saved() {
    let _turn = ONE_AT_A_TIME.lock().await;
    let addr = site().await;
    let dir = tempdir();
    let done = edm_core::download(
        &edm_core::client(),
        &format!("http://{addr}/docs/notes.html"),
        &options(dir.path()),
    )
    .await
    .unwrap();
    assert_eq!(std::fs::read(&done.path).unwrap(), PAGE.as_bytes());
    assert_eq!(done.path.file_name().unwrap(), "notes.html");

    // A watch page, with no extension or a script's, is not a document:
    // it is refused, not saved as its HTML.
    for watch in ["watch", "view.php?v=1"] {
        let dir = tempdir();
        let err = edm_core::download(
            &edm_core::client(),
            &format!("http://{addr}/{watch}"),
            &options(dir.path()),
        )
        .await
        .unwrap_err();
        assert!(
            err.to_string().contains("web page rather than the file"),
            "{watch}: the words the window asks about (B40): {err}"
        );
        // Said yes to, it is saved as the page it is.
        let dir = tempdir();
        let mut yes = options(dir.path());
        yes.accept_page = true;
        let done = edm_core::download(&edm_core::client(), &format!("http://{addr}/{watch}"), &yes)
            .await
            .unwrap();
        assert_eq!(std::fs::read(&done.path).unwrap(), PAGE.as_bytes());
        let name = done.path.file_name().unwrap().to_string_lossy().to_string();
        assert!(name.ends_with(".html"), "{watch}: saved as {name}");
    }
}

/// A page the browser's panel handed over for its video (media asked for), on a site EDM does
/// not read: refused in words that say why and what to do, not as an expired link (which
/// would leave the row waiting for a hand-off that never comes) and not as a page to save.
#[tokio::test(flavor = "multi_thread")]
async fn a_page_handed_over_for_its_video_is_refused_in_words_not_as_an_expired_link() {
    let _turn = ONE_AT_A_TIME.lock().await;
    let addr = site().await;
    let dir = tempdir();
    let mut media = options(dir.path());
    media.media = true;
    let err = edm_core::download(&edm_core::client(), &format!("http://{addr}/watch"), &media)
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), edm_core::PAGE_NOT_READ);
    assert!(!err.link_expired(), "{err}");
    assert!(
        !err.to_string().contains("web page rather than the file"),
        "the window would ask to save it as a page: {err}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_named_as_a_document_behind_a_referrer_is_fetched_by_dm() {
    /* A page served only to a request naming its referrer is fetched by
     * EDM's own client with the referrer it was handed. */
    use axum::http::{HeaderMap, StatusCode};
    let _turn = ONE_AT_A_TIME.lock().await;
    let dir = tempdir();
    const PAGE_URL: &str = "http://example.test/reports";
    let gated = |headers: HeaderMap| async move {
        if headers.get("referer").and_then(|r| r.to_str().ok()) != Some(PAGE_URL) {
            return (StatusCode::FORBIDDEN, [("content-type", "text/html")], "no").into_response();
        }
        ([("content-type", "text/html; charset=utf-8")], PAGE).into_response()
    };
    use axum::response::IntoResponse;
    let addr = serve(Router::new().route("/docs/report.html", get(gated))).await;

    let downloads = dir.path().join("downloads");
    let done = edm_core::download(
        &edm_core::client(),
        &format!("http://{addr}/docs/report.html"),
        &edm_core::Options {
            referrer: Some(PAGE_URL.into()),
            ..options(&downloads)
        },
    )
    .await
    .unwrap();
    assert_eq!(std::fs::read(&done.path).unwrap(), PAGE.as_bytes());
}

/// Another site's page that names its video: with "Video pages" on, the video is fetched under the
/// page's title, with the page as its referrer and the cookie the page set; with it off, the page
/// is a page.
#[tokio::test(flavor = "multi_thread")]
async fn off_a_page_is_a_page() {
    use axum::http::{HeaderMap, StatusCode};
    use axum::response::IntoResponse;
    use edm_core::connectors::rpc::{Hello, Network, PROTOCOL};
    use edm_core::connectors::{self, Chosen, Connectors};
    let _turn = ONE_AT_A_TIME.lock().await;
    const CLIP: &[u8] = b"the clip's own bytes";
    const CLIP_PAGE: &str = r#"<!doctype html><meta property="og:title" content="A clip">
        <meta property="og:image" content="/a.jpg"><video src="/files/42.mp4"></video>"#;
    let page = || async {
        let headers = [
            ("content-type", "text/html"),
            ("set-cookie", "seen=1; Path=/"),
        ];
        (headers, CLIP_PAGE)
    };
    let clip = |headers: HeaderMap| async move {
        let sent = |name| {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
        };
        if !sent("referer").ends_with("/clip") || sent("cookie") != "seen=1" {
            return StatusCode::FORBIDDEN.into_response();
        }
        ([("content-type", "video/mp4")], CLIP).into_response()
    };
    let site = Router::new()
        .route("/clip", get(page))
        .route("/files/42.mp4", get(clip));
    let url = format!("http://{}/clip", serve(site).await);
    connectors::set_linked("edm.video", edm_connector_video::linked);

    let home = tempdir();
    let hello = Hello {
        protocol: PROTOCOL,
        edm: "0".into(),
        locale: "en".into(),
        data_dir: String::new(),
        network: Network::default(),
    };
    let statuses = tokio::sync::mpsc::unbounded_channel().0;
    let all = std::sync::Arc::new(Connectors::new(home.path().into(), hello, statuses));
    all.put_in_force();
    let switch = |enabled| {
        let shipped = connectors::found(connectors::manifest::WITH_EDM, home.path());
        let chosen = shipped.into_iter().map(|found| Chosen {
            found,
            enabled,
            cookies: false,
            settings: Vec::new(),
            place: None,
        });
        all.set(chosen.collect());
    };
    let list = || edm_core::videopage::list_choices_previewed(&url, None, None, None);

    switch(true);
    let dir = tempdir();
    let done = edm_core::download(&edm_core::client(), &url, &options(dir.path()))
        .await
        .unwrap();
    assert_eq!(std::fs::read(&done.path).unwrap(), CLIP);
    assert_eq!(done.path.file_name().unwrap(), "A clip.mp4");
    let card = list().await.unwrap().1.unwrap();
    assert_eq!(card.title, "A clip");
    assert!(card.thumbnail.unwrap().ends_with("/a.jpg"));

    switch(false);
    let dir = tempdir();
    let err = edm_core::download(&edm_core::client(), &url, &options(dir.path()))
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("web page rather than the file"),
        "{err}"
    );
    assert_eq!(list().await.unwrap(), (Vec::new(), None));
}
