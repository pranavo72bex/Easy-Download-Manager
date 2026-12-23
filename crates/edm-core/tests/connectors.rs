// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Connectors as processes: what EDM makes of one that answers, and of one that misbehaves.

use edm_core::connectors::manifest::validate_manifest;
use edm_core::connectors::queue_item::Standing;
use edm_core::connectors::rpc::{Bad, Hello, Network, Request, Resolve, Resolved, PROTOCOL};
use edm_core::connectors::settings::{Set, Tag, Value};
use edm_core::connectors::{
    ask_once, command_for, Chosen, Connectors, Found, Process, Program, Trouble,
};
use std::path::{Path, PathBuf};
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

fn program(file: PathBuf, log: PathBuf) -> Program {
    Program {
        command: Command::new(file),
        log,
        secrets: Vec::new(),
    }
}

fn link(url: &str) -> Resolve {
    Resolve {
        url: url.into(),
        settings: Default::default(),
        quality: None,
        cookies: None,
        page: false,
    }
}

fn start_as(id: &str, max_inflight: u32, folder: &Path) -> Process {
    Process::start(
        program(
            edm_test_support::connector_stand_in(),
            folder.join("logs/a.log"),
        ),
        id,
        max_inflight,
        hello(),
        mpsc::unbounded_channel().0,
    )
}

/// What the stand-in answers for `url`, and what it said meanwhile.
async fn ask(process: &Process, url: &str) -> (Result<Resolved, Trouble>, Vec<String>) {
    let request = Request::Resolve(link(url));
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
        program(
            folder.path().join("nothing-here"),
            folder.path().join("b.log"),
        ),
        "test.none",
        1,
        hello(),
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
    let mut shell = program("/bin/sh".into(), folder.path().join("c.log"));
    shell.command.args(["-c", script, "sh"]).arg(&ended);
    let statuses = mpsc::unbounded_channel().0;
    let process = Process::start(shell, "test.shell", 1, hello(), statuses);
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

/// What the stand-in's short form answers for `ask`, and what it said meanwhile.
async fn once(ask: Resolve, folder: &Path) -> (Result<Resolved, Trouble>, Vec<String>) {
    let file = edm_test_support::connector_stand_in();
    let mut command = command_for(&file, &folder.join("data")).unwrap();
    command.arg("--once");
    let (say, mut said) = mpsc::unbounded_channel();
    let program = Program {
        command,
        log: folder.join("once.log"),
        secrets: vec!["key".into(), "key-1234".into()],
    };
    let answer = ask_once(program, &ask, say).await;
    let mut words = Vec::new();
    while let Ok(word) = said.try_recv() {
        words.push(word);
    }
    (answer, words)
}

#[tokio::test]
async fn one_line_in_one_answer_out() {
    let folder = tempfile::tempdir().unwrap();
    let (answer, said) = once(link("http://a/1"), folder.path()).await;
    assert!(is_target(&answer, "http://a/1"), "{answer:?}");
    assert_eq!(said, ["Looking"]);
}

#[tokio::test]
async fn no_answer_is_said_in_words() {
    let folder = tempfile::tempdir().unwrap();
    for (url, words) in [
        ("http://a/end", "My site stopped without an answer"),
        ("http://a/error", "Sign in first"),
    ] {
        let why = once(link(url), folder.path()).await.0.unwrap_err();
        assert_eq!(why.words("My site"), words);
    }
}

#[tokio::test]
async fn a_secret_is_hidden_in_the_log() {
    let folder = tempfile::tempdir().unwrap();
    let mut ask = link("http://a/tell");
    ask.settings.0.insert("api".into(), "key-1234".into());
    once(ask, folder.path()).await.0.unwrap();
    // The log is written apart from the answer.
    for _ in 0..200 {
        let log = std::fs::read_to_string(folder.path().join("once.log")).unwrap_or_default();
        if log.ends_with('\n') {
            assert!(log.contains(r#""api":"•••""#), "{log}");
            assert!(!log.contains("1234"), "{log}");
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("nothing was logged");
}

#[tokio::test]
async fn edms_variables_are_not_passed() {
    // Asked in a process of its own that has one: a test may not change its own variables.
    const ASKED: &str = "EDM_HOME";
    if std::env::var_os(ASKED).is_none_or(|v| v != "a-test") {
        let this = std::env::current_exe().unwrap();
        let mut again = std::process::Command::new(this);
        again.args(["--exact", "edms_variables_are_not_passed"]);
        assert!(again.env(ASKED, "a-test").status().unwrap().success());
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let answer = once(link("http://a/env"), folder.path()).await.0;
    let Ok(Resolved::Targets(all)) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(all[0].filename.as_deref(), Some("0"));
}

#[tokio::test]
async fn one_that_stays_is_started_when_asked_and_afresh_when_changed() {
    let home = tempfile::tempdir().unwrap();
    let id = "test.stand-in";
    let folder = home.path().join("connectors").join(id);
    std::fs::create_dir_all(&folder).unwrap();
    let file = format!("a{}", std::env::consts::EXE_SUFFIX);
    std::fs::copy(edm_test_support::connector_stand_in(), folder.join(&file)).unwrap();
    let text = format!(
        r#"{{"name":"A","entrypoint":"{file}","stays":true,"matchers":{{"domains":["a.example"]}}}}"#
    );
    let mut chosen = Chosen {
        found: Found {
            id: id.into(),
            folder: Some(folder),
            manifest: Ok(validate_manifest(&text, id).unwrap()),
        },
        enabled: true,
        cookies: false,
        settings: Vec::new(),
        place: None,
    };
    let all = Connectors::new(home.path().to_owned(), hello(), mpsc::unbounded_channel().0);
    let call = |url| all.call(id, link(url), mpsc::unbounded_channel().0);
    all.set(vec![chosen.clone()]);
    assert!(!home.path().join("connector-data").exists(), "not started");
    assert!(is_target(&call("http://a/1").await, "http://a/1"));
    let german = Hello {
        locale: "de".into(),
        ..hello()
    };
    all.greet(german);
    let Ok(Resolved::Targets(told)) = call("http://a/1").await else {
        panic!("no answer");
    };
    assert_eq!(told[0].filename.as_deref(), Some("de"), "not greeted again");
    for _ in 0..3 {
        assert_eq!(call("http://a/end").await, Err(Trouble::Ended));
    }
    all.set(vec![chosen.clone()]);
    assert_eq!(all.standing(id), Standing::Broken, "nothing was changed");
    chosen.settings.push(Set {
        key: "a".into(),
        tag: Tag::Bool,
        value: Value::Bool(true),
    });
    all.set(vec![chosen]);
    assert!(is_target(&call("http://a/2").await, "http://a/2"));
}
