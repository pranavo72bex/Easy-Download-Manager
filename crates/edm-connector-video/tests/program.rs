// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector as EDM starts it, against a stand-in for YouTube: messages in, answers out.

use axum::extract::State;
use axum::http::{Method, Uri};
use edm_connector::rpc::{
    self, Fault, Hello, Hidden, Message, Network, Request, Resolve, Resolved, FAILED, NOT_MINE,
    PROTOCOL, TRY_LATER,
};
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

type Asked = Arc<Mutex<Vec<String>>>;

/// A stand-in for YouTube, which as a proxy answers for any host; and the addresses it was asked.
async fn stand_in() -> (String, Asked) {
    let asked = Asked::default();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let app = axum::Router::new()
        .fallback(answer)
        .with_state(asked.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (origin, asked)
}

async fn answer(State(asked): State<Asked>, method: Method, uri: Uri) -> String {
    asked.lock().unwrap().push(uri.to_string());
    let query = uri.query().unwrap_or_default();
    if query.contains("v=slowVideo01") {
        std::future::pending::<()>().await;
    }
    if uri.path() == "/playlist" {
        let video = json!({"lockupViewModel": {"contentId": "plainVideo1",
            "contentType": "LOCKUP_CONTENT_TYPE_VIDEO",
            "metadata": {"lockupMetadataViewModel": {"title": {"content": "One"}}}}});
        let data = json!({"metadata": {"playlistMetadataRenderer": {"title": "Main list"}},
            "contents": [video]});
        return format!("<html><script>var ytInitialData = {data};</script></html>");
    }
    if method == Method::GET && uri.path() == "/watch" {
        let config = json!({"PLAYER_JS_URL": "/s/player/x/base.js", "STS": 1, "VISITOR_DATA": "v"});
        return format!("<html><script>ytcfg.set({config});</script></html>");
    }
    let stream = |itag: u32, mime: &str, more: Value| {
        let mut stream = json!({"itag": itag, "mimeType": mime, "contentLength": "500",
            "url": format!("https://r1.example/{itag}")});
        stream
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        stream
    };
    let picture = |itag, width, height| {
        let size = json!({"width": width, "height": height, "fps": 30, "bitrate": width * height});
        stream(itag, "video/mp4; codecs=\"avc1.640028\"", size)
    };
    let sound = json!({"averageBitrate": 130_000});
    json!({"playabilityStatus": {"status": "OK"},
        "videoDetails": {"title": "Plain: one", "lengthSeconds": "19"},
        "streamingData": {"adaptiveFormats": [
            picture(137, 1920, 1080), picture(136, 1280, 720),
            stream(140, "audio/mp4; codecs=\"mp4a.40.2\"", sound)]}})
    .to_string()
}

struct Connector {
    child: Child,
    input: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    _data: tempfile::TempDir,
}

impl Connector {
    async fn start(youtube: &str, network: Network) -> Self {
        let mut connector = Self::ungreeted(youtube);
        let hello = Hello {
            protocol: PROTOCOL,
            edm: "0".into(),
            locale: "en".into(),
            data_dir: connector._data.path().display().to_string(),
            network,
        };
        connector.ask(0, Request::Hello(hello)).await;
        let welcome = json!({"protocol": PROTOCOL, "id": "edm.video"});
        assert_eq!(connector.answer().await, (0, Ok(welcome)));
        connector
    }

    fn ungreeted(youtube: &str) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_edm-connector-video"))
            .env("EDM_YOUTUBE_HOST", youtube)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        Self {
            input: child.stdin.take().unwrap(),
            lines: BufReader::new(child.stdout.take().unwrap()).lines(),
            child,
            _data: tempfile::tempdir().unwrap(),
        }
    }

    async fn say(&mut self, message: Message) {
        let line = rpc::write_line(&message).unwrap();
        self.input.write_all(line.as_bytes()).await.unwrap();
    }

    async fn ask(&mut self, number: u64, request: Request) {
        self.say(Message::Ask(number, Box::new(request))).await;
    }

    async fn resolve(&mut self, number: u64, url: &str, quality: &str) {
        let ask = Resolve {
            url: url.into(),
            settings: Hidden::default(),
            quality: Some(quality.into()),
            cookies: None,
            page: false,
        };
        self.ask(number, Request::Resolve(ask)).await;
    }

    async fn answer(&mut self) -> (u64, Result<Value, Fault>) {
        let line = tokio::time::timeout(Duration::from_secs(30), self.lines.next_line());
        let line = line.await.expect("no answer").unwrap().expect("it ended");
        match rpc::read_line(line.as_bytes(), &|_| true).unwrap() {
            Message::Answer(number, result) => (number, result),
            other => panic!("not an answer: {other:?}"),
        }
    }

    async fn reading(&mut self) -> Value {
        let result = self.answer().await.1.unwrap();
        match serde_json::from_value(result).unwrap() {
            Resolved::Reading(text) => serde_json::from_str(&text).unwrap(),
            other => panic!("not a reading: {other:?}"),
        }
    }
}

const VIDEO: &str = "https://www.youtube.com/watch?v=plainVideo1";

#[tokio::test]
async fn it_reads_the_kept_page() {
    let (youtube, _) = stand_in().await;
    let mut connector = Connector::start(&youtube, Network::default()).await;
    connector.resolve(1, VIDEO, "720/mp4").await;
    let reading = connector.reading().await;
    assert_eq!(reading["title"], "Plain: one");
    let chosen = reading["requested_formats"].to_string();
    assert!(chosen.contains("r1.example/136"), "{reading}");
    assert!(!chosen.contains("r1.example/137"), "{reading}");

    let list = "https://www.youtube.com/playlist?list=PLmain";
    connector.resolve(2, list, "best").await;
    let list = connector.reading().await.to_string();
    assert!(
        list.contains("Main list") && list.contains("plainVideo1"),
        "{list}"
    );

    connector.resolve(3, "https://example.com/a.zip", "").await;
    let (number, refused) = connector.answer().await;
    assert_eq!((number, refused.unwrap_err().code), (3, NOT_MINE));
}

#[tokio::test]
async fn it_goes_through_the_proxy_given() {
    let (proxy, asked) = stand_in().await;
    let network = Network {
        proxy: Some(Hidden(proxy)),
        ..Network::default()
    };
    let mut connector = Connector::start("http://video.invalid", network).await;
    connector.resolve(1, VIDEO, "best").await;
    assert_eq!(connector.reading().await["title"], "Plain: one");
    let asked = asked.lock().unwrap();
    assert!(asked.len() >= 2, "{asked:?}");
    let through = |a: &String| a.starts_with("http://video.invalid/");
    assert!(asked.iter().all(through), "{asked:?}");
}

#[tokio::test]
async fn it_reads_nothing_past_the_network_it_is_told() {
    let (youtube, asked) = stand_in().await;
    let mut early = Connector::ungreeted(&youtube);
    early.resolve(1, VIDEO, "best").await;
    assert_eq!(early.answer().await.1.unwrap_err().code, FAILED);

    let network = Network {
        only_through: Some("no such adapter".into()),
        ..Network::default()
    };
    let mut held = Connector::start(&youtube, network).await;
    held.resolve(1, VIDEO, "best").await;
    assert_eq!(held.answer().await.1.unwrap_err().code, TRY_LATER);
    assert!(asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_cancelled_one_is_answered_once_and_the_end_of_its_input_ends_it() {
    let (youtube, asked) = stand_in().await;
    let mut connector = Connector::start(&youtube, Network::default()).await;
    let slow = "https://www.youtube.com/watch?v=slowVideo01";
    connector.resolve(1, slow, "best").await;
    while asked.lock().unwrap().is_empty() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    // One read does not hold up another.
    connector.resolve(2, VIDEO, "best").await;
    assert_eq!(connector.answer().await.0, 2);
    connector.say(Message::Cancel(1)).await;
    let (number, cancelled) = connector.answer().await;
    assert_eq!((number, cancelled.unwrap_err().code), (1, FAILED));
    connector.say(Message::Cancel(1)).await;

    connector.resolve(3, slow, "best").await;
    drop(connector.input);
    let ended = tokio::time::timeout(Duration::from_secs(10), connector.child.wait());
    assert!(ended.await.expect("it stayed").unwrap().success());
    assert_eq!(connector.lines.next_line().await.unwrap(), None);
}

#[test]
fn its_manifest_is_one_edm_takes() {
    let (id, text) = edm_connector::manifest::WITH_EDM[0];
    let manifest = edm_connector::manifest::validate_manifest(text, id).unwrap();
    assert!(manifest.stays && manifest.wants_cookies());
    assert_eq!(
        (manifest.max_inflight, manifest.matchers.priority),
        (4, 100)
    );
}
