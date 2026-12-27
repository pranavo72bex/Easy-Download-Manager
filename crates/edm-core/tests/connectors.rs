// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Connectors as processes: what EDM makes of one that answers, and of one that misbehaves.

use axum::http::{header, HeaderMap, StatusCode, Uri};
use edm_core::connectors::manifest::{validate_manifest, Entrypoint, Mode};
use edm_core::connectors::queue_item::Standing;
use edm_core::connectors::rpc::{
    Bad, Copied, CopyAsk, CrawlAsk, Crawled, FinishedFile, Hello, Limits, Network, Request,
    Resolve, Resolved, Setup, Source, Start, PROTOCOL,
};
use edm_core::connectors::settings::{Set, Tag, Value};
use edm_core::connectors::{
    ask_once, command_for, Chosen, Connectors, Found, Process, Program, Trouble,
};
use edm_core::{download_torrent, Options, Update};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::{mpsc, watch};

mod common;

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
    let process = Process::start(shell, "test.shell", 1, hello());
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

/// Linux starts no file that is open for writing, as a program just installed can still be for a
/// moment, in another program that EDM starts just then.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn one_just_written_is_started_when_it_is_let_go() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("a");
    std::fs::copy(edm_test_support::connector_stand_in(), &file).unwrap();
    let held = std::fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .unwrap();
    let mut command = Command::new(&file);
    let refused = command.spawn().unwrap_err();
    assert_eq!(refused.kind(), std::io::ErrorKind::ExecutableFileBusy);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(20));
        drop(held);
    });
    let mut one = program(file, folder.path().join("a.log"));
    one.command.arg("--once");
    let answer = ask_once(one, &link("http://a/1"), mpsc::unbounded_channel().0).await;
    assert!(is_target(&answer, "http://a/1"), "{answer:?}");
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

/// The stand-in as a person's connector in `home`, for the links of a.localhost, switched on.
fn stays(home: &Path) -> Chosen {
    let id = "test.stand-in";
    let folder = home.join("connectors").join(id);
    std::fs::create_dir_all(&folder).unwrap();
    let file = format!("a{}", std::env::consts::EXE_SUFFIX);
    std::fs::copy(edm_test_support::connector_stand_in(), folder.join(&file)).unwrap();
    let text = format!(
        r#"{{"name":"A","entrypoint":"{file}","stays":true,"matchers":{{"domains":["a.localhost"]}}}}"#
    );
    Chosen {
        found: Found {
            id: id.into(),
            folder: Some(folder),
            manifest: Ok(validate_manifest(&text, id).unwrap()),
        },
        enabled: true,
        cookies: false,
        finished: false,
        settings: Vec::new(),
        place: None,
    }
}

#[tokio::test]
async fn one_that_stays_is_started_when_asked_and_afresh_when_changed() {
    let home = tempfile::tempdir().unwrap();
    let id = "test.stand-in";
    let mut chosen = stays(home.path());
    let all = Connectors::new(home.path().to_owned(), hello());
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

#[tokio::test]
async fn an_idle_one_is_ended() {
    let folder = tempfile::tempdir().unwrap();
    let process = start_as("test.stand-in", 1, folder.path());
    assert!(is_target(
        &ask(&process, "http://a/1").await.0,
        "http://a/1"
    ));
    // Only now: a paused clock would run past the time its first answers may take.
    tokio::time::pause();
    pass(59).await;
    assert!(!process.ended());
    pass(2).await;
    assert!(process.ended() && process.rested());
}

/// The paused clock moved on by `seconds`, one at a time. Not a sleep: Windows reads a program's
/// pipes on a blocking thread, and tokio's paused clock stands still while one runs.
async fn pass(seconds: u64) {
    // Each task's turn first, to set its timers by the time before, and after each step, to act
    // on those that ran out.
    tokio::task::yield_now().await;
    for _ in 0..seconds {
        tokio::time::advance(Duration::from_secs(1)).await;
        tokio::task::yield_now().await;
    }
}

/// A site read and an offline copy go to the connector, which says how far it has come.
#[tokio::test]
async fn a_connector_can_be_asked_to_read_a_site_and_copy_it() {
    let home = tempfile::tempdir().unwrap();
    let id = "test.stand-in";
    let all = Connectors::new(home.path().to_owned(), hello());
    all.set(vec![stays(home.path())]);
    let (say, _said) = mpsc::unbounded_channel();
    let (pages, mut seen) = watch::channel((0usize, 0usize));
    let (_tell, stop) = watch::channel(false);
    let ask = CrawlAsk {
        page: "http://a/".into(),
        ..CrawlAsk::default()
    };
    let found: Crawled = all
        .crawl(id, ask, say.clone(), Some(pages), stop.clone())
        .await
        .unwrap();
    assert_eq!(found.pages, 3);
    assert!(!found.stopped);
    assert_eq!(
        found.files,
        ["https://example.com/a.zip", "https://example.com/b.zip"]
    );
    assert_eq!(*seen.borrow_and_update(), (1, 2));

    let ask = CopyAsk {
        scope: CrawlAsk {
            page: "http://a/".into(),
            ..CrawlAsk::default()
        },
        folder: "/tmp/site".into(),
    };
    let copied: Copied = all.copy(id, ask, say, None, stop).await.unwrap();
    assert_eq!(copied.pages, 2);
    assert_eq!(copied.resources, 9);
    assert_eq!(copied.index, "/tmp/site/index.html");
    assert!(!copied.stopped);
}

/// Stopping a site read keeps what it had found.
#[tokio::test]
async fn stopping_a_site_read_keeps_what_it_found() {
    let home = tempfile::tempdir().unwrap();
    let id = "test.stand-in";
    let all = Connectors::new(home.path().to_owned(), hello());
    all.set(vec![stays(home.path())]);
    let (say, _said) = mpsc::unbounded_channel();
    let (pages, mut seen) = watch::channel((0usize, 0usize));
    let (tell, stop) = watch::channel(false);
    let ask = CrawlAsk {
        page: "http://a/hold".into(),
        ..CrawlAsk::default()
    };
    let reading = all.crawl(id, ask, say, Some(pages), stop);
    tokio::pin!(reading);
    tokio::select! {
        _ = seen.changed() => {}
        answer = &mut reading => panic!("answered before stopping: {answer:?}"),
    }
    assert_eq!(*seen.borrow_and_update(), (1, 2));
    tell.send(true).unwrap();
    let found = reading.await.unwrap();
    assert!(found.stopped);
    assert_eq!(found.pages, 1);
    assert_eq!(found.files, ["https://example.com/partial.zip"]);
}

/// To be ended so is no failure, however often; the next link starts it again.
#[tokio::test]
async fn an_idle_one_is_started_again() {
    let home = tempfile::tempdir().unwrap();
    let all = connectors(home.path());
    for _ in 0..4 {
        let said = mpsc::unbounded_channel().0;
        let answer = all.call("test.stand-in", link("http://a/1"), said).await;
        assert!(is_target(&answer, "http://a/1"), "{answer:?}");
        tokio::time::pause();
        pass(61).await;
        tokio::time::resume();
        assert_eq!(all.standing("test.stand-in"), Standing::Active);
    }
}

/// One of each form is told of a finished download where it asks for that and may be, and no other.
#[tokio::test]
async fn a_finished_download_is_told_to_those_allowed() {
    let id = "test.stand-in";
    let file = |url: &str| FinishedFile {
        name: "a.zip".into(),
        path: "/home/me/a.zip".into(),
        size: Some(7),
        url: url.into(),
    };
    for short in [true, false] {
        let home = tempfile::tempdir().unwrap();
        let mut one = stays(home.path());
        if short {
            let folder = one.found.folder.clone().unwrap();
            let once = format!("once{}", std::env::consts::EXE_SUFFIX);
            std::fs::copy(edm_test_support::connector_stand_in(), folder.join(&once)).unwrap();
            let manifest = one.found.manifest.as_mut().unwrap();
            manifest.entrypoint = Entrypoint::Same(once);
            manifest.stays = false;
        }
        let all = Connectors::new(home.path().to_owned(), hello());
        let tell = |wants: bool, allowed: bool, enabled: bool| {
            let mut one = one.clone();
            let asked = wants.then(|| "finished".to_owned());
            one.found.manifest.as_mut().unwrap().wants = asked.into_iter().collect();
            one.finished = allowed;
            one.enabled = enabled;
            all.set(vec![one]);
            all.told_of_finished()
        };
        assert!(tell(false, true, true).is_empty());
        assert!(tell(true, false, true).is_empty());
        assert!(tell(true, true, false).is_empty());
        assert_eq!(tell(true, true, true), [id]);

        let told = all.tell_finished(id, file("http://a/tell")).await;
        assert_eq!(told, Ok(()));
        let bad = if short {
            "http://a/error"
        } else {
            "http://a/rubbish"
        };
        assert!(all.tell_finished(id, file(bad)).await.is_err());
        if short {
            let log = home.path().join(format!("connectors/{id}.log"));
            let given = || std::fs::read_to_string(&log).unwrap_or_default();
            all.tell_finished(id, file("http://a/tell")).await.unwrap();
            for _ in 0..200 {
                if given().ends_with('\n') {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            assert!(
                given().contains(r#""path":"/home/me/a.zip""#),
                "{}",
                given()
            );
        }
    }
}

/// The stand-in in `home`, as EDM's connectors.
fn connectors(home: &Path) -> Arc<Connectors> {
    let all = Connectors::new(home.to_owned(), hello());
    all.set(vec![stays(home)]);
    Arc::new(all)
}

/// The stand-in as one that runs downloads, as the options of a row name it.
fn engine(home: &Path) -> Options {
    let mut one = stays(home);
    one.found.manifest.as_mut().unwrap().modes = vec![Mode::Engine];
    let all = Connectors::new(home.to_owned(), hello());
    all.set(vec![one]);
    Options {
        connectors: Some(Arc::new(all)),
        connector: Some("test.stand-in".into()),
        ..common::options(home)
    }
}

/// What a request was: its address's `?…`, its `X-Stand-In` and the byte it starts from.
type Asked = Arc<Mutex<Vec<(String, bool, usize)>>>;

/// Serves `body`, in ranges, at `/f.bin`.
async fn serve(body: Vec<u8>) -> (String, Asked) {
    let asked = Asked::default();
    let seen = asked.clone();
    let get = move |uri: Uri, headers: HeaderMap| async move {
        let range = headers.get(header::RANGE).and_then(|r| r.to_str().ok());
        let (from, to) = range
            .and_then(|r| r.strip_prefix("bytes=")?.split_once('-'))
            .unwrap_or(("0", ""));
        let from: usize = from.parse().unwrap();
        let to = to
            .parse()
            .map_or(body.len(), |to: usize| (to + 1).min(body.len()));
        let query = uri.query().unwrap_or_default().to_owned();
        let own = headers.contains_key("x-stand-in");
        seen.lock().unwrap().push((query, own, from));
        let range = format!("bytes {from}-{}/{}", to - 1, body.len());
        let headers = [
            (header::CONTENT_RANGE, range),
            (header::ETAG, "\"1\"".into()),
        ];
        (
            StatusCode::PARTIAL_CONTENT,
            headers,
            body[from..to].to_vec(),
        )
    };
    let app = axum::Router::new().route("/f.bin", axum::routing::get(get));
    let address = common::serve(app).await;
    (format!("http://{address}/f.bin"), asked)
}

fn body(len: usize) -> Vec<u8> {
    (0..len).map(|at| (at * 7 % 251) as u8).collect()
}

#[tokio::test]
async fn a_resolved_link_is_downloaded() {
    let home = common::tempdir();
    let (file, asked) = serve(body(3000)).await;
    let options = common::options(home.path());
    let rows = edm_core::DownloadList::new(edm_core::client(), options, 1);
    rows.set_connectors(connectors(home.path()));
    let link = format!("http://a.localhost/?to={file}");
    let id = rows.add(&link).await.unwrap();
    rows.run().await;
    let row = rows.get(id).await.unwrap();
    assert_eq!(row.state, edm_core::State::Completed);
    assert_eq!(
        (row.url.clone(), row.said.as_str()),
        (link, ""),
        "the row is as it was"
    );
    let got = std::fs::read(home.path().join("out/found.bin")).unwrap();
    assert!(got == body(3000));
    let asked = asked.lock().unwrap();
    assert!(!asked.is_empty(), "nothing was fetched");
    assert!(
        asked.iter().all(|(query, own, _)| *own && query == "ask=1"),
        "{asked:?}"
    );
}

#[tokio::test]
async fn a_resumed_one_is_resolved_again_and_keeps_its_bytes() {
    const LEN: usize = 3 << 20;
    let home = common::tempdir();
    let (file, asked) = serve(body(LEN)).await;
    let mut options = common::options(home.path());
    options.connections = 1;
    options.connectors = Some(connectors(home.path()));
    options.limiter = edm_core::Limiter::new(1 << 20);
    let link = format!("http://a.localhost/?to={file}");
    let control = options.control.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        control.pause();
    });
    let stopped = edm_core::download(&edm_core::client(), &link, &options).await;
    assert!(
        matches!(stopped, Err(edm_core::Error::Paused)),
        "{stopped:?}"
    );
    let before = asked.lock().unwrap().len();

    options.control = edm_core::Control::new();
    options.limiter = edm_core::Limiter::unlimited();
    let done = edm_core::download(&edm_core::client(), &link, &options).await;
    assert!(std::fs::read(done.unwrap().path).unwrap() == body(LEN));
    let asked = asked.lock().unwrap();
    assert!(asked[..before].iter().all(|(query, ..)| query == "ask=1"));
    assert!(asked[before..].iter().all(|(query, ..)| query == "ask=2"));
    let from = asked[before..].iter().map(|(.., from)| *from).max();
    assert!(from > Some(256 << 10), "it started over: {asked:?}");
}

/// A list whose one row's link names three files, run until nothing is left to do.
async fn three(home: &Path) -> (edm_core::DownloadList, String, Asked) {
    let (file, asked) = serve(body(3000)).await;
    let rows = edm_core::DownloadList::new(edm_core::client(), common::options(home), 1);
    rows.set_connectors(connectors(home));
    let link = format!("http://a.localhost/?three&to={file}");
    let with = edm_core::AddOptions {
        queue: "Mine".into(),
        save_dir: Some(home.join("mine").display().to_string()),
        ..Default::default()
    };
    rows.add_with(&link, with).await.unwrap();
    rows.add(&file).await.unwrap();
    rows.run().await;
    (rows, link, asked)
}

#[tokio::test]
async fn three_targets_are_three_rows() {
    let home = common::tempdir();
    let (rows, link, _) = three(home.path()).await;
    let all = rows.list().await;
    assert_eq!(all.len(), 4, "the last is not the connector's");
    let names = ["found.bin", "found-2.bin", "found-3.bin"];
    for (at, name) in names.into_iter().enumerate() {
        let row = &all[at];
        assert_eq!(row.state, edm_core::State::Completed, "{name}");
        assert_eq!((&row.url, &*row.queue), (&link, "Mine"));
        assert_eq!((&*row.filename, row.target), (name, Some(at as u32)));
        assert!(std::fs::read(home.path().join("mine").join(name)).unwrap() == body(3000));
    }
}

#[tokio::test]
async fn resuming_the_third_fetches_the_third() {
    let home = common::tempdir();
    let (rows, _, asked) = three(home.path()).await;
    let third = rows.list().await[2].id;
    asked.lock().unwrap().clear();
    std::fs::remove_file(home.path().join("mine/found-3.bin")).unwrap();
    assert!(rows.redownload(third).await);
    rows.run().await;
    assert_eq!(rows.list().await.len(), 4, "it was taken apart again");
    let asked = asked.lock().unwrap();
    assert!(!asked.is_empty(), "nothing was fetched");
    assert!(
        asked.iter().all(|(query, ..)| query.ends_with("-3")),
        "{asked:?}"
    );
}

/// A list whose one row, already fetched through its connector, is asked for again; and the
/// connector's switch.
async fn asked_again(home: &Path) -> (edm_core::DownloadList, edm_core::Id, impl Fn(bool)) {
    let (file, _) = serve(body(3000)).await;
    let (all, chosen) = (connectors(home), stays(home));
    let rows = edm_core::DownloadList::new(edm_core::client(), common::options(home), 1);
    rows.set_connectors(Arc::clone(&all));
    let id = rows
        .add(&format!("http://a.localhost/?to={file}"))
        .await
        .unwrap();
    rows.run().await;
    let row = rows.get(id).await.unwrap();
    assert_eq!(row.state, edm_core::State::Completed);
    assert_eq!(
        (row.connector.as_deref(), row.target),
        (Some("test.stand-in"), None)
    );
    assert!(rows.redownload(id).await);
    let switch = move |enabled| {
        all.set(vec![Chosen {
            enabled,
            ..chosen.clone()
        }])
    };
    (rows, id, switch)
}

#[tokio::test]
async fn off_pauses_and_on_goes_on() {
    let home = common::tempdir();
    let (rows, id, switch) = asked_again(home.path()).await;
    switch(false);
    rows.run().await;
    let row = rows.get(id).await.unwrap();
    assert_eq!(row.state, edm_core::State::Paused);
    assert!(row.needs_connector && row.said.ends_with("which is off"));
    assert!(
        rows.has_work().await,
        "a row held for its connector is looked at"
    );
    assert!(!rows.held().await, "nothing to wait for while it is off");

    switch(true);
    assert!(rows.held().await, "it can go on");
    rows.run().await;
    let row = rows.get(id).await.unwrap();
    assert_eq!(row.state, edm_core::State::Completed);
    assert!(!row.needs_connector && row.said.is_empty());
}

#[tokio::test]
async fn one_a_person_paused_stays_paused() {
    let home = common::tempdir();
    let (rows, id, switch) = asked_again(home.path()).await;
    switch(false);
    rows.run().await;
    assert!(rows.get(id).await.unwrap().needs_connector);
    rows.pause_all().await;
    switch(true);
    assert!(!rows.held().await);
    rows.run().await;
    let row = rows.get(id).await.unwrap();
    assert_eq!(row.state, edm_core::State::Paused);
    assert!(!row.needs_connector);
}

#[tokio::test]
async fn an_old_queue_file_reads_the_same() {
    let home = common::tempdir();
    let store = home.path().join("queue.json");
    let list = || edm_core::DownloadList::new(edm_core::client(), common::options(home.path()), 1);
    let first = list();
    first.persist_to(store.clone()).await;
    first.add("http://b.localhost/f.bin").await.unwrap();
    first.flush().await;
    let old = std::fs::read_to_string(&store).unwrap();
    for word in ["connector", "target"] {
        assert!(!old.contains(word), "{word}: {old}");
    }
    let second = list();
    second.persist_to(store.clone()).await;
    std::fs::remove_file(&store).unwrap();
    second.flush().await;
    assert_eq!(std::fs::read_to_string(&store).unwrap(), old);
}

/// The one a person picked is what the connector is asked for; nobody having picked, its first.
#[tokio::test]
async fn the_picked_choice_is_asked_for() {
    let home = common::tempdir();
    let (file, _) = serve(body(3000)).await;
    let rows = edm_core::DownloadList::new(edm_core::client(), common::options(home.path()), 1);
    rows.set_connectors(connectors(home.path()));
    let link = format!("http://a.localhost/?pick&to={file}");
    let with = edm_core::AddOptions {
        quality: Some("large".into()),
        ..Default::default()
    };
    rows.add_with(&link, with).await.unwrap();
    rows.add(&link.replace("?pick", "?pick=2")).await.unwrap();
    rows.run().await;
    let names: Vec<String> = rows
        .list()
        .await
        .iter()
        .map(|r| r.filename.clone())
        .collect();
    assert_eq!(names, ["foundlarge.bin", "foundsmall.bin"]);
}

#[tokio::test]
async fn no_connector_changes_nothing() {
    let home = common::tempdir();
    let (file, asked) = serve(body(3000)).await;
    let mut options = common::options(home.path());
    options.connectors = Some(connectors(home.path()));
    let done = edm_core::download(&edm_core::client(), &file, &options).await;
    assert_eq!(done.unwrap().path, home.path().join("out/f.bin"));
    assert!(asked
        .lock()
        .unwrap()
        .iter()
        .all(|(query, own, _)| !own && query.is_empty()));
    assert!(
        !home.path().join("connector-data").exists(),
        "it was started"
    );
}

/// EDM at rest, and with a plain file, runs neither of the connectors that come with it; a link one
/// takes starts that one alone.
#[tokio::test]
async fn nothing_runs_until_it_is_needed() {
    let home = common::tempdir();
    let (file, _) = serve(body(3000)).await;
    let options = common::torrents(home.path());
    let ran = |id: &str| home.path().join("connector-data").join(id).exists();
    let done = edm_core::download(&edm_core::client(), &file, &options).await;
    assert_eq!(done.unwrap().path, home.path().join("out/f.bin"));
    assert!(!home.path().join("connector-data").exists(), "at rest");

    let all = options.connectors.as_ref().unwrap();
    let said = mpsc::unbounded_channel().0;
    let page = file.replace("f.bin", "page");
    let _ = all.call("edm.video", link(&page), said).await;
    assert!(ran("edm.video") && !ran("edm.torrent"));
}

#[tokio::test]
async fn a_pause_ends_the_asking() {
    let home = common::tempdir();
    let mut options = common::options(home.path());
    options.connectors = Some(connectors(home.path()));
    let control = options.control.clone();
    let client = edm_core::client();
    let row = edm_core::download(&client, "http://a.localhost/hang", &options);
    let pause = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        control.pause();
    };
    let ended = async { tokio::join!(row, pause).0 };
    let ended = tokio::time::timeout(Duration::from_secs(10), ended).await;
    assert!(
        matches!(ended, Ok(Err(edm_core::Error::Paused))),
        "{ended:?}"
    );
}

#[tokio::test]
async fn trying_downloads_nothing() {
    let home = common::tempdir();
    let (file, asked) = serve(body(3000)).await;
    let all = Connectors::new(home.path().to_owned(), hello());
    let mut one = stays(home.path());
    one.enabled = false;
    all.set(vec![one]);
    let id = "test.stand-in";

    let tried = all
        .try_link(id, &format!("http://a.localhost/?to={file}"))
        .await;
    let Ok(Resolved::Targets(targets)) = &tried.answer else {
        panic!("{tried:?}");
    };
    assert_eq!(targets[0].url, format!("{file}?ask=1"));
    assert!(tried.takes);
    assert_eq!(tried.log, ["ended"]);
    assert!(asked.lock().unwrap().is_empty(), "the file was fetched");
    assert_eq!(all.route("http://a.localhost/1"), None, "it is still off");

    let tried = all.try_link(id, "http://b.localhost/chatty").await;
    assert!(tried.answer.is_ok() && !tried.takes, "{tried:?}");
    assert_eq!((tried.log.len(), tried.log[0].as_str()), (20, "11"));
    let tried = all.try_link(id, "http://a.localhost/end").await;
    assert!(tried.answer.is_err(), "{tried:?}");
}

/// `name` over and over, as long as each of the stand-in's files.
fn over(name: &str) -> Vec<u8> {
    name.bytes().cycle().take(64).collect()
}

#[tokio::test]
async fn two_rows_do_not_mix() {
    let home = tempfile::tempdir().unwrap();
    let shared = engine(home.path());
    let row = |name: &'static str, only: Option<Vec<usize>>| {
        let mut options = shared.clone();
        options.parts_dir = home.path().join("parts").join(name);
        options.torrent.only = only;
        async move {
            let url = format!("magnet:?dn={name}");
            download_torrent(&edm_core::client(), &url, &options, None).await
        }
    };
    let (a, b) = tokio::join!(row("aa", Some(vec![0])), row("bbb", None));
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!((a.bytes, b.bytes), (64, 128));
    let read = |at: &Path, name| std::fs::read(at.join(name)).unwrap();
    assert_eq!(read(&a.path, "one.bin"), over("aa"));
    assert!(!a.path.join("two.bin").exists());
    assert_eq!(read(&b.path, "one.bin"), over("bbb"));
    assert_eq!(read(&b.path, "two.bin"), over("bbb"));
}

#[tokio::test]
async fn ended_halfway_it_goes_on_from_its_bytes() {
    let home = tempfile::tempdir().unwrap();
    let options = engine(home.path());
    let client = edm_core::client();
    let run = || download_torrent(&client, "magnet:?halfway=ab", &options, None);
    let said = run().await.unwrap_err().to_string();
    assert!(said.contains("try again"), "{said}");
    let staged = options.parts_dir.join("files");
    let has = |name| std::fs::metadata(staged.join(name)).map_or(0, |m| m.len());
    let has = has("one.bin") + has("two.bin");
    assert!((64..128).contains(&has), "{has}");
    // The stand-in ends halfway again where it finds nothing of its own.
    let done = run().await.unwrap();
    assert_eq!(done.bytes, 128);
    assert_eq!(
        std::fs::read(done.path.join("two.bin")).unwrap(),
        over("ab")
    );
}

/// "Finished", said of the first files alone, is not the end once the next ones are asked for.
#[tokio::test]
async fn an_old_status_does_not_end_the_next_files() {
    let home = tempfile::tempdir().unwrap();
    let mut options = engine(home.path());
    options.torrent.only = Some(vec![0]);
    options.torrent.tiers = vec![vec![0], vec![1]];
    let client = edm_core::client();
    let done = download_torrent(&client, "magnet:?seldom=ab", &options, None);
    let done = done.await.unwrap();
    let two = std::fs::read(done.path.join("two.bin")).unwrap_or_default();
    assert_eq!((done.bytes, two), (128, over("ab")));
}

/// What starts `link` in `home`, all of it.
fn starts(link: &str, home: &Path) -> Start {
    Start {
        row: 0,
        source: Source::Url(link.into()),
        dir: home.to_string_lossy().into_owned(),
        only: None,
        trackers: Vec::new(),
        limits: Limits::default(),
        setup: Setup::default(),
    }
}

/// Its files are there and it goes on: a row to run, however long nothing is asked of it.
#[tokio::test]
async fn a_sharing_one_is_not_ended() {
    let home = tempfile::tempdir().unwrap();
    let all = connectors(home.path());
    let said = mpsc::unbounded_channel().0;
    let start = starts("magnet:?dn=ab", home.path());
    let (_, row) = all.start("test.stand-in", start, said).await.unwrap();
    while !row.status().unwrap().is_some_and(|(_, s)| s.finished) {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    tokio::time::pause();
    pass(61).await;
    tokio::time::resume();
    // The paused clock ran past what it said meanwhile.
    while row.status() == Err(Trouble::Silent) {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(matches!(row.status(), Ok(Some((_, s))) if s.finished));
}

#[tokio::test]
async fn a_silent_row_fails_and_keeps_its_connector() {
    let home = tempfile::tempdir().unwrap();
    let all = connectors(home.path());
    let start = starts("magnet:?silent=a", home.path());
    let said = mpsc::unbounded_channel().0;
    let (_, row) = all.start("test.stand-in", start, said).await.unwrap();
    assert_eq!(row.status(), Ok(None));
    tokio::time::pause();
    pass(61).await;
    // Not `Ended`: with a row to run it is not idle.
    assert_eq!(row.status(), Err(Trouble::Silent));
}

/// Options whose links the stand-in runs itself, and cannot say where their files are.
async fn run_by_connector(home: &Path) -> edm_core::Options {
    let mut chosen = stays(home);
    chosen.found.manifest.as_mut().unwrap().modes = vec![Mode::Engine];
    let all = Connectors::new(home.to_owned(), hello());
    all.set(vec![chosen]);
    let mut options = common::options(home);
    options.connectors = Some(std::sync::Arc::new(all));
    options
}

#[tokio::test]
async fn it_is_placed_as_any_download() {
    let home = tempfile::tempdir().unwrap();
    let options = run_by_connector(home.path()).await;
    let (tell, mut told) = mpsc::channel(256);
    let link = "http://a.localhost/?dn=abc";
    let done = edm_core::download_reporting(&edm_core::client(), link, &options, Some(tell)).await;
    let done = done.unwrap();
    assert_eq!(done.path, options.dest_dir.join("abc"));
    assert_eq!(
        std::fs::read(done.path.join("one.bin")).unwrap(),
        over("abc")
    );
    assert_eq!(
        std::fs::read(done.path.join("two.bin")).unwrap(),
        over("abc")
    );
    let (mut files, mut swarm) = (Vec::new(), false);
    while let Some(update) = told.recv().await {
        match update {
            Update::Files(all) => files = all,
            Update::Swarm(_) => swarm = true,
            _ => {}
        }
    }
    let files: Vec<_> = files.iter().map(|f| (f.name.as_str(), f.size)).collect();
    assert_eq!(files, [("one.bin", 64), ("two.bin", 64)]);
    assert!(swarm);
}

#[tokio::test]
async fn a_file_outside_its_folder_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let options = run_by_connector(home.path()).await;
    let link = "http://a.localhost/?outside=abc";
    let said = edm_core::download(&edm_core::client(), link, &options).await;
    let said = said.unwrap_err().to_string();
    assert!(said.contains("outside its own folder"), "{said}");
    assert!(!options.dest_dir.join("abc").exists());
}
