// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Fewer connections write at once where the disk slows with more of them: a
//! disk that takes eight writers' writes each eight to the power of 1.5 times as long (the whole
//! rate falling as the square root of the writers), eight connections to a server that sends
//! as fast as it is asked. EDM looks at how long the writes take, halves the writers let in
//! while that raises the whole rate, and ends with one or two writing at once. A test binary
//! of its own: the disk it stands in for is the process's.

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::HeaderMap;
use axum::response::Response;
use edm_core::{client, download};

use common::{options, serve, tempdir};

const SIZE: usize = 48 << 20;
/// What one writer gets of the disk: slow enough that eight writers' writes each take seconds,
/// longer than EDM looks at them for at first.
const DISK: u64 = 4 << 20;

async fn server() -> String {
    let data: Arc<Vec<u8>> = Arc::new((0..SIZE).map(|i| (i % 251) as u8).collect());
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
            Response::builder()
                .status(206)
                .header("accept-ranges", "bytes")
                .header("etag", "\"thrash\"")
                .header("content-range", format!("bytes {a}-{b}/{SIZE}"))
                .header("content-length", b - a + 1)
                .body(Body::from(bytes::Bytes::copy_from_slice(&data[a..=b])))
                .unwrap()
        }
    });
    format!("http://{}", serve(app).await)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_disk_that_slows_with_more_writers_is_given_fewer() {
    let base = server().await;
    let dir = tempdir();
    let options = edm_core::Options {
        connections: 8,
        ..options(dir.path())
    };
    edm_core::thrashing_part_writes_at(DISK);
    let url = format!("{base}/big.bin");
    let client = client();
    let began = Instant::now();
    let running = tokio::spawn(async move { download(&client, &url, &options).await });

    // The first seconds are the governor finding its way down: eight, then four, then two.
    tokio::time::sleep(Duration::from_secs(4)).await;
    let early = edm_core::most_part_writes_at_once();
    // Then no more than two for three seconds on end, before the download is over: a loaded
    // machine takes longer to get there, so no moment is set for it.
    let (mut late, mut held) = (Vec::new(), 0);
    while held < 3 && !running.is_finished() && began.elapsed() < Duration::from_secs(120) {
        tokio::time::sleep(Duration::from_secs(1)).await;
        late.push(edm_core::most_part_writes_at_once());
        held = if late[late.len() - 1] <= 2 {
            held + 1
        } else {
            0
        };
    }
    let done = tokio::time::timeout(Duration::from_secs(120), running).await;
    edm_core::thrashing_part_writes_at(0);
    let took = began.elapsed().as_secs_f64();
    println!(
        "most writers at once: {early} in the first 4 s, then by the second {late:?}; {took:.1} s"
    );

    assert!(early >= 4, "the disk was never given many writers: {early}");
    assert!(held >= 3, "never held to two writers at once: {late:?}");
    let finished = done
        .expect("the download never finished")
        .expect("it panicked");
    let finished = finished.expect("the download failed");
    assert_eq!(
        std::fs::metadata(&finished.path).unwrap().len(),
        SIZE as u64
    );
}
