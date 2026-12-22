// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A slow disk slows the download and does not grow EDM's memory: the parts'
//! writes held to 1 MB/s, eight connections to a server that would send 50 MB/s. A connection
//! reads from the network only once its last piece is written, so what EDM holds stays where it
//! was once the connections are up, and the server is held back by the network itself. A test
//! binary of its own: the memory counted is the whole process's.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::HeaderMap;
use axum::response::Response;
use edm_core::{client, download_reporting, Update};

use common::{options, serve, tempdir};

/// Larger than the test lets through at the disk's pace, so it is never whole.
const SIZE: usize = 64 << 20;
/// The disk's pace, all connections together.
const DISK: u64 = 1 << 20;
/// What the server sends a connection at a time, and how often: about 6.4 MB/s each, 50 MB/s
/// over eight.
const PIECE: usize = 64 * 1024;
const PACE: Duration = Duration::from_millis(10);
/// How much more memory may be held than before the download: about twice what eight connections
/// take, and half of what reading ahead of the disk would hold (the whole file).
const GROWTH_ALLOWANCE_KB: i64 = 32 * 1024;

/// The system's allocator, counting the bytes held. Resident memory also counts pages kept after
/// they are freed: it once grew past 30 MB on a loaded CI machine, and no limit on it was both
/// safe and worth having. It is printed, not judged.
struct Counting;

static HELD: AtomicI64 = AtomicI64::new(0);

// SAFETY: every call goes to the system's allocator as it came; the count touches no memory.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        HELD.fetch_add(layout.size() as i64, Ordering::Relaxed);
        // SAFETY: the caller's promises, passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size() as i64, Ordering::Relaxed);
        // SAFETY: the caller's promises, passed on.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

async fn server() -> String {
    let data: Arc<Vec<u8>> = Arc::new((0..SIZE).map(|i| (i % 253) as u8).collect());
    let app = axum::Router::new().fallback(move |headers: HeaderMap| {
        let data = data.clone();
        async move {
            let (a, b) = headers
                .get("range")
                .and_then(|r| r.to_str().ok())
                .and_then(|r| r.strip_prefix("bytes="))
                .and_then(|r| r.split_once('-'))
                .map(|(a, b)| {
                    let a = a.parse::<usize>().unwrap_or(0);
                    let b = b.parse::<usize>().unwrap_or(SIZE - 1).min(SIZE - 1);
                    (a, b)
                })
                .unwrap_or((0, SIZE - 1));
            // Each piece cut as it is sent: the server's own memory stays flat too.
            let stream = futures_util::stream::unfold((a, data), move |(at, data)| async move {
                if at > b {
                    return None;
                }
                let end = (at + PIECE).min(b + 1);
                tokio::time::sleep(PACE).await;
                let piece = bytes::Bytes::copy_from_slice(&data[at..end]);
                Some((Ok::<_, std::io::Error>(piece), (end, data)))
            });
            Response::builder()
                .status(206)
                .header("accept-ranges", "bytes")
                .header("etag", "\"slow\"")
                .header("content-range", format!("bytes {a}-{b}/{SIZE}"))
                .header("content-length", b - a + 1)
                .body(Body::from_stream(stream))
                .unwrap()
        }
    });
    format!("http://{}", serve(app).await)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_slow_disk_slows_the_download_and_does_not_grow_its_memory() {
    let base = server().await;
    let dir = tempdir();
    let options = edm_core::Options {
        connections: 8,
        ..options(dir.path())
    };
    edm_core::slow_part_writes_to(DISK).await;
    let fetched = Arc::new(AtomicU64::new(0));
    let (tx, mut rx) = tokio::sync::mpsc::channel(64);
    let told = fetched.clone();
    tokio::spawn(async move {
        while let Some(update) = rx.recv().await {
            if let Update::Progress(progress) = update {
                told.store(progress.downloaded, Ordering::SeqCst);
            }
        }
    });
    let resident = || memory_stats::memory_stats().map_or(0, |m| m.physical_mem as i64) / 1024;
    let held = || HELD.load(Ordering::Relaxed);
    // The server's file is in it already.
    let before = held();
    let control = options.control.clone();
    let running = {
        let url = format!("{base}/big.bin");
        tokio::spawn(async move { download_reporting(&client(), &url, &options, Some(tx)).await })
    };

    // The connections up and writing.
    tokio::time::sleep(Duration::from_secs(2)).await;
    let resident_then = resident();
    let began = (Instant::now(), fetched.load(Ordering::SeqCst));
    let mut most = held();
    while began.0.elapsed() < Duration::from_secs(6) {
        tokio::time::sleep(Duration::from_millis(50)).await;
        most = most.max(held());
    }
    let took = began.0.elapsed().as_secs_f64();
    let written = fetched.load(Ordering::SeqCst) - began.1;
    control.cancel();
    let _ = tokio::time::timeout(Duration::from_secs(10), running).await;
    edm_core::slow_part_writes_to(0).await;

    let grew = (most - before) / 1024;
    println!(
        "at most {grew} KB more held than before the download (resident {resident_then} KB after \
         2 s, {} KB at the end); {written} bytes written in {took:.1} s",
        resident()
    );
    assert!(
        grew < GROWTH_ALLOWANCE_KB,
        "EDM's memory grew {grew} KB while its disk held it back"
    );
    // Held to the disk's pace, give or take a second of it, where the server would have sent
    // the whole file in a second and a half.
    assert!(
        (written as f64) < (took + 1.0) * DISK as f64,
        "{written} bytes in {took:.1} s, past a disk of {DISK} bytes a second"
    );
    assert!(written > 0, "nothing was written");
}
