// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Connectors as processes: what EDM makes of one that answers, and of one that misbehaves.

use edm_core::connectors::rpc::{Bad, Hello, Network, Request, Resolve, Resolved, PROTOCOL};
use edm_core::connectors::{Process, Trouble};
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::mpsc;

fn hello() -> Hello {
    Hello {
        protocol: PROTOCOL,
        edm: "0".into(),
        locale: "en".into(),
        data_dir: String::new(),
        network: Network::default(),
    }
}

fn start_as(id: &str, max_inflight: u32, folder: &Path) -> Process {
    Process::start(
        Command::new(edm_test_support::connector_stand_in()),
        id,
        max_inflight,
        hello(),
        folder.join("logs/a.log"),
        mpsc::unbounded_channel().0,
    )
}

/// What the stand-in answers for `url`, and what it said meanwhile.
async fn ask(process: &Process, url: &str) -> (Result<Resolved, Trouble>, Vec<String>) {
    let request = Request::Resolve(Resolve {
        url: url.into(),
        settings: Default::default(),
        quality: None,
        cookies: None,
        page: false,
    });
    let (say, mut said) = mpsc::unbounded_channel();
    let answer = process.ask(request, say).await;
    let mut words = Vec::new();
    while let Ok(word) = said.try_recv() {
        words.push(word);
    }
    let answer = answer.map(|json| serde_json::from_value(json).unwrap());
    (answer, words)
}

fn is_target(answer: &Result<Resolved, Trouble>, url: &str) -> bool {
    matches!(answer, Ok(Resolved::Targets(all)) if all.len() == 1 && all[0].url == url)
}

#[tokio::test]
async fn answers_go_to_who_asked() {
    let folder = tempfile::tempdir().unwrap();
    let process = start_as("test.stand-in", 2, folder.path());
    let (a, b, c) = tokio::join!(
        ask(&process, "http://a/1"),
        ask(&process, "http://a/2"),
        ask(&process, "http://a/3")
    );
    assert!(is_target(&a.0, "http://a/1"), "{a:?}");
    assert!(is_target(&b.0, "http://a/2"), "{b:?}");
    assert!(is_target(&c.0, "http://a/3"), "{c:?}");
    assert!(a.1.contains(&"Looking".to_string()));
    assert!(!process.ended());
}

#[tokio::test]
async fn one_that_ends_fails_its_request() {
    let folder = tempfile::tempdir().unwrap();
    let process = start_as("test.stand-in", 1, folder.path());
    assert_eq!(ask(&process, "http://a/end").await.0, Err(Trouble::Ended));
    assert_eq!(ask(&process, "http://a/1").await.0, Err(Trouble::Ended));
    assert!(process.ended());
}

#[tokio::test]
async fn rubbish_and_a_line_too_long_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    for (url, bad) in [
        ("http://a/rubbish", Bad::NotJson),
        ("http://a/long", Bad::TooLong),
    ] {
        let process = start_as("test.stand-in", 1, folder.path());
        let answer = ask(&process, url).await.0;
        assert_eq!(answer, Err(Trouble::Rubbish(bad)));
    }
}

#[tokio::test]
async fn a_full_standard_error_stops_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let process = start_as("test.stand-in", 1, folder.path());
    let (answer, _) = ask(&process, "http://a/noise").await;
    assert!(is_target(&answer, "http://a/noise"), "{answer:?}");
    drop(process);
    let log = folder.path().join("logs/a.log");
    assert!(std::fs::metadata(log).unwrap().len() <= 1024 * 1024);
}

#[tokio::test]
async fn one_that_hangs_is_cancelled_and_ended() {
    let folder = tempfile::tempdir().unwrap();
    let process = start_as("test.stand-in", 1, folder.path());
    let waited = Duration::from_millis(500);
    let hung = tokio::time::timeout(waited, ask(&process, "http://a/hang")).await;
    assert!(hung.is_err());
    // It has 5 s to give the request up, and does not.
    let started = std::time::Instant::now();
    assert_eq!(ask(&process, "http://a/1").await.0, Err(Trouble::Silent));
    assert!(started.elapsed() > Duration::from_secs(3));
    assert!(process.ended());
}

#[tokio::test]
async fn another_id_or_no_program_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let process = start_as("test.other", 1, folder.path());
    assert_eq!(ask(&process, "http://a/1").await.0, Err(Trouble::BadHello));

    let process = Process::start(
        Command::new(folder.path().join("nothing-here")),
        "test.none",
        1,
        hello(),
        folder.path().join("b.log"),
        mpsc::unbounded_channel().0,
    );
    let answer = ask(&process, "http://a/1").await.0;
    assert!(matches!(answer, Err(Trouble::NotStarted(_))), "{answer:?}");
}

#[cfg(unix)]
#[tokio::test]
async fn closing_its_input_ends_it() {
    let folder = tempfile::tempdir().unwrap();
    let ended = folder.path().join("ended");
    // `cat` ends when its input does; what comes after it shows it ended by itself.
    let script = r#"echo '{"jsonrpc":"2.0","id":0,"result":{"protocol":1,"id":"test.shell"}}'
        cat >/dev/null; : > "$1""#;
    let mut command = Command::new("/bin/sh");
    command.args(["-c", script, "sh"]).arg(&ended);
    let log = folder.path().join("c.log");
    let statuses = mpsc::unbounded_channel().0;
    let process = Process::start(command, "test.shell", 1, hello(), log, statuses);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!process.ended() && !ended.exists());
    drop(process);
    for _ in 0..200 {
        if ended.exists() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("it did not end");
}
