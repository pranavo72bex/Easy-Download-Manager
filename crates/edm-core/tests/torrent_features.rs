// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Every torrent feature against a swarm on loopback: magnets, a torrent of
//! several files, checksums, progress and the speed limit, pause and resume,
//! category folders, the queue, and two torrents at once.

use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use edm_core::download_torrent;
use edm_core::{client, Categories, Control, DownloadList, Limiter, State};
use edm_core::{Options, Update};
use librqbit::spawn_utils::BlockingSpawner;
use librqbit::{
    AddTorrent, AddTorrentOptions, ConnectionOptions, CreateTorrentOptions, ListenerMode,
    ListenerOptions, PeerConnectionOptions, Session, SessionOptions,
};

mod common;
use common::{serve, tempdir};

fn free_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// The one test that times a download runs alone: eight swarms starting
/// beside it took half the machine, and 4 MB at 512 KB/s came in past its
/// bound one run in two. The others share.
static TIMING: tokio::sync::RwLock<()> = tokio::sync::RwLock::const_new(());

async fn tracker_returning(peer: SocketAddr) -> SocketAddr {
    use axum::{extract::State, routing::get, Router};
    async fn announce(State(peer): State<SocketAddr>) -> axum::body::Bytes {
        let std::net::IpAddr::V4(v4) = peer.ip() else {
            unreachable!()
        };
        let mut body = b"d8:completei1e10:incompletei0e8:intervali60e5:peers6:".to_vec();
        body.extend_from_slice(&v4.octets());
        body.extend_from_slice(&peer.port().to_be_bytes());
        body.push(b'e');
        body.into()
    }
    serve(
        Router::new()
            .route("/announce", get(announce))
            .with_state(peer),
    )
    .await
}

struct Swarm {
    _seed: tempfile::TempDir,
    session: std::sync::Arc<Session>,
    /// Where the seeder takes peers.
    seeder: SocketAddr,
    torrent_url: String,
    magnet: String,
}

impl Swarm {
    /// The seeder gone: its session stopped, so it takes no peer. Dropping
    /// the swarm does not do it, as librqbit's tasks keep the session going.
    async fn stop_seeding(&self) {
        self.session.stop().await;
    }
}

/// A seeder and tracker on loopback serving `files` under `name`.
async fn swarm(name: &str, files: &[(&str, Vec<u8>)]) -> Swarm {
    swarm_with(name, files, false, 0..0).await
}

/// [`swarm`], its seeder taking only encrypted connections where
/// `encrypted_only` says (as clients set to require encryption do), and without the pieces of
/// its first file that `lacks` touches.
async fn swarm_with(
    name: &str,
    files: &[(&str, Vec<u8>)],
    encrypted_only: bool,
    lacks: std::ops::Range<usize>,
) -> Swarm {
    let seed = tempdir();
    let root = if files.len() == 1 {
        seed.path().to_path_buf()
    } else {
        seed.path().join(name)
    };
    std::fs::create_dir_all(&root).unwrap();
    for (f, bytes) in files {
        std::fs::write(root.join(f), bytes).unwrap();
    }
    let source = if files.len() == 1 {
        root.join(files[0].0)
    } else {
        root.clone()
    };
    // The seeder's port: one found free and let go can be taken before the session binds it
    // (Windows said "forbidden by its access permissions", os error 10013, in a whole
    // workspace run), so a refused bind tries another, at most five times.
    let mut tries = 0;
    let (addr, session) = loop {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, free_port()));
        let made = Session::new_with_opts(
            seed.path().to_path_buf(),
            SessionOptions {
                dht: None,
                disable_local_service_discovery: true,
                persistence: None,
                listen: Some(ListenerOptions {
                    mode: ListenerMode::TcpOnly,
                    listen_addr: addr,
                    ..Default::default()
                }),
                connect: Some(ConnectionOptions {
                    peer_opts: Some(PeerConnectionOptions {
                        require_encryption: encrypted_only,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )
        .await;
        match made {
            Ok(session) => break (addr, session),
            Err(e) if tries < 4 => {
                tries += 1;
                eprintln!("the seeder could not listen on {addr} ({e:#}); another port");
            }
            Err(e) => panic!("the seeder could not listen: {e:#}"),
        }
    };
    let tracker = tracker_returning(addr).await;
    let announce = format!("http://{tracker}/announce");
    let torrent = librqbit::create_torrent(
        &source,
        CreateTorrentOptions {
            name: Some(name),
            trackers: vec![announce.clone()],
            piece_length: Some(32 * 1024),
        },
        &BlockingSpawner::new(1),
    )
    .await
    .unwrap();
    let bytes = torrent.as_bytes().unwrap();
    let magnet = format!(
        "magnet:?xt=urn:btih:{}&dn={name}&tr={}",
        torrent.info_hash().as_string(),
        urlencode(&announce)
    );
    let mut has = files[0].1.clone();
    has[lacks].fill(0);
    std::fs::write(root.join(files[0].0), has).unwrap();
    let out_folder = if files.len() == 1 {
        seed.path().to_path_buf()
    } else {
        root.clone()
    };
    session
        .add_torrent(
            AddTorrent::TorrentFileBytes(bytes.clone()),
            Some(AddTorrentOptions {
                overwrite: true,
                output_folder: Some(out_folder.to_str().unwrap().to_owned()),
                ..Default::default()
            }),
        )
        .await
        .unwrap();
    let url = {
        use axum::{routing::get, Router};
        let b = bytes.clone();
        let a = serve(Router::new().route(
            "/t.torrent",
            get(move || {
                let b = b.clone();
                async move { axum::body::Bytes::from(b.to_vec()) }
            }),
        ))
        .await;
        format!("http://{a}/t.torrent")
    };
    Swarm {
        _seed: seed,
        session,
        seeder: addr,
        torrent_url: url,
        magnet,
    }
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'-' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn options(dir: &Path) -> Options {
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
        same_files: None,
        connectors: Some(common::connectors(dir)),
        target: None,
        connector: None,
        picked: None,
        frame_rate: None,
        caption: None,
        format: None,
        sign_in: None,
        save_name: None,
        accept_page: false,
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

fn bytes(n: usize, seed: u8) -> Vec<u8> {
    (0..n)
        .map(|i| {
            (i as u32)
                .wrapping_mul(2654435761)
                .wrapping_add(seed as u32) as u8
        })
        .collect()
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                out.extend(files_under(&e.path()))
            } else {
                out.push(e.path())
            }
        }
    }
    out
}

#[tokio::test(flavor = "multi_thread")]
async fn magnet_link_downloads_from_the_swarm() {
    let _shared = TIMING.read().await;
    let data = bytes(512 * 1024, 1);
    let s = swarm("magnet.bin", &[("magnet.bin", data.clone())]).await;
    let dir = tempdir();
    let done = tokio::time::timeout(
        Duration::from_secs(60),
        download_torrent(&client(), &s.magnet, &options(dir.path()), None),
    )
    .await
    .expect("timeout")
    .expect("magnet failed");
    assert_eq!(std::fs::read(&done.path).unwrap(), data);
    println!("VERIFY magnet: {} byte-exact", done.path.display());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_torrent_of_several_files_lands_as_a_folder() {
    let _shared = TIMING.read().await;
    let a = bytes(300 * 1024, 2);
    let b = bytes(70 * 1024, 3);
    let s = swarm("album", &[("one.bin", a.clone()), ("two.bin", b.clone())]).await;
    let dir = tempdir();
    let done = tokio::time::timeout(
        Duration::from_secs(60),
        download_torrent(&client(), &s.torrent_url, &options(dir.path()), None),
    )
    .await
    .expect("timeout")
    .expect("multi-file failed");
    assert!(done.path.is_dir(), "{:?}", done.path);
    assert_eq!(std::fs::read(done.path.join("one.bin")).unwrap(), a);
    assert_eq!(std::fs::read(done.path.join("two.bin")).unwrap(), b);
    assert!(
        files_under(&dir.path().join("parts")).is_empty(),
        "staging left behind"
    );
    println!(
        "VERIFY multi-file: folder {} with both files byte-exact",
        done.path.display()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_checksum_is_checked_and_a_wrong_one_fails_and_removes() {
    let _shared = TIMING.read().await;
    use sha2::Digest;
    let data = bytes(200 * 1024, 4);
    let s = swarm("sum.bin", &[("sum.bin", data.clone())]).await;
    let good: String = sha2::Sha256::digest(&data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let dir = tempdir();
    let mut o = options(dir.path());
    o.checksum = edm_core::Checksum::parse(&good);
    let done = download_torrent(&client(), &s.torrent_url, &o, None)
        .await
        .expect("good sum failed");
    assert!(done.verified);
    let dir2 = tempdir();
    let mut o = options(dir2.path());
    o.checksum = edm_core::Checksum::parse(&"0".repeat(64));
    let err = download_torrent(&client(), &s.torrent_url, &o, None)
        .await
        .expect_err("a wrong sum passed");
    assert!(
        files_under(&dir2.path().join("out")).is_empty(),
        "the wrong file was kept"
    );
    println!(
        "VERIFY checksum: right one verified; wrong one failed ({err}) and the file was removed"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_checksum_on_several_files_fails_rather_than_going_unchecked() {
    let _shared = TIMING.read().await;
    let s = swarm(
        "tree",
        &[("a.bin", bytes(40_000, 5)), ("b.bin", bytes(40_000, 6))],
    )
    .await;
    let dir = tempdir();
    let mut o = options(dir.path());
    o.checksum = edm_core::Checksum::parse(&"a".repeat(64));
    let err = download_torrent(&client(), &s.torrent_url, &o, None)
        .await
        .expect_err("unchecked");
    // Refused before the tree was fetched, and nothing of it left staged
    // for a Retry that could only fail again.
    fn fetched(dir: &std::path::Path) -> u64 {
        std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| {
                        let path = e.path();
                        if path.is_dir() {
                            fetched(&path)
                        } else {
                            std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0)
                        }
                    })
                    .sum()
            })
            .unwrap_or(0)
    }
    assert_eq!(
        fetched(dir.path()),
        0,
        "the tree was fetched before refusing"
    );
    println!("VERIFY checksum on a tree: refused ({err})");
}

#[tokio::test(flavor = "multi_thread")]
async fn progress_is_reported_and_the_speed_limit_holds() {
    let _alone = TIMING.write().await;
    let data = bytes(4 * 1024 * 1024, 7);
    let s = swarm("slow.bin", &[("slow.bin", data.clone())]).await;
    let dir = tempdir();
    let mut o = options(dir.path());
    o.limiter = Limiter::new(512 * 1024);
    let (tx, mut rx) = tokio::sync::mpsc::channel(256);
    let started = Instant::now();
    let run = tokio::spawn({
        let url = s.torrent_url.clone();
        async move { download_torrent(&client(), &url, &o, Some(tx)).await }
    });
    let (mut named, mut samples, mut last) = (None, 0, 0u64);
    // The swarm with each sample: the seeder connected, among the peers known.
    let mut swarm: Option<edm_core::Swarm> = None;
    let mut most_connected = 0;
    while let Some(u) = rx.recv().await {
        match u {
            Update::Named { name, .. } => named = Some(name),
            Update::Progress(p) => {
                samples += 1;
                assert!(p.downloaded >= last, "progress went back");
                last = p.downloaded;
            }
            Update::Swarm(s) => {
                assert!(s.known >= s.connected, "fewer known than connected: {s:?}");
                most_connected = most_connected.max(s.connected);
                swarm = Some(s);
            }
            _ => {}
        }
    }
    assert!(swarm.is_some(), "no swarm was reported");
    assert!(
        most_connected >= 1,
        "the seeder was never counted as connected"
    );
    let done = run.await.unwrap().expect("limited torrent failed");
    let took = started.elapsed();
    assert_eq!(std::fs::read(&done.path).unwrap(), data);
    assert_eq!(named.as_deref(), Some("slow.bin"));
    assert!(samples >= 3, "only {samples} progress samples");
    // About seven seconds, a first second's allowance aside. Set afresh
    // twice a second, the engine's limit ran at three times its share and
    // this took under three; held to half the
    // ceiling with nothing else downloading, it took about fifteen.
    assert!(
        took >= Duration::from_secs(6),
        "4 MB at 512 KB/s took only {took:?}"
    );
    assert!(
        took <= Duration::from_secs(12),
        "4 MB at 512 KB/s took {took:?}: held below the ceiling"
    );
    println!("VERIFY progress+limit: named, {samples} samples, 4 MB at 512 KB/s took {took:.1?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_paused_torrent_resumes_from_its_files_on_disk() {
    let _shared = TIMING.read().await;
    let data = bytes(3 * 1024 * 1024, 8);
    let s = swarm("pause.bin", &[("pause.bin", data.clone())]).await;
    let dir = tempdir();
    let mut o = options(dir.path());
    o.limiter = Limiter::new(1024 * 1024);
    let control = o.control.clone();
    let first = tokio::spawn({
        let url = s.torrent_url.clone();
        let o = o.clone();
        async move { download_torrent(&client(), &url, &o, None).await }
    });
    tokio::time::sleep(Duration::from_millis(1500)).await;
    control.pause();
    let paused = first.await.unwrap();
    assert!(matches!(paused, Err(edm_core::Error::Paused)), "{paused:?}");
    let staged: u64 = files_under(&dir.path().join("parts"))
        .iter()
        .map(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
        .sum();
    assert!(
        files_under(&dir.path().join("out")).is_empty(),
        "a half file sits in the download folder"
    );
    let mut o2 = options(dir.path());
    o2.limiter = Limiter::unlimited();
    let started = Instant::now();
    let done = download_torrent(&client(), &s.torrent_url, &o2, None)
        .await
        .expect("resume failed");
    assert_eq!(std::fs::read(&done.path).unwrap(), data);
    println!("VERIFY pause/resume: paused with {staged} bytes staged (nothing in the download folder), resumed and finished byte-exact in {:.1?}", started.elapsed());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_single_file_torrent_is_sorted_into_its_category_folder() {
    let _shared = TIMING.read().await;
    let data = bytes(100 * 1024, 9);
    let s = swarm("clip.mp4", &[("clip.mp4", data.clone())]).await;
    let dir = tempdir();
    let mut o = options(dir.path());
    o.categories = Categories {
        enabled: true,
        ..Categories::default()
    };
    let done = download_torrent(&client(), &s.torrent_url, &o, None)
        .await
        .expect("sorted failed");
    assert_eq!(
        done.path,
        dir.path().join("out").join("Videos").join("clip.mp4"),
        "{:?}",
        done.path
    );
    println!("VERIFY category: {}", done.path.display());
}

/// `fixtures/queue-0.10.7`: what EDM 0.10.7 left of this torrent, paused with its first half.
#[tokio::test(flavor = "multi_thread")]
async fn a_row_from_the_last_release_goes_on() {
    let _shared = TIMING.read().await;
    let half = 64 * 1024;
    let data = bytes(2 * half, 31);
    // The seeder has the other half only: the first can come from the staged bytes alone.
    let s = swarm_with("half.bin", &[("half.bin", data.clone())], false, 0..half).await;
    let left = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/queue-0.10.7");
    let dir = tempdir();
    let (store, staged) = (dir.path().join("queue.json"), dir.path().join("parts/1"));
    std::fs::create_dir_all(&staged).unwrap();
    std::fs::copy(left.join("parts/1/half.bin"), staged.join("half.bin")).unwrap();
    let home = dir.path().to_str().unwrap().replace('\\', "/");
    let rows = std::fs::read_to_string(left.join("queue.json")).unwrap();
    let rows = rows.replace("{HOME}", &home).replace("{MAGNET}", &s.magnet);
    std::fs::write(&store, rows).unwrap();

    let q = DownloadList::new(client(), options(dir.path()), 1);
    q.set_connectors(common::connectors(dir.path()));
    q.persist_to(store).await;
    q.resume(1).await;
    let row = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            q.run().await;
            let row = q.get(1).await.unwrap();
            if row.state == State::Completed {
                break row;
            }
            assert!(!matches!(row.state, State::Failed(_)), "{:?}", row.state);
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });
    let row = row.await.expect("it did not go on from its bytes");
    assert_eq!(std::fs::read(&row.path).unwrap(), data);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_magnet_through_the_queue_completes_and_removing_a_paused_one_clears_its_files() {
    let _shared = TIMING.read().await;
    let data = bytes(256 * 1024, 10);
    let s = swarm("queued.bin", &[("queued.bin", data.clone())]).await;
    let dir = tempdir();
    let q = DownloadList::new(client(), options(dir.path()), 2);
    q.set_connectors(common::connectors(dir.path()));
    let id = q.add(&s.magnet).await.expect("the queue refused a magnet");
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        q.run().await;
        let row = q.get(id).await.unwrap();
        if row.state == State::Completed {
            assert_eq!(std::fs::read(&row.path).unwrap(), data);
            break;
        }
        assert!(Instant::now() < deadline, "row stuck at {:?}", row.state);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    println!(
        "VERIFY queue: magnet row completed with progress {:?}",
        q.get(id).await.unwrap().progress.downloaded
    );

    // A big one, paused part-way, then removed: its staged files go.
    let big = bytes(4 * 1024 * 1024, 11);
    let s2 = swarm("big.bin", &[("big.bin", big)]).await;
    q.set_speed_limit(512 * 1024).await;
    let id2 = q.add(&s2.torrent_url).await.unwrap();
    let runner = tokio::spawn({
        let q = q.clone();
        async move { q.run().await }
    });
    tokio::time::sleep(Duration::from_millis(1500)).await;
    q.pause(id2).await;
    let _ = runner.await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let staged = dir.path().join("parts").join(id2.to_string());
    let before = files_under(&staged).len();
    q.remove(id2).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        files_under(&staged).is_empty(),
        "staged torrent files left after remove"
    );
    println!(
        "VERIFY remove: paused torrent had {before} staged file(s); removing the row cleared them"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn two_torrents_download_at_the_same_time() {
    let _shared = TIMING.read().await;
    let a = bytes(400 * 1024, 20);
    let b = bytes(400 * 1024, 21);
    let sa = swarm("a.bin", &[("a.bin", a.clone())]).await;
    let sb = swarm("b.bin", &[("b.bin", b.clone())]).await;
    let (da, db) = (tempdir(), tempdir());
    let (oa, ob) = (options(da.path()), options(db.path()));
    let (ca, cb) = (client(), client());
    let (ra, rb) = tokio::join!(
        download_torrent(&ca, &sa.magnet, &oa, None),
        download_torrent(&cb, &sb.torrent_url, &ob, None)
    );
    assert_eq!(std::fs::read(ra.expect("first failed").path).unwrap(), a);
    assert_eq!(std::fs::read(rb.expect("second failed").path).unwrap(), b);
    println!("VERIFY two at once: both finished byte-exact");
}

/// A torrent's files are listed on its row once known; with one left out,
/// only the others are fetched, and the one left out is not moved in with
/// them. The choice is refused while it runs, and with no file ticked.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_left_out_of_a_torrent_is_not_fetched() {
    let _shared = TIMING.read().await;
    let keep = bytes(2 * 1024 * 1024, 21);
    let skip = bytes(2 * 1024 * 1024, 22);
    let s = swarm("pair", &[("keep.bin", keep.clone()), ("skip.bin", skip)]).await;
    let dir = tempdir();
    let q = DownloadList::new(client(), options(dir.path()), 2);
    q.set_connectors(common::connectors(dir.path()));
    // Slow, so it is still running when its files are known.
    q.set_speed_limit(256 * 1024).await;
    let id = q.add(&s.torrent_url).await.unwrap();
    let runner = tokio::spawn({
        let q = q.clone();
        async move { q.run().await }
    });
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let row = q.get(id).await.unwrap();
        if row.torrent_files.len() == 2 {
            assert!(row.torrent_files.iter().all(|f| f.wanted));
            assert_eq!(row.torrent_files[0].size, 2 * 1024 * 1024);
            break;
        }
        assert!(Instant::now() < deadline, "the files were never listed");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let names: Vec<String> = q
        .get(id)
        .await
        .unwrap()
        .torrent_files
        .iter()
        .map(|f| f.name.clone())
        .collect();
    let skip_at = names
        .iter()
        .position(|n| n == "skip.bin")
        .expect("skip.bin listed");
    let wanted: Vec<bool> = (0..names.len()).map(|i| i != skip_at).collect();
    assert!(
        q.set_torrent_files(id, &wanted).await.is_err(),
        "the choice was taken while it ran"
    );
    q.pause(id).await;
    let _ = runner.await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        q.set_torrent_files(id, &[false, false]).await.is_err(),
        "a choice of no file was taken"
    );
    q.set_torrent_files(id, &wanted)
        .await
        .expect("the choice was refused");
    q.set_speed_limit(0).await;
    q.resume(id).await;
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        q.run().await;
        let row = q.get(id).await.unwrap();
        if row.state == State::Completed {
            let folder = PathBuf::from(&row.path);
            assert_eq!(std::fs::read(folder.join("keep.bin")).unwrap(), keep);
            assert!(
                !folder.join("skip.bin").exists(),
                "the file left out was moved in"
            );
            assert!(
                !row.torrent_files[skip_at].wanted,
                "the choice was not kept"
            );
            break;
        }
        assert!(!matches!(row.state, State::Failed(_)), "{:?}", row.state);
        assert!(Instant::now() < deadline, "row stuck at {:?}", row.state);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    println!("VERIFY file choice: keep.bin fetched, skip.bin left out");
}

/// A peer blocklist keeps the peers it lists away: with every address on it
/// nothing arrives (the seeder is found on loopback and, by local discovery,
/// on this computer's own address too), with only others on it the torrent
/// is whole, and a list that cannot be read stops the torrent saying so.
#[tokio::test(flavor = "multi_thread")]
async fn a_peer_blocklist_keeps_its_peers_away_and_one_unread_stops_the_torrent() {
    let _shared = TIMING.read().await;
    let data = bytes(512 * 1024, 31);
    let s = swarm("listed.bin", &[("listed.bin", data.clone())]).await;
    let lists = tempdir();
    let blocks_seeder = lists.path().join("everyone.p2p");
    std::fs::write(
        &blocks_seeder,
        "every v4:0.0.0.0-255.255.255.255\nevery v6:::-ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff\n",
    )
    .unwrap();
    let blocks_others = lists.path().join("others.p2p");
    std::fs::write(&blocks_others, "elsewhere:10.0.0.0-10.255.255.255\n").unwrap();

    // Every peer listed: nothing in six seconds, then stopped.
    let dir = tempdir();
    let mut o = options(dir.path());
    o.torrent.blocklist = Some(blocks_seeder.display().to_string());
    let control = o.control.clone();
    let (tx, mut rx) = tokio::sync::mpsc::channel(256);
    let run = tokio::spawn({
        let url = s.torrent_url.clone();
        async move { download_torrent(&client(), &url, &o, Some(tx)).await }
    });
    let watch = tokio::spawn(async move {
        let mut most = 0;
        while let Some(u) = rx.recv().await {
            if let Update::Progress(p) = u {
                most = most.max(p.downloaded);
            }
        }
        most
    });
    tokio::time::sleep(Duration::from_secs(6)).await;
    control.pause();
    let _ = run.await.unwrap();
    assert_eq!(watch.await.unwrap(), 0, "bytes came from a listed peer");

    // Only others listed: whole.
    let dir = tempdir();
    let mut o = options(dir.path());
    o.torrent.blocklist = Some(blocks_others.display().to_string());
    let done = tokio::time::timeout(
        Duration::from_secs(60),
        download_torrent(&client(), &s.torrent_url, &o, None),
    )
    .await
    .expect("timeout")
    .expect("a list of other peers stopped the torrent");
    assert_eq!(std::fs::read(&done.path).unwrap(), data);

    // A list on the web that is not there: stopped, with the reason.
    let dir = tempdir();
    let mut o = options(dir.path());
    let missing = serve(axum::Router::new()).await;
    o.torrent.blocklist = Some(format!("http://{missing}/list.p2p.gz"));
    let err = download_torrent(&client(), &s.torrent_url, &o, None)
        .await
        .expect_err("an unread list was gone around");
    assert!(err.to_string().contains("peer blocklist"), "{err}");
    println!("VERIFY blocklist: seeder blocked (0 bytes), others listed (whole), missing list refused ({err})");
}

/// A finished torrent kept shared: its row is complete and its
/// file in place at once, another peer fetches it whole from EDM alone, and the
/// sharing stops once EDM has sent its size, as the person's ratio of 1 says.
#[tokio::test(flavor = "multi_thread")]
async fn a_finished_torrent_kept_shared_serves_another_peer_and_stops_at_its_ratio() {
    let data = bytes(400 * 1024, 7);
    let swarm = swarm("shared.bin", &[("shared.bin", data.clone())]).await;
    let dir = tempdir();
    let mut opts = options(dir.path());
    opts.torrent.share = Some(edm_core::Share {
        ratio: 1.0,
        minutes: 5,
        upload_kbps: 0,
    });
    let done = download_torrent(&client(), &swarm.torrent_url, &opts, None)
        .await
        .expect("the torrent did not finish");
    assert_eq!(
        std::fs::read(&done.path).unwrap(),
        data,
        "the file is not whole"
    );
    let torrent = edm_core::reqwest_defaults()
        .get(&swarm.torrent_url)
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    // The first seeder goes: what the next peer gets, it gets from EDM. Only
    // dropped, it went on taking peers, and the tracker still names it: on a
    // loaded machine the other peer, told of it by EDM, took the whole file
    // from it, and EDM had sent nothing when the check below gave up.
    swarm.stop_seeding().await;
    assert!(
        std::net::TcpStream::connect_timeout(&swarm.seeder, Duration::from_secs(1)).is_err(),
        "the first seeder still takes peers"
    );

    let mut port = None;
    for _ in 0..100 {
        port = edm_core::sharing(&done.path)
            .and_then(|s| s.listening)
            .map(|a| a.port());
        if port.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let port = port.expect("the finished torrent is not shared, or not reachable");

    let leech_dir = tempdir();
    let leecher = Session::new_with_opts(
        leech_dir.path().to_path_buf(),
        SessionOptions {
            dht: None,
            disable_local_service_discovery: true,
            persistence: None,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let handle = leecher
        .add_torrent(
            AddTorrent::TorrentFileBytes(torrent),
            Some(AddTorrentOptions {
                initial_peers: Some(vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))]),
                disable_trackers: true,
                ..Default::default()
            }),
        )
        .await
        .unwrap()
        .into_handle()
        .unwrap();
    tokio::time::timeout(Duration::from_secs(60), handle.wait_until_completed())
        .await
        .expect("the other peer did not get the file from EDM in time")
        .unwrap();
    assert_eq!(
        std::fs::read(leech_dir.path().join("shared.bin")).unwrap(),
        data,
        "the other peer's copy is not whole"
    );

    // Its ratio of 1 reached, EDM stops sharing and lets go of the file. The
    // count of what was sent is read once a second, and under a loaded
    // machine (the whole suite at once) the peer's fetch itself took most of
    // the 15 s this once waited: a minute, as the fetch above has.
    let mut stopped = false;
    let mut last = None;
    for _ in 0..600 {
        last = edm_core::sharing(&done.path);
        if last.is_none() {
            stopped = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(stopped, "still shared after sending its size: {last:?}");

    // Stopped at once when its row goes.
    edm_core::stop_sharing(&done.path);
    assert!(edm_core::sharing(&done.path).is_none());
}

/// Files of a torrent with different priorities are fetched tier by tier
///: the High file is whole before any of the Low one has
/// arrived, and every file lands whole. Files of a whole number of pieces, so
/// no piece belongs to two of them.
#[tokio::test(flavor = "multi_thread")]
async fn a_torrents_high_file_is_whole_before_its_low_one_starts() {
    let _shared = TIMING.read().await;
    let (high, normal, low) = (
        bytes(1024 * 1024, 41),
        bytes(1024 * 1024, 42),
        bytes(1024 * 1024, 43),
    );
    let s = swarm(
        "tiers",
        &[
            ("a-low.bin", low.clone()),
            ("b-normal.bin", normal.clone()),
            ("c-high.bin", high.clone()),
        ],
    )
    .await;
    let dir = tempdir();
    let q = DownloadList::new(client(), options(dir.path()), 2);
    q.set_connectors(common::connectors(dir.path()));
    // Next to nothing until the priorities are set: the files are listed
    // while the torrent runs with every file wanted.
    q.set_speed_limit(1024).await;
    let id = q.add(&s.torrent_url).await.unwrap();
    let runner = tokio::spawn({
        let q = q.clone();
        async move { q.run().await }
    });
    let deadline = Instant::now() + Duration::from_secs(30);
    while q.get(id).await.unwrap().torrent_files.len() != 3 {
        assert!(Instant::now() < deadline, "the files were never listed");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    q.pause(id).await;
    let _ = runner.await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let names: Vec<String> = q
        .get(id)
        .await
        .unwrap()
        .torrent_files
        .iter()
        .map(|f| f.name.clone())
        .collect();
    let priorities: Vec<edm_core::TorrentPriority> = names
        .iter()
        .map(|n| match n.as_str() {
            n if n.ends_with("c-high.bin") => edm_core::TorrentPriority::High,
            n if n.ends_with("a-low.bin") => edm_core::TorrentPriority::Low,
            _ => edm_core::TorrentPriority::Normal,
        })
        .collect();
    q.set_torrent_priorities(id, &priorities)
        .await
        .expect("the priorities were refused");
    q.set_speed_limit(256 * 1024).await;
    q.resume(id).await;
    let runner = tokio::spawn({
        let q = q.clone();
        async move { q.run().await }
    });

    // How much of each file is on disk (bytes in place that match), and
    // whether all of it is.
    let seen = |name: &str, whole: &[u8]| -> (usize, bool) {
        files_under(dir.path())
            .into_iter()
            .filter(|p| p.file_name().is_some_and(|f| f == name))
            .filter_map(|p| std::fs::read(p).ok())
            .fold((0, false), |(most, all), got| {
                let here = got
                    .iter()
                    .zip(whole)
                    .filter(|(a, b)| a == b && **b != 0)
                    .count();
                (most.max(here), all || got == whole)
            })
    };
    // What the Low file had before its priority was set.
    let (low_before, _) = seen("a-low.bin", &low);
    let deadline = Instant::now() + Duration::from_secs(90);
    let mut low_started_with_high_whole = None;
    loop {
        let (_, high_whole) = seen("c-high.bin", &high);
        let (low_now, _) = seen("a-low.bin", &low);
        if low_now > low_before && low_started_with_high_whole.is_none() {
            low_started_with_high_whole = Some(high_whole);
        }
        let row = q.get(id).await.unwrap();
        if row.state == State::Completed {
            let folder = PathBuf::from(&row.path);
            for (name, data) in [
                ("a-low.bin", &low),
                ("b-normal.bin", &normal),
                ("c-high.bin", &high),
            ] {
                assert_eq!(&std::fs::read(folder.join(name)).unwrap(), data, "{name}");
            }
            assert_eq!(
                row.torrent_files
                    .iter()
                    .filter(|f| f.priority != edm_core::TorrentPriority::Normal)
                    .count(),
                2,
                "the priorities were not kept"
            );
            break;
        }
        assert!(!matches!(row.state, State::Failed(_)), "{:?}", row.state);
        assert!(Instant::now() < deadline, "row stuck at {:?}", row.state);
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let _ = runner.await;
    assert_eq!(
        low_started_with_high_whole,
        Some(true),
        "the Low file had bytes before the High one was whole"
    );
}

/// A seeder that takes only encrypted connections: EDM's
/// plaintext handshake is refused, it asks again encrypted (MSE, RC4), and
/// the torrent arrives whole. Before, such a peer was never reached.
#[tokio::test(flavor = "multi_thread")]
async fn a_seeder_that_takes_only_encrypted_connections_is_reached() {
    let _shared = TIMING.read().await;
    let data = bytes(3 * 1024 * 1024, 51);
    let s = swarm_with(
        "encrypted.bin",
        &[("encrypted.bin", data.clone())],
        true,
        0..0,
    )
    .await;
    let dir = tempdir();
    let done = tokio::time::timeout(
        Duration::from_secs(90),
        download_torrent(&client(), &s.torrent_url, &options(dir.path()), None),
    )
    .await
    .expect("the encrypted-only seeder was never reached")
    .expect("the download failed");
    assert_eq!(std::fs::read(&done.path).unwrap(), data);
    println!("VERIFY encrypted peer: 3 MB whole from a seeder taking only MSE");
}

/// A torrent added from the web (its `.torrent` fetched) keeps the magnet link its file makes on
/// its row, and one added as a magnet keeps that, for Copy magnet link.
#[tokio::test(flavor = "multi_thread")]
async fn a_torrent_from_the_web_keeps_its_magnet_link_on_its_row() {
    let _shared = TIMING.read().await;
    let s = swarm("kept.bin", &[("kept.bin", bytes(64 * 1024, 12))]).await;
    let dir = tempdir();
    let q = DownloadList::new(client(), options(dir.path()), 2);
    q.set_connectors(common::connectors(dir.path()));
    let id = q.add(&s.torrent_url).await.expect("the queue refused it");
    let deadline = Instant::now() + Duration::from_secs(60);
    let kept = loop {
        q.run().await;
        let row = q.get(id).await.unwrap();
        if let Some(magnet) = row.magnet.clone() {
            break magnet;
        }
        assert!(Instant::now() < deadline, "no magnet kept: {:?}", row.state);
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    assert!(kept.starts_with("magnet:?xt=urn:btih:"), "{kept}");
    assert!(kept.contains("dn=kept.bin"), "{kept}");

    let by_magnet = q.add(&s.magnet).await.expect("the queue refused a magnet");
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        q.run().await;
        if q.get(by_magnet).await.unwrap().magnet.is_some() {
            break;
        }
        assert!(Instant::now() < deadline, "a magnet row kept no magnet");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Add trackers: addresses split at spaces, commas and lines are kept on the
/// torrent's row beside its own, a repeat is not kept twice, a word that is no tracker's address
/// is refused with nothing kept, and a plain download takes none.
#[tokio::test(flavor = "multi_thread")]
async fn trackers_typed_for_a_torrent_are_kept_on_its_row() {
    let dir = tempdir();
    let q = DownloadList::new(client(), options(dir.path()), 2);
    q.set_connectors(common::connectors(dir.path()));
    let later = || edm_core::AddOptions {
        later: true,
        ..Default::default()
    };
    let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
    let id = q.add_with(magnet, later()).await.expect("no row");
    let plain = q
        .add_with("http://127.0.0.1:9/plain.bin", later())
        .await
        .expect("no row");

    assert_eq!(
        q.add_trackers(id, "  ").await.unwrap_err(),
        "Type a tracker’s address."
    );
    let bad = q
        .add_trackers(id, "udp://t.example:69 ftp://nope.example")
        .await;
    assert!(bad.unwrap_err().contains("ftp://nope.example"));
    assert!(
        q.get(id).await.unwrap().trackers.is_empty(),
        "a refusal kept some"
    );

    let added = q
        .add_trackers(
            id,
            "udp://t.example:69,http://u.example/announce\nudp://t.example:69",
        )
        .await;
    assert_eq!(added, Ok(2), "the repeat was counted");
    assert_eq!(
        q.get(id).await.unwrap().trackers,
        ["udp://t.example:69", "http://u.example/announce"]
    );
    assert!(
        q.add_trackers(id, "UDP://t.example:69").await.is_err(),
        "a repeat is nothing new"
    );
    assert!(
        q.add_trackers(plain, "udp://t.example:69").await.is_err(),
        "a plain download is no torrent"
    );
    assert!(q.get(plain).await.unwrap().trackers.is_empty());

    // Announce again asks nothing of a torrent that is not running.
    assert!(!q.announce_again(id).await);
    assert!(!q.announce_again(plain).await);
}
