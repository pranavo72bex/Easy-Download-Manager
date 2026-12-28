// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Blood window's calls, in the order it makes them, against a real engine.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use edm_window_abi::{
    edm_window_act, edm_window_add, edm_window_close, edm_window_open, edm_window_rows,
    edm_window_run, edm_window_status,
};

const BODY: &[u8] = b"what the file holds";

/// A server on this computer that answers every request with [`BODY`].
fn serve() -> String {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}/a%09b.bin", server.local_addr().unwrap());
    std::thread::spawn(move || {
        for client in server.incoming() {
            let mut client = client.unwrap();
            let _ = client.read(&mut [0; 4096]);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                BODY.len()
            );
            let _ = client.write_all(&[head.as_bytes(), BODY].concat());
        }
    });
    at
}

/// The first row's parts, once there is one.
fn row() -> Option<Vec<String>> {
    let mut out = vec![0; 65536];
    let needed = edm_window_rows(out.as_mut_ptr(), out.len()) as usize;
    let text = String::from_utf8(out[..needed].to_vec()).unwrap();
    text.lines()
        .next()
        .map(|line| line.split('\t').map(str::to_string).collect())
}

/// The status bar's parts.
fn said() -> Vec<String> {
    let mut out = vec![0; 512];
    let needed = edm_window_status(out.as_mut_ptr(), out.len()) as usize;
    let text = String::from_utf8(out[..needed].to_vec()).unwrap();
    text.split('\t').map(str::to_string).collect()
}

#[test]
fn a_link_downloads_and_the_window_opens_twice() {
    let home = tempfile::tempdir().unwrap();
    // SAFETY: the one test in this binary; nothing else reads the environment yet.
    unsafe { std::env::set_var("EDM_HOME", home.path()) };
    edm_shell::settings::Settings {
        folders: edm_shell::settings::FolderSettings {
            download_dir: home.path().join("out"),
            ..Default::default()
        },
        ..Default::default()
    }
    .save()
    .unwrap();

    assert_eq!(edm_window_open(), 0);
    let link = serve();
    assert_eq!(edm_window_add(link.as_ptr(), link.len()), 0);
    let began = Instant::now();
    let done = loop {
        let row = row().expect("the added link has a row");
        if row[1] == "3" {
            break row;
        }
        assert!(began.elapsed() < Duration::from_secs(20), "stuck: {row:?}");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(done.len(), 10, "{done:?}");
    assert!(done[4].starts_with("Complete"), "{done:?}");

    // The newest on top, and a kind of its own.
    let second = link.replace("a%09b.bin", "newer.zip");
    assert_eq!(edm_window_add(second.as_ptr(), second.len()), 0);
    let newer = row().unwrap();
    assert_eq!((&*newer[2], &*newer[7]), ("newer.zip", "4"));
    assert_eq!(edm_window_act(newer[0].parse().unwrap(), 5), 0);

    // The menus, the side panel and the status bar's two buttons, each kept as it is said.
    assert_eq!(said()[4..], ["0", "208", "0", "0", "0"]);
    for (what, value) in [
        (1, 0),
        (2, 0),
        (3, 1),
        (4, 1),
        (5, 9000),
        (6, 1),
        (7, 8),
        (8, 1),
    ] {
        assert_eq!(edm_window_run(what, value), 0, "{what}");
    }
    assert_eq!(said()[2], "8");
    assert_eq!(said()[4..], ["1", "400", "256", "0", "2"]);
    for (what, value) in [(4, 0), (6, 1), (7, 0), (8, 0)] {
        assert_eq!(edm_window_run(what, value), 0, "{what}");
    }
    assert_eq!(said()[4..], ["0", "400", "0", "1", "0"]);
    // On again, at the limit it had.
    assert_eq!(edm_window_run(8, 0), 0);
    assert_eq!(said()[6], "256");
    for (what, value) in [(0, 0), (6, 2), (8, 5), (9, 0)] {
        assert_eq!(edm_window_run(what, value), 1, "{what}");
    }

    // Too small a buffer is left alone, and says what it needs.
    let mut small = [7u8; 4];
    assert!(edm_window_rows(small.as_mut_ptr(), small.len()) > 4);
    assert_eq!(small, [7; 4]);

    let id = done[0].parse().unwrap();
    assert_eq!(edm_window_act(id, 99), 1);
    assert_eq!(edm_window_act(u64::MAX, 1), 1);
    edm_window_close();
    assert!(row().is_none());

    assert_eq!(edm_window_open(), 0);
    // Past the loop's first turns: it must not end by itself.
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(row().unwrap()[0], done[0], "the list is kept");
    assert_eq!(edm_window_act(id, 5), 0);
    assert!(row().is_none());
    // Asked to end (a signal, Exit): the window is told, and closes.
    edm_desktop_base::signals::SIGNALLED.store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(edm_window_rows(std::ptr::null_mut(), 0), -1);
    edm_window_close();
}
