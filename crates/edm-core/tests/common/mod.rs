// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What every integration test needs to stand a download up.
//!
//! `Options` gained four fields in one round of work, and each one had to be
//! added to four test files or four test binaries stopped compiling. The
//! server boilerplate had spread the same way.

#![allow(dead_code)] // each test binary uses a different part of this

#[allow(unused_imports)] // as above: not every test binary asks for a secret
pub use edm_test_support::secrets;

use std::net::SocketAddr;
use std::path::Path;

use edm_core::{Categories, Control, Limiter, Options};

/// The options a test downloads with, and the one place a new field is added.
pub fn options(dir: &Path) -> Options {
    Options {
        connections: 8,
        control: Control::new(),
        dest_dir: dir.join("out"),
        parts_dir: dir.join("parts"),
        limiter: Limiter::unlimited(),
        categories: Categories::default(),
        checksum: None,
        quality: edm_core::Quality::Best,
        sound: None,
        span: None,
        shape: None,
        mp3: false,
        gif: false,
        media: false,
        referrer: None,
        proxy: None,
        container: None,
        attempts: 5,
        host_limits: Vec::new(),
        auto_connections: false,
        slices_by_size: false,
        proxy_bypass: Vec::new(),
        subtitles: false,
        room: Default::default(),
        remux: false,
        server_dates: false,
        retry_wait: 0,
        record_limit: None,
        same_files: None,
        frame_rate: None,
        caption: None,
        format: None,
        sign_in: None,
        save_name: None,
        accept_page: false,
        signature_keys: Vec::new(),
        // On loopback only: no DHT or local discovery, which would announce
        // this computer to the public network from a test.
        torrent: edm_core::TorrentOptions {
            no_public_discovery: true,
            dht_nodes: None,
            ..Default::default()
        },
        system_proxy: false,
        title_hint: None,
    }
}

/// A temporary directory that cleans up after itself.
pub fn tempdir() -> tempfile::TempDir {
    // A throw-away home leaves nothing in the person's own store of secrets.
    std::env::set_var("EDM_NO_SECRET_STORE", "1");
    tempfile::tempdir().expect("a temporary directory")
}

/// Serves a router on a port the OS picks, so tests can run at once.
pub async fn serve(app: axum::Router) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    addr
}

/// `address` with a login on it, set through the URL rather than written
/// into it: an address with a login spelled out reads to a secret scanner
/// as a leaked credential, made-up as these are.
pub fn with_login(address: &str, user: &str, password: &str) -> String {
    let mut url = url::Url::parse(address).expect("a test address");
    url.set_username(user).expect("a host to sign in to");
    url.set_password(Some(password))
        .expect("a host to sign in to");
    url.to_string()
}
