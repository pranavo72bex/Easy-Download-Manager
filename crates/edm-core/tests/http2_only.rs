// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A server that speaks HTTP/2 alone: EDM asks over HTTP/1.1, as it asks every
//! server, and asks again over HTTP/2 where it is refused.

use axum::body::Body;
use axum::response::Response;
use axum::routing::get;

mod common;
use common::tempdir;

/// What the server serves: a megabyte that an out-of-order join would show.
fn body() -> Vec<u8> {
    (0..1_000_000u32).map(|i| (i % 251) as u8).collect()
}

#[tokio::test]
async fn a_server_that_speaks_http2_alone_is_downloaded_whole() {
    let app = axum::Router::new().route(
        "/f.bin",
        get(|| async { Response::new(Body::from(body())) }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                return;
            };
            let service = hyper_util::service::TowerToHyperService::new(app.clone());
            tokio::spawn(async move {
                let _ = hyper_util::server::conn::auto::Builder::new(
                    hyper_util::rt::TokioExecutor::new(),
                )
                .http2_only()
                .serve_connection(hyper_util::rt::TokioIo::new(stream), service)
                .await;
            });
        }
    });
    // Asked over HTTP/1.1 alone, it refuses in words EDM knows for that.
    let refused = edm_core::client()
        .get(format!("http://{addr}/f.bin"))
        .send()
        .await
        .expect_err("an HTTP/1.1 request was answered");
    // In words, as the engine reads a failure: the error and each cause under it.
    let mut why = refused.to_string();
    let mut cause = std::error::Error::source(&refused);
    while let Some(under) = cause {
        why.push_str(&format!(": {under}"));
        cause = under.source();
    }
    assert!(edm_core::refuses_http1(&why), "{why}");
    let dir = tempdir();
    let done = edm_core::download(
        &edm_core::client(),
        &format!("http://{addr}/f.bin"),
        &common::options(dir.path()),
    )
    .await
    .expect("an HTTP/2-only server is downloaded");
    assert_eq!(std::fs::read(&done.path).unwrap(), body());
}

#[cfg(unix)]
fn reset_socket(stream: &tokio::net::TcpStream) {
    use std::os::unix::io::AsRawFd;
    let linger = libc::linger {
        l_onoff: 1,
        l_linger: 0,
    };
    // SAFETY: `stream` owns an open socket fd for this call, and `linger` matches `SO_LINGER`.
    unsafe {
        libc::setsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_LINGER,
            (&linger as *const libc::linger).cast(),
            std::mem::size_of::<libc::linger>() as libc::socklen_t,
        );
    }
}

#[cfg(windows)]
fn reset_socket(stream: &tokio::net::TcpStream) {
    use std::os::windows::io::AsRawSocket;
    use windows_sys::Win32::Networking::WinSock::{setsockopt, LINGER, SOL_SOCKET, SO_LINGER};
    let linger = LINGER {
        l_onoff: 1,
        l_linger: 0,
    };
    // SAFETY: `stream` owns an open socket handle for this call, and `linger` matches `SO_LINGER`.
    unsafe {
        setsockopt(
            stream.as_raw_socket() as usize,
            SOL_SOCKET,
            SO_LINGER,
            (&linger as *const LINGER).cast(),
            std::mem::size_of::<LINGER>() as i32,
        );
    }
}

#[tokio::test]
async fn a_mid_body_reset_does_not_retry_over_http2() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let saw_h2 = Arc::new(AtomicUsize::new(0));
    let saw_h2_srv = saw_h2.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let saw_h2_srv = saw_h2_srv.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let Ok(n) = stream.read(&mut buf).await else {
                    return;
                };
                if buf[..n].starts_with(b"PRI * HTTP/2.0") {
                    saw_h2_srv.fetch_add(1, Ordering::SeqCst);
                    return;
                }
                if buf[..n].starts_with(b"HEAD ") {
                    let _ = stream
                        .write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 10000\r\nAccept-Ranges: none\r\nConnection: close\r\n\r\n",
                        )
                        .await;
                    let _ = stream.flush().await;
                    return;
                }
                let _ = stream
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 10000\r\nAccept-Ranges: none\r\n\r\npartial",
                    )
                    .await;
                let _ = stream.flush().await;
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                reset_socket(&stream);
                drop(stream);
            });
        }
    });

    let dir = tempdir();
    let mut opts = common::options(dir.path());
    opts.attempts = 1;
    opts.connections = 1;
    let err = edm_core::download_reporting(
        &edm_core::client(),
        &format!("http://{addr}/f.bin"),
        &opts,
        None,
    )
    .await
    .expect_err("mid-body reset must fail");
    assert_eq!(
        saw_h2.load(Ordering::SeqCst),
        0,
        "mid-body reset retried over HTTP/2: {err}"
    );
}

#[tokio::test]
async fn a_failed_http2_retry_after_a_reset_reports_the_original_reset() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let saw_h2 = Arc::new(AtomicUsize::new(0));
    let saw_h2_srv = saw_h2.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let saw_h2_srv = saw_h2_srv.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let Ok(n) = stream.read(&mut buf).await else {
                    return;
                };
                if buf[..n].starts_with(b"PRI * HTTP/2.0") {
                    saw_h2_srv.fetch_add(1, Ordering::SeqCst);
                    // Answer the HTTP/2 preface with plain HTTP/1.1 so the retry fails with a
                    // protocol error, not a reset.
                    let _ = stream
                        .write_all(b"HTTP/1.1 418 I'm a teapot\r\nContent-Length: 0\r\n\r\n")
                        .await;
                    let _ = stream.flush().await;
                    return;
                }
                reset_socket(&stream);
                drop(stream);
            });
        }
    });

    let dir = tempdir();
    let mut opts = common::options(dir.path());
    opts.attempts = 1;
    opts.connections = 1;
    let err = edm_core::download_reporting(
        &edm_core::client(),
        &format!("http://{addr}/f.bin"),
        &opts,
        None,
    )
    .await
    .expect_err("resetting server must fail");
    let why = err.to_string();
    assert!(
        saw_h2.load(Ordering::SeqCst) >= 1,
        "probe reset did not retry over HTTP/2: {why}"
    );
    assert!(
        edm_core::is_reset(&why),
        "expected original reset error, got: {why}"
    );
}
