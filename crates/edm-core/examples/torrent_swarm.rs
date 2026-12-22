// Copyright (C) 2026 pranav.jha and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A hermetic torrent swarm on loopback, for recording the README's torrent
//! download GIF. One seeder and one tracker, both on `127.0.0.1`, so nothing
//! reaches the public network.
//!
//!     cargo run -p edm-core --example torrent_swarm
//!
//! Prints one line of JSON (`{"torrent": <path>, "magnet": <url>}`) and stays
//! alive until killed, seeding the small payload file it made.

use std::io::Write as _;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::time::Duration;

use axum::{body::Bytes, routing::get, Router};
use edm_torrent::metainfo;
use librqbit::{
    AddTorrent, AddTorrentOptions, CreateTorrentOptions, ListenerMode, ListenerOptions, Session,
    SessionOptions,
};
use serde_json::json;
use tokio::net::TcpListener as TokioTcpListener;

fn free_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn tracker(peer: SocketAddr) -> SocketAddr {
    let announce = move || {
        let ip = match peer.ip() {
            std::net::IpAddr::V4(v4) => v4.octets(),
            _ => unreachable!("the swarm binds v4"),
        };
        let mut compact = ip.to_vec();
        compact.extend_from_slice(&peer.port().to_be_bytes());
        async move {
            // d8:completei1e10:incompletei0e8:intervali60e5:peers6:<ip><port>e
            let mut body = b"d8:completei1e10:incompletei0e8:intervali60e5:peers6:".to_vec();
            body.extend_from_slice(&compact);
            body.push(b'e');
            Bytes::from(body)
        }
    };
    let listener = TokioTcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();
    let app = Router::new().route("/announce", get(announce));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    addr
}

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    // A small payload the seeder serves; large enough that its bar visibly
    // fills while it downloads.
    let dir = tempfile::tempdir().unwrap();
    let payload = dir.path().join("payload.bin");
    std::fs::write(
        &payload,
        (0..4 * 1024 * 1024)
            .map(|i| (i * 7 % 251) as u8)
            .collect::<Vec<u8>>(),
    )
    .unwrap();

    let seed_addr = SocketAddr::from((Ipv4Addr::LOCALHOST, free_port()));
    let tracker_addr = tracker(seed_addr).await;
    let announce = format!("http://{tracker_addr}/announce");

    let torrent = librqbit::create_torrent(
        dir.path(),
        CreateTorrentOptions {
            name: Some("payload"),
            trackers: vec![announce.clone()],
            piece_length: Some(32 * 1024),
        },
        &librqbit::spawn_utils::BlockingSpawner::new(1),
    )
    .await
    .expect("create torrent");
    let torrent_bytes = torrent.as_bytes().expect("torrent bytes");

    let magnet = metainfo(&torrent_bytes)
        .map(|m| m.magnet())
        .unwrap_or_else(|_| format!("magnet:?xt=urn:btih:unknown&tr={announce}"));

    let torrent_path = dir.path().join("payload.torrent");
    std::fs::write(&torrent_path, &torrent_bytes).unwrap();

    // The seeder: DHT off, fixed loopback port, seeding the file on disk.
    let seeder = Session::new_with_opts(
        dir.path().to_path_buf(),
        SessionOptions {
            dht: None,
            disable_local_service_discovery: true,
            persistence: None,
            listen: Some(ListenerOptions {
                mode: ListenerMode::TcpOnly,
                listen_addr: seed_addr,
                ..Default::default()
            }),
            ..Default::default()
        },
    )
    .await
    .expect("seeder session");
    seeder
        .add_torrent(
            AddTorrent::TorrentFileBytes(torrent_bytes),
            Some(AddTorrentOptions {
                overwrite: true,
                output_folder: Some(dir.path().to_string_lossy().into_owned()),
                ..Default::default()
            }),
        )
        .await
        .expect("seed the torrent");

    println!(
        "{}",
        json!({ "torrent": torrent_path.display().to_string(), "magnet": magnet })
    );
    std::io::stdout().flush().unwrap();

    // Stay alive until the recorder kills us.
    tokio::time::sleep(Duration::from_secs(3600)).await;
}
