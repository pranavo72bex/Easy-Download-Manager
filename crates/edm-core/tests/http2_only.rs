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

/// A server that resets HTTP/1.1 and answers over HTTP/2 has given its reason: that answer is
/// the failure said, not the reset, which would read as a line worth trying again.
#[tokio::test]
async fn a_refusal_over_http2_after_a_reset_is_the_failure_said() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                return;
            };
            tokio::spawn(async move {
                let mut start = [0u8; 3];
                if !matches!(stream.peek(&mut start).await, Ok(3)) || &start != b"PRI" {
                    reset_socket(&stream);
                    return;
                }
                let none = hyper_util::service::TowerToHyperService::new(axum::Router::new());
                let _ = hyper_util::server::conn::auto::Builder::new(
                    hyper_util::rt::TokioExecutor::new(),
                )
                .http2_only()
                .serve_connection(hyper_util::rt::TokioIo::new(stream), none)
                .await;
            });
        }
    });

    let dir = tempdir();
    let mut opts = common::options(dir.path());
    opts.attempts = 1;
    opts.connections = 1;
    let err = edm_core::download_reporting(
        &edm_core::client(),
        &format!("http://{addr}/gone.bin"),
        &opts,
        None,
    )
    .await
    .expect_err("the server has no such file");
    assert!(
        matches!(err, edm_core::Error::Refused { status: 404, .. }),
        "{err:?}"
    );
}

/// A ranged HTTP/1.1 server of `size` bytes. While `reset_later` holds, a range that does not
/// start at 0 is reset before any answer; an HTTP/2 preface is answered in HTTP/1.1's words.
/// Returns its address and the start of every range asked once `reset_later` was let go.
#[cfg(any(unix, windows))]
async fn ranged_http1_server(
    size: usize,
    reset_later: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> (
    std::net::SocketAddr,
    std::sync::Arc<std::sync::Mutex<Vec<usize>>>,
) {
    use std::sync::atomic::Ordering;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let asked_after = Arc::new(Mutex::new(Vec::new()));
    let asked_srv = asked_after.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let (asked_after, reset_later) = (asked_srv.clone(), reset_later.clone());
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let Ok(n) = stream.read(&mut buf).await else {
                    return;
                };
                let asked = String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase();
                if asked.starts_with("pri * http/2.0") {
                    let _ = stream
                        .write_all(b"HTTP/1.1 418 I'm a teapot\r\nContent-Length: 0\r\n\r\n")
                        .await;
                    return;
                }
                let (start, end) = asked
                    .lines()
                    .find_map(|l| l.strip_prefix("range: bytes="))
                    .and_then(|r| r.trim().split_once('-'))
                    .map(|(a, b)| {
                        let a: usize = a.parse().unwrap_or(0);
                        (a, b.parse().map_or(size - 1, |b: usize| b.min(size - 1)))
                    })
                    .unwrap_or((0, size - 1));
                if reset_later.load(Ordering::SeqCst) {
                    if start > 0 {
                        reset_socket(&stream);
                        return;
                    }
                } else if !asked.starts_with("head ") {
                    asked_after.lock().unwrap().push(start);
                }
                let head = format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\n\
                     Content-Range: bytes {start}-{end}/{size}\r\nAccept-Ranges: bytes\r\n\
                     ETag: \"v1\"\r\nConnection: close\r\n\r\n",
                    end + 1 - start
                );
                if stream.write_all(head.as_bytes()).await.is_err() || asked.starts_with("head ") {
                    return;
                }
                let body: Vec<u8> = (start..=end).map(|i| (i % 251) as u8).collect();
                let _ = stream.write_all(&body).await;
            });
        }
    });
    (addr, asked_after)
}

/// One range reset before its answer while another has already written bytes: the HTTP/2 retry
/// fails on an HTTP/1.1 server, and the bytes already staged are kept, so the next try resumes
/// the first range partway rather than fetching it again from the start.
#[cfg(any(unix, windows))]
#[tokio::test]
async fn a_reset_range_keeps_the_bytes_other_ranges_staged() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    const SIZE: usize = 4 * 1024 * 1024;
    let reset_later = Arc::new(AtomicBool::new(true));
    let (addr, asked_after) = ranged_http1_server(SIZE, reset_later.clone()).await;
    let url = format!("http://{addr}/f.bin");
    let dir = tempdir();
    let mut opts = common::options(dir.path());
    opts.attempts = 1;
    opts.connections = 2;

    let err = edm_core::download_reporting(&edm_core::client(), &url, &opts, None)
        .await
        .expect_err("a reset range must fail the first try");
    assert!(edm_core::is_reset(&err.to_string()), "{err}");

    reset_later.store(false, Ordering::SeqCst);
    let done = edm_core::download_reporting(&edm_core::client(), &url, &opts, None)
        .await
        .expect("the second try finishes");
    let file = std::fs::read(&done.path).unwrap();
    assert_eq!(file.len(), SIZE);
    assert!(file.iter().enumerate().all(|(i, b)| *b == (i % 251) as u8));
    let starts = asked_after.lock().unwrap().clone();
    assert!(
        starts.iter().any(|s| (1..SIZE / 2).contains(s)),
        "the first range was not resumed partway, so its staged bytes were lost: {starts:?}"
    );
}
