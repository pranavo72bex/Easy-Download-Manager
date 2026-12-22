// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Tests for [`Error`](super::Error) and the words it says.

use super::*;

#[test]
fn a_status_and_a_file_error_are_said_in_words() {
    assert_eq!(status_line(404), "404 Not Found");
    assert_eq!(status_line(599), "599");
    let said = |kind| file_error(&std::io::Error::from(kind));
    assert_eq!(said(std::io::ErrorKind::NotFound), "it is not there");
    assert_eq!(
        said(std::io::ErrorKind::PermissionDenied),
        "EDM is not allowed to use it"
    );
    assert_eq!(
        said(std::io::ErrorKind::AlreadyExists),
        "something of that name is already there"
    );
    let other = file_error(&std::io::Error::from_raw_os_error(28));
    assert!(!other.contains("os error"), "{other}");
    assert_eq!(file_error(&std::io::Error::other("worn out")), "worn out");
}

#[tokio::test]
async fn a_redirect_edm_does_not_follow_is_no_file() {
    let app = axum::Router::new()
        .route(
            "/away",
            axum::routing::get(|| async {
                (
                    axum::http::StatusCode::FOUND,
                    [(axum::http::header::LOCATION, "file:///etc/passwd")],
                )
            }),
        )
        .route(
            "/nowhere",
            axum::routing::get(|| async { axum::http::StatusCode::MOVED_PERMANENTLY }),
        )
        .route(
            "/same",
            axum::routing::get(|| async { axum::http::StatusCode::NOT_MODIFIED }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = crate::with_tls(reqwest::Client::builder())
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let ask = |path: &str| client.get(format!("http://{addr}{path}")).send();
    let why = Error::refused_or(ask("/away").await.unwrap())
        .await
        .unwrap_err()
        .to_string();
    assert!(why.contains("sent EDM on to file:///etc/passwd"), "{why}");
    let why = Error::refused_or(ask("/nowhere").await.unwrap())
        .await
        .unwrap_err()
        .to_string();
    assert!(why.contains("somewhere else"), "{why}");
    assert!(Error::refused_or(ask("/same").await.unwrap()).await.is_ok());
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
async fn after_a_response_began_distinguishes_body_and_probe_resets() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    // Pre-response reset: not after a response began.
    let before = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let before_addr = before.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut stream, _) = before.accept().await.unwrap();
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf).await;
        reset_socket(&stream);
        drop(stream);
    });

    // Mid-body reset: after a response began.
    let during = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let during_addr = during.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut stream, _) = during.accept().await.unwrap();
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf).await;
        let _ = stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10000\r\n\r\npartial")
            .await;
        let _ = stream.flush().await;
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        reset_socket(&stream);
        drop(stream);
    });

    let client = crate::http_client::builder().build().unwrap();
    let err_before = Error::Network(
        client
            .get(format!("http://{before_addr}/f.bin"))
            .send()
            .await
            .unwrap_err(),
    );
    assert!(
        !err_before.after_a_response_began(),
        "probe reset should not count as after response began: {err_before}"
    );

    let res = client
        .get(format!("http://{during_addr}/f.bin"))
        .send()
        .await
        .unwrap();
    let err_during = Error::Network(res.bytes().await.unwrap_err());
    assert!(
        err_during.after_a_response_began(),
        "body reset should count as after response began: {err_during}"
    );

    assert!(!Error::Connection("connection reset by peer".into()).after_a_response_began());
}
