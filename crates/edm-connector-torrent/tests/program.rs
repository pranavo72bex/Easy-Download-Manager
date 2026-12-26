// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector as EDM starts it: programs that fetch from one another on this computer, a
//! stand-in tracker telling each where the others are.

use axum::extract::{ConnectInfo, RawQuery, State as Shared};
use edm_connector::rpc::{
    self, Done, Fault, Hello, Hidden, Limits, Message, Network, Notice, Request, Setup, Source,
    Start, Started, State, Status, FAILED, PROTOCOL,
};
use serde_json::{json, Value};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader, Lines};
use tokio::net::{TcpListener, TcpStream};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

/// What the engine announces where it takes no peers.
const NOT_LISTENING: u16 = 4240;

/// Who announced: the port each said it listens on, and the address it asked from.
type Announced = Arc<Mutex<Vec<(u16, SocketAddr)>>>;

async fn announce(
    Shared(announced): Shared<Announced>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    RawQuery(query): RawQuery,
) -> Vec<u8> {
    let query = query.unwrap_or_default();
    let port = query.split('&').find_map(|p| p.strip_prefix("port="));
    let port = port.unwrap().parse().unwrap();
    let mut announced = announced.lock().unwrap();
    announced.push((port, from));
    let mut others: Vec<u16> = announced.iter().map(|(p, _)| *p).collect();
    others.retain(|p| *p != port && *p != NOT_LISTENING);
    others.sort_unstable();
    others.dedup();
    let mut body = format!("d8:intervali60e5:peers{}:", others.len() * 6).into_bytes();
    for other in others {
        body.extend_from_slice(&Ipv4Addr::LOCALHOST.octets());
        body.extend_from_slice(&other.to_be_bytes());
    }
    body.push(b'e');
    body
}

async fn tracker() -> (String, Announced) {
    let announced = Announced::default();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}/announce", listener.local_addr().unwrap());
    let app = axum::Router::new()
        .route("/announce", axum::routing::get(announce))
        .with_state(announced.clone())
        .into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (address, announced)
}

/// A SOCKS5 server that relays each connection, and the addresses it went out from.
async fn relay() -> (String, Arc<Mutex<Vec<SocketAddr>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy = format!("socks5h://{}", listener.local_addr().unwrap());
    let went = Arc::new(Mutex::new(Vec::new()));
    let kept = went.clone();
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            let kept = kept.clone();
            tokio::spawn(async move {
                let mut head = [0; 2];
                client.read_exact(&mut head).await?;
                client.read_exact(&mut vec![0; head[1].into()]).await?;
                client.write_all(&[5, 0]).await?;
                let mut asked = [0; 4];
                client.read_exact(&mut asked).await?;
                // The addresses here are all IPv4, written as such or as a name.
                let ip = if asked[3] == 1 {
                    Ipv4Addr::from_bits(client.read_u32().await?)
                } else {
                    let mut name = vec![0; client.read_u8().await?.into()];
                    client.read_exact(&mut name).await?;
                    String::from_utf8_lossy(&name).parse().unwrap()
                };
                let mut server = TcpStream::connect((ip, client.read_u16().await?)).await?;
                kept.lock().unwrap().push(server.local_addr()?);
                client.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
                tokio::io::copy_bidirectional(&mut client, &mut server).await
            });
        }
    });
    (proxy, went)
}

struct Connector {
    child: Child,
    input: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    asked: u64,
    _data: tempfile::TempDir,
}

impl Connector {
    async fn start(network: Network) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_edm-connector-torrent"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut connector = Self {
            input: child.stdin.take().unwrap(),
            lines: BufReader::new(child.stdout.take().unwrap()).lines(),
            child,
            asked: 0,
            _data: tempfile::tempdir().unwrap(),
        };
        let hello = Hello {
            protocol: PROTOCOL,
            edm: "0".into(),
            locale: "en".into(),
            data_dir: connector._data.path().display().to_string(),
            network,
        };
        let welcome = connector.told(Request::Hello(hello)).await;
        assert_eq!(
            welcome,
            Ok(json!({"protocol": PROTOCOL, "id": "edm.torrent"}))
        );
        connector
    }

    async fn say(&mut self, message: Message) {
        let line = rpc::write_line(&message).unwrap();
        self.input.write_all(line.as_bytes()).await.unwrap();
    }

    async fn ask(&mut self, request: Request) -> u64 {
        self.asked += 1;
        self.say(Message::Ask(self.asked, Box::new(request))).await;
        self.asked
    }

    async fn next(&mut self) -> Message {
        let line = tokio::time::timeout(Duration::from_secs(60), self.lines.next_line());
        let line = line
            .await
            .expect("it is silent")
            .unwrap()
            .expect("it ended");
        rpc::read_line(line.as_bytes(), &|_| true).unwrap()
    }

    async fn answer(&mut self, number: u64) -> Result<Value, Fault> {
        loop {
            match self.next().await {
                Message::Answer(n, answer) if n == number => return answer,
                Message::Notice(_) => {}
                other => panic!("not the answer to {number}: {other:?}"),
            }
        }
    }

    async fn told(&mut self, request: Request) -> Result<Value, Fault> {
        let number = self.ask(request).await;
        self.answer(number).await
    }

    async fn begin(&mut self, start: Start) -> Started {
        let started = self.told(Request::Start(start)).await.unwrap();
        serde_json::from_value(started).unwrap()
    }

    /// The first status of `row` that is as `wanted` says.
    async fn until(&mut self, row: u64, wanted: impl Fn(&Status) -> bool) -> Status {
        let look = async {
            loop {
                match self.next().await {
                    Message::Notice(Notice::Status(s)) if s.row == row && wanted(&s) => return s,
                    _ => {}
                }
            }
        };
        let status = tokio::time::timeout(Duration::from_secs(60), look);
        status.await.expect("the row never came to it")
    }
}

/// Two files, the torrent that names them and its tracker.
struct Files {
    dir: tempfile::TempDir,
    torrent: PathBuf,
    magnet: String,
    announced: Announced,
}

/// What the file `name` holds.
fn bytes(name: &str) -> Vec<u8> {
    let of = name.bytes().next().unwrap();
    (0..300_000_u32).map(|i| (i % 251) as u8 ^ of).collect()
}

/// `file` in `dir` is whole. The engine lists a folder's files in the order the disk gives them.
fn whole(dir: &Path, file: &rpc::File) -> bool {
    file.len == 300_000 && std::fs::read(dir.join(&file.path)).unwrap() == bytes(&file.path)
}

async fn files() -> Files {
    let (tracker, announced) = tracker().await;
    let dir = tempfile::tempdir().unwrap();
    let album = dir.path().join("Album");
    std::fs::create_dir(&album).unwrap();
    for name in ["a.bin", "b.bin"] {
        std::fs::write(album.join(name), bytes(name)).unwrap();
    }
    let options = librqbit::CreateTorrentOptions {
        name: Some("Album"),
        trackers: vec![tracker.clone()],
        piece_length: Some(32 * 1024),
    };
    let one = librqbit::spawn_utils::BlockingSpawner::new(1);
    let made = librqbit::create_torrent(&album, options, &one)
        .await
        .unwrap();
    let torrent = dir.path().join("album.torrent");
    std::fs::write(&torrent, made.as_bytes().unwrap()).unwrap();
    let magnet = format!(
        "magnet:?xt=urn:btih:{}&tr={tracker}",
        made.info_hash().as_string()
    );
    Files {
        dir,
        torrent,
        magnet,
        announced,
    }
}

impl Files {
    fn file(&self) -> Source {
        Source::File(self.torrent.display().to_string())
    }

    /// A program that shares them.
    async fn shared(&self) -> Connector {
        let mut connector = Connector::start(Network::default()).await;
        connector
            .begin(start(1, self.file(), &self.dir.path().join("Album")))
            .await;
        let whole = connector.until(1, |s| s.state == State::Live).await;
        assert!(whole.finished, "{whole:?}");
        while self.announced.lock().unwrap().is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        connector
    }
}

fn start(row: u64, source: Source, dir: &Path) -> Start {
    Start {
        row,
        source,
        dir: dir.display().to_string(),
        only: None,
        trackers: Vec::new(),
        limits: Limits::default(),
        setup: Setup {
            private: true,
            listen: true,
            ..Setup::default()
        },
    }
}

#[tokio::test]
async fn two_programs_fetch_from_one_another() {
    let files = files().await;
    let mut sharing = files.shared().await;
    let mut fetching = Connector::start(Network::default()).await;
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());

    // Two rows in one program: a file, of which one part is wanted, and a link.
    let mut one = start(1, files.file(), first.path());
    one.only = Some(vec![1]);
    let one = fetching.begin(one).await;
    let two = start(2, Source::Url(files.magnet.clone()), second.path());
    let two = fetching.begin(two).await;
    assert_eq!(
        (one.name.as_deref(), &one.files),
        (Some("Album"), &two.files)
    );
    assert_eq!(two.magnet, files.magnet);
    assert!(one.magnet.contains(&one.info_hash) && one.info_hash == two.info_hash);

    fetching.until(2, |s| s.finished).await;
    assert!(two.files.iter().all(|f| whole(second.path(), f)));
    let part = fetching.until(1, |s| s.finished).await;
    // Whole pieces are counted, and one holds the end of a file and the start of the other.
    assert!(
        part.total_bytes < 400_000,
        "the file left out was asked for"
    );
    let every = Request::SelectFiles { row: 1, only: None };
    assert_eq!(fetching.told(every).await, Ok(json!({})));
    let all = fetching
        .until(1, |s| s.finished && s.total_bytes == 600_000)
        .await;
    assert_eq!(all.progress_bytes, 600_000);
    assert!(one.files.iter().all(|f| whole(first.path(), f)));
    sharing.until(1, |s| s.uploaded_bytes > 0).await;

    // Paused, it is paused once; taken away with its files, it is no row and they are gone.
    let done = |done| Ok(serde_json::to_value(Done { done }).unwrap());
    assert_eq!(fetching.told(Request::Pause { row: 2 }).await, done(true));
    assert_eq!(fetching.told(Request::Pause { row: 2 }).await, done(false));
    let gone = Request::Remove {
        row: 2,
        delete_files: true,
    };
    assert_eq!(fetching.told(gone).await, Ok(json!({})));
    assert!(!second.path().join(&two.files[0].path).exists());
    let why = fetching.told(Request::Resume { row: 2 }).await.unwrap_err();
    assert_eq!((why.code, why.message.as_str()), (FAILED, "no such row"));

    // Its input ended, it ends, sharing or not.
    drop(sharing.input);
    let ended = tokio::time::timeout(Duration::from_secs(10), sharing.child.wait());
    assert!(ended.await.expect("it stayed").unwrap().success());
}

#[tokio::test]
async fn through_a_proxy_it_does_not_listen() {
    let files = files().await;
    let _sharing = files.shared().await;
    let (proxy, went) = relay().await;
    let mut fetching = Connector::start(Network {
        proxy: Some(Hidden(proxy)),
        ..Network::default()
    })
    .await;
    let to = tempfile::tempdir().unwrap();
    fetching.begin(start(1, files.file(), to.path())).await;
    fetching.until(1, |s| s.finished).await;

    let shares = files.announced.lock().unwrap()[0].0;
    let announced = files.announced.lock().unwrap().clone();
    let (went, mut seen) = (went.lock().unwrap().clone(), 0);
    for (port, from) in announced.into_iter().filter(|(p, _)| *p != shares) {
        assert_eq!(port, NOT_LISTENING, "it takes peers");
        assert!(went.contains(&from), "it asked the tracker past the proxy");
        seen += 1;
    }
    assert!(
        seen > 0 && went.len() > seen,
        "its peers were not reached through the proxy"
    );
}

#[tokio::test]
async fn what_cannot_be_held_to_the_network_is_refused() {
    let files = files().await;
    let to = tempfile::tempdir().unwrap();
    let web = Some(Hidden("http://127.0.0.1:9".to_owned()));
    let away = Some("edm-none0".to_owned());
    for (proxy, only_through, says) in [(web, None, "SOCKS5"), (None, away, "edm-none0")] {
        let network = Network {
            proxy,
            only_through,
            ..Network::default()
        };
        let mut connector = Connector::start(network).await;
        let begun = Request::Start(start(1, files.file(), to.path()));
        let why = connector.told(begun).await.unwrap_err().message;
        assert!(why.contains(says), "{why}");
    }
    // Nor is a list, or a torrent, fetched by the engine itself.
    let mut connector = Connector::start(Network::default()).await;
    let mut listed = start(1, files.file(), to.path());
    listed.setup.blocklist_url = Some("http://127.0.0.1:9/list".into());
    let web = start(
        2,
        Source::Url("http://127.0.0.1:9/a.torrent".into()),
        to.path(),
    );
    for begun in [listed, web] {
        assert!(connector.told(Request::Start(begun)).await.is_err());
    }
    assert!(
        files.announced.lock().unwrap().is_empty(),
        "one was asked for"
    );
}

#[tokio::test]
async fn a_link_nobody_answers_is_let_go_when_cancelled() {
    let files = files().await;
    let to = tempfile::tempdir().unwrap();
    let mut connector = Connector::start(Network::default()).await;
    let link = start(1, Source::Url(files.magnet.clone()), to.path());
    let number = connector.ask(Request::Start(link)).await;
    while files.announced.lock().unwrap().is_empty() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    connector.say(Message::Cancel(number)).await;
    assert_eq!(
        connector.answer(number).await.unwrap_err().message,
        "cancelled"
    );
    let why = connector.told(Request::Pause { row: 1 }).await.unwrap_err();
    assert_eq!(why.message, "no such row");
}

#[test]
fn its_manifest_is_one_edm_takes() {
    let text = include_str!("../../edm-connector/shipped/edm.torrent.json");
    let manifest = edm_connector::manifest::validate_manifest(text, "edm.torrent").unwrap();
    assert!(manifest.stays);
    assert_eq!(manifest.matchers.schemes, ["magnet"]);
    assert_eq!(manifest.matchers.extensions, ["torrent"]);
}
