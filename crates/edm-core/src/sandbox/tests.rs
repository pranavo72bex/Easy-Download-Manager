// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

/// Whether the kernel this runs on holds a thread at all; where it does not, the tests that
/// need it say what they would have seen and pass.
fn holds() -> bool {
    let dir = tempfile::tempdir().unwrap();
    run_confined(&Allowed::default(), || {}).1 && dir.path().exists()
}

#[test]
fn confined_work_reads_and_writes_what_it_was_given_and_no_more() {
    if !holds() {
        eprintln!("no Landlock here: nothing to check");
        return;
    }
    let given = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let archive = given.path().join("a.zip");
    std::fs::write(&archive, b"bytes").unwrap();
    let secret = outside.path().join("secret.txt");
    std::fs::write(&secret, b"mine").unwrap();
    let (read, write) = (given.path(), given.path());
    let ((ours, made, sub, secret_read, secret_written, elsewhere, run), confined) = run_confined(
        &Allowed {
            read: &[read],
            write: &[write],
        },
        || {
            let ours = std::fs::read(&archive).is_ok();
            let made = std::fs::write(given.path().join("out.bin"), b"x").is_ok();
            let sub = std::fs::create_dir(given.path().join("folder")).is_ok()
                && std::fs::write(given.path().join("folder/f"), b"y").is_ok();
            let secret_read = std::fs::read(&secret).is_ok();
            let secret_written = std::fs::write(&secret, b"changed").is_ok();
            let elsewhere = std::fs::write(outside.path().join("new.txt"), b"z").is_ok();
            let run = std::process::Command::new("/bin/sh")
                .arg("-c")
                .arg("true")
                .status()
                .is_ok();
            (ours, made, sub, secret_read, secret_written, elsewhere, run)
        },
    );
    assert!(confined);
    assert!(ours && made && sub, "what it was given was refused");
    assert!(!secret_read, "a file outside was read");
    assert!(!secret_written, "a file outside was written");
    assert!(!elsewhere, "a file was made outside");
    assert!(!run, "a program was run");
    assert_eq!(std::fs::read(&secret).unwrap(), b"mine");
}

#[test]
fn the_thread_that_asked_is_not_confined_and_a_read_only_folder_is_not_written() {
    if !holds() {
        return;
    }
    let readable = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let (wrote, _) = run_confined(
        &Allowed {
            read: &[readable.path()],
            write: &[other.path()],
        },
        || std::fs::write(readable.path().join("x"), b"x").is_ok(),
    );
    assert!(!wrote, "a folder given to read alone was written");
    // This thread is as it was.
    std::fs::write(readable.path().join("y"), b"y").unwrap();
    std::fs::write(other.path().join("z"), b"z").unwrap();
}

#[test]
fn confined_work_opens_no_tcp_connection() {
    if !holds() || super::imp_abi_for_tests() < 4 {
        eprintln!("no Landlock network rules here: nothing to check");
        return;
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (connected, _) = run_confined(&Allowed::default(), || {
        std::net::TcpStream::connect(address).is_ok()
    });
    assert!(!connected, "a confined thread reached the network");
    assert!(std::net::TcpStream::connect(address).is_ok());
}

#[test]
fn a_panic_in_confined_work_reaches_the_caller() {
    let caught =
        std::panic::catch_unwind(|| run_confined(&Allowed::default(), || -> u8 { panic!("boom") }));
    assert!(caught.is_err());
}
