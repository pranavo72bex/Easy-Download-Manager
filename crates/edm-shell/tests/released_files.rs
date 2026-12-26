// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The files each released EDM saved, opened with today's code. `scripts/released-files.py`
//! had the released program itself write them (`fixtures/released/<version>/`): 500 small
//! downloads, one with a sign-in and one paused part-way, the last rows in the journal only.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use axum::body::Body;
use axum::http::{HeaderMap, Uri};
use axum::response::Response;
use edm_core::{DownloadList, Entry, Limiter, State};
use edm_shell::{backup, Settings};
use serde_json::Value;

const SIZE: usize = 512 * 1024;

/// The bytes the script's server sent (its `DATA`).
fn data() -> Vec<u8> {
    (0..SIZE).map(|i| (i / 1024 % 251) as u8).collect()
}

/// A copy that a test may write to: the saved files stay as the release left them.
fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for item in std::fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let to = to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copied(&item.path(), &to);
        } else {
            std::fs::copy(item.path(), to).unwrap();
        }
    }
}

fn queue(home: &Path) -> DownloadList {
    let options = Settings::default().options(home.join("parts"), Limiter::unlimited());
    DownloadList::new(edm_core::client(), options, 1)
}

/// The rows the script had the release save, with `site` as their server.
fn assert_rows(version: &str, rows: &[Entry], site: &str) {
    let by_name: HashMap<&str, &Entry> = rows.iter().map(|r| (r.filename.as_str(), r)).collect();
    assert_eq!((rows.len(), by_name.len()), (502, 502), "{version}");
    for n in 0..500 {
        let name = format!("whole-{n:03}.bin");
        let row = by_name[name.as_str()];
        assert_eq!(row.url, format!("{site}/{name}"), "{version}");
        assert_eq!(row.state, State::Completed, "{version}: {name}");
        assert_eq!(row.progress.total, Some(1024), "{version}: {name}");
        assert!(row.path.ends_with(&name), "{version}: {}", row.path);
    }
    assert_eq!(by_name["signed.bin"].state, State::Completed, "{version}");
    let half = by_name["half.bin"];
    assert_eq!(half.state, State::Paused, "{version}");
    assert_eq!(half.progress.total, Some(SIZE as u64), "{version}");
    assert!(half.progress.downloaded > SIZE as u64 / 3, "{version}");
}

/// Settings that went with what they were for, removed on purpose in 0.10.7. A setting that is
/// only renamed does not belong here: it must be read under its old name.
const REMOVED: [&str; 9] = [
    "allow_command_line",
    "allow_mcp",
    "dialup",
    "hang_up",
    "hinted_details",
    "record_minutes",
    "show_progress",
    "unpack_kinds",
    "unpack_trash",
];

/// Every setting in `saved` is in `read` with the same value, those inside others too.
fn assert_kept(version: &str, saved: &Value, read: &Value, at: &str) {
    let Some(inner) = saved.as_object() else {
        assert_eq!(read, saved, "{version}: the setting {at}");
        return;
    };
    for (key, value) in inner {
        // The script's folder is no whole path on Windows, where EDM takes its own instead.
        let elsewhere = cfg!(windows) && key == "download_dir";
        if key != "format" && !elsewhere && !REMOVED.contains(&key.as_str()) {
            assert_kept(version, value, &read[key], &format!("{at}/{key}"));
        }
    }
}

fn assert_settings(version: &str, saved: &Value, read: &Settings) {
    assert_kept(version, saved, &serde_json::to_value(read).unwrap(), "");
}

/// `half.bin` to whoever asks, and how many bytes its pieces asked for: EDM's first look at the
/// file, which asks from the start to past its end and is given up, is not counted.
async fn server() -> (String, Arc<AtomicU64>) {
    let sent = Arc::new(AtomicU64::new(0));
    let count = sent.clone();
    let app = axum::Router::new().fallback(move |uri: Uri, headers: HeaderMap| async move {
        if uri.path() != "/half.bin" {
            // The checksum files EDM looks for beside a download.
            return Response::builder().status(404).body(Body::empty()).unwrap();
        }
        let asked = headers.get("range").and_then(|v| v.to_str().ok());
        let (first, end) = asked
            .and_then(|v| v.strip_prefix("bytes="))
            .and_then(|v| v.split_once('-'))
            .map_or((0, SIZE), |(a, b)| {
                (a.parse().unwrap(), b.parse().unwrap_or(SIZE))
            });
        let last = end.min(SIZE - 1);
        let body = data()[first..=last].to_vec();
        if (first, last) == (0, end) || first > 0 {
            count.fetch_add(body.len() as u64, Ordering::SeqCst);
        }
        Response::builder()
            .status(if asked.is_some() { 206 } else { 200 })
            .header("accept-ranges", "bytes")
            .header("etag", "\"made-up\"")
            .header("content-range", format!("bytes {first}-{last}/{SIZE}"))
            .body(Body::from(body))
            .unwrap()
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let site = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (site, sent)
}

#[tokio::test]
async fn files_of_every_released_version_still_open() {
    // A throw-away home leaves nothing in the person's own store of secrets.
    std::env::set_var("EDM_NO_SECRET_STORE", "1");
    let released = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/released");
    let passphrase = std::fs::read_to_string(released.join("passphrase.txt")).unwrap();
    let mut versions = 0;
    for version in std::fs::read_dir(released).unwrap() {
        let saved = version.unwrap().path();
        let version = saved.file_name().unwrap().to_string_lossy().into_owned();
        if !saved.join("queue.json").is_file() {
            continue; // Finder's .DS_Store.
        }
        versions += 1;
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        copied(&saved, &home);
        let site = std::fs::read_to_string(home.join("site.txt")).unwrap();
        let site = site.trim();

        // The list, with the journal over it and each row's sign-in.
        let list = queue(&home);
        list.persist_to(home.join("queue.json")).await;
        let mut rows = list.list().await;
        assert_rows(&version, &rows, site);
        let signed = |rows: &[Entry]| {
            let row = rows.iter().find(|r| r.filename == "signed.bin").unwrap();
            let url = url::Url::parse(&row.url).unwrap();
            (url.username().to_owned(), url.password().map(str::to_owned))
        };
        let login = ("made-up".to_owned(), Some("made-up".to_owned()));
        assert_eq!(signed(&rows), login, "{version}");
        drop(list);

        let text = std::fs::read_to_string(home.join("settings.json")).unwrap();
        let settings: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            settings["theme"], "dark",
            "{version}: not the script's settings"
        );
        let read = Settings::read_only(&home.join("settings.json"));
        assert_settings(&version, &settings, &read);

        let text = std::fs::read_to_string(home.join("EDM.dmbackup")).unwrap();
        let mut backup = backup::read(&text).unwrap();
        assert_eq!((backup.rows(), backup.unread_rows), (502, 0), "{version}");
        backup.open(passphrase.trim()).unwrap();
        assert!(backup.opened(), "{version}: the backup's sign-ins");
        let (backed_up, _) = backup.rows_for(&[]);
        assert_rows(&version, &backed_up, site);
        assert_eq!(signed(&backed_up), login, "{version}");
        let (restored, _, said) = backup.settings_over(&Settings::default()).unwrap();
        assert_eq!(said, Vec::<String>::new(), "{version}");
        assert_settings(&version, &settings, &restored);

        // The half-done download goes on from its finished pieces, here and from this server.
        let (here, sent) = server().await;
        rows.retain(|r| r.filename == "half.bin");
        let half = &mut rows[0];
        let (id, had) = (half.id, half.progress.downloaded);
        half.url = format!("{here}/half.bin");
        half.parts_dir = home.join("parts/502").to_string_lossy().into_owned();
        half.began_in = home.join("downloads").to_string_lossy().into_owned();
        let store = dir.path().join("half.json");
        std::fs::write(&store, serde_json::to_vec(&rows).unwrap()).unwrap();
        let list = queue(&home);
        list.persist_to(store).await;
        list.resume(id).await;
        list.run().await;
        let done = list.get(id).await.unwrap();
        assert_eq!(done.state, State::Completed, "{version}");
        assert!(Path::new(&done.path).starts_with(&home), "{}", done.path);
        assert!(
            std::fs::read(&done.path).unwrap() == data(),
            "{version}: other bytes"
        );
        let (sent, left) = (sent.load(Ordering::SeqCst), SIZE as u64 - had);
        assert!(
            (left..left + 64 * 1024).contains(&sent),
            "{version}: {sent} bytes fetched with {left} left to fetch"
        );
    }
    assert!(versions >= 4, "only {versions} versions' files are here");
}
