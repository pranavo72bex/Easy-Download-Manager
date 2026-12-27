// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use crate::reading::PlayerClient;
use serde::de::DeserializeOwned;

fn back(message: Message) -> String {
    let line = write_line(&message).unwrap();
    assert!(line.ends_with('\n') && line.matches('\n').count() == 1);
    assert_eq!(read_line(line.as_bytes(), &|id| id == 7), Ok(message));
    line
}

fn result_back<T: Serialize + DeserializeOwned + PartialEq + fmt::Debug>(result: T) -> String {
    let json = serde_json::to_value(&result).unwrap();
    assert_eq!(serde_json::from_value::<T>(json.clone()).unwrap(), result);
    back(Message::Answer(7, Ok(json)))
}

fn hello() -> Hello {
    Hello {
        protocol: PROTOCOL,
        edm: "0.10.7".into(),
        locale: "de".into(),
        data_dir: "/home/me/a b".into(),
        network: Network {
            only_through: Some("tun0".into()),
            proxy: Some(Hidden("socks5://me:pw@127.0.0.1:1080".into())),
            identify_as_dm: true,
        },
    }
}

fn resolve() -> Resolve {
    let settings = json!({"api_key": "k-123", "wait": true});
    Resolve {
        url: "magnet:?xt=urn:btih:00&dn=zwei\nZeilen".into(),
        settings: Hidden(settings.as_object().unwrap().clone()),
        quality: Some("1080".into()),
        cookies: Some(Hidden("sid=c-456".into())),
        page: false,
    }
}

fn crawl_ask() -> CrawlAsk {
    let settings = json!({"proxy": "socks5://127.0.0.1:1080"});
    CrawlAsk {
        page: "https://example.com/".into(),
        types: vec!["zip".into(), "pdf".into()],
        depth: 2,
        other_sites: true,
        include: vec!["2026".into()],
        exclude: vec!["skip".into()],
        minutes: 5,
        min_kb: 10,
        max_kb: 500,
        settings: Hidden(settings.as_object().unwrap().clone()),
    }
}

fn copy_ask() -> CopyAsk {
    CopyAsk {
        scope: crawl_ask(),
        folder: "/tmp/site".into(),
    }
}

fn start() -> Start {
    Start {
        row: 3,
        source: Source::File("/tmp/sintel.torrent".into()),
        dir: "/tmp".into(),
        only: Some(vec![0, 2]),
        trackers: vec!["udp://tracker.example:80".into()],
        limits: Limits {
            download_bps: Some(1000),
            upload_bps: None,
        },
        setup: Setup {
            listen: true,
            ..Setup::default()
        },
    }
}

#[test]
fn each_message_reads_back() {
    let row = 3;
    let requests = [
        Request::Hello(hello()),
        Request::Resolve(resolve()),
        Request::Crawl(crawl_ask()),
        Request::Copy(copy_ask()),
        Request::Finished(Finished {
            finished: FinishedFile {
                name: "a.zip".into(),
                path: "/home/me/a.zip".into(),
                size: Some(7),
                url: "https://a.example/a.zip".into(),
            },
            settings: resolve().settings,
        }),
        Request::Start(start()),
        Request::SelectFiles {
            row,
            only: Some(vec![1]),
        },
        Request::SetLimits {
            row,
            limits: Limits {
                download_bps: None,
                upload_bps: Some(5),
            },
        },
        Request::Pause { row },
        Request::Resume { row },
        Request::Reannounce { row },
        Request::Remove {
            row,
            delete_files: true,
        },
        Request::VideoClients(Served {
            page_agent: "Browser/1".into(),
            web_version: "2.1".into(),
            clients: vec![PlayerClient {
                name: "TVHTML5".into(),
                context: vec![("osName".into(), "Tizen".into())],
                ..PlayerClient::default()
            }],
        }),
    ];
    for request in requests {
        back(Message::Ask(1, Box::new(request)));
    }
    back(Message::Cancel(1));
    for id in [None, Some(1)] {
        let said = "TorBox lädt es".into();
        back(Message::Notice(Notice::Progress { id, said }));
    }
    for id in [None, Some(1)] {
        back(Message::Notice(Notice::Pages {
            id,
            pages: 3,
            files: 12,
        }));
    }
    back(Message::Notice(Notice::Unsolved {
        player: "0a1b2c".into(),
    }));
    back(Message::Notice(Notice::Status(Status {
        row,
        state: State::Live,
        error: None,
        progress_bytes: 1,
        uploaded_bytes: 2,
        total_bytes: u64::MAX,
        finished: false,
        peers_connected: Some(4),
        peers_seen: None,
        seeders_connected: Some(0),
    })));
    for code in [FAILED, NOT_MINE, TRY_LATER, NEEDS_SETTING_UP] {
        let message = "Sign in first".into();
        back(Message::Answer(7, Err(Fault { code, message })));
    }

    result_back(Welcome {
        protocol: PROTOCOL,
        id: "community.torbox".into(),
    });
    let targets = result_back(Resolved::Targets(vec![Target {
        url: "https://example.com/a.mkv".into(),
        filename: Some("a.mkv".into()),
        headers: Hidden([("Referer".to_string(), "https://example.com".to_string())].into()),
        audio_track_url: None,
        size: Some(9),
    }]));
    assert!(targets.contains(r#""result":{"targets":[{"#), "{targets}");
    result_back(Resolved::Choices(vec![Choice {
        id: "1080".into(),
        label: "1080p".into(),
    }]));
    result_back(Resolved::Reading("{}".into()));
    result_back(Resolved::Card(Card {
        title: "Sintel".into(),
        site: "example.com".into(),
        seconds: Some(888),
        thumbnail: None,
    }));
    result_back(Started {
        name: Some("Sintel".into()),
        info_hash: "00".into(),
        magnet: "magnet:?xt=urn:btih:00".into(),
        files: vec![File {
            path: "Sintel/a.mkv".into(),
            len: 9,
        }],
        listens: Some(([127, 0, 0, 1], 6881).into()),
    });
    result_back(Done { done: true });
    result_back(Crawled {
        files: vec![
            "https://example.com/a.zip".into(),
            "https://example.com/b.zip".into(),
        ],
        pages: 3,
        stopped: false,
    });
    result_back(Copied {
        pages: 2,
        resources: 9,
        index: "/tmp/site/index.html".into(),
        stopped: true,
    });
}

/// A crawl and a copy go by their method names, and a copy carries its folder beside the scope.
#[test]
fn a_crawl_and_a_copy_are_asked_by_name() {
    let line = write_line(&Message::Ask(1, Box::new(Request::Crawl(crawl_ask())))).unwrap();
    let json: Json = serde_json::from_str(&line).unwrap();
    assert_eq!(json["method"], "connector.crawl");
    assert_eq!(json["params"]["page"], "https://example.com/");
    assert_eq!(json["params"]["depth"], 2);
    assert_eq!(json["params"]["min_kb"], 10);
    let line = write_line(&Message::Ask(2, Box::new(Request::Copy(copy_ask())))).unwrap();
    let json: Json = serde_json::from_str(&line).unwrap();
    assert_eq!(json["method"], "connector.copy");
    assert_eq!(json["params"]["page"], "https://example.com/");
    assert_eq!(json["params"]["folder"], "/tmp/site");
    let notice = Message::Notice(Notice::Pages {
        id: None,
        pages: 1,
        files: 2,
    });
    let line = write_line(&notice).unwrap();
    let json: Json = serde_json::from_str(&line).unwrap();
    assert_eq!(json["method"], "connector.pages");
    assert_eq!(json["params"]["pages"], 1);
    assert_eq!(json["params"]["files"], 2);
    assert!(json["params"].get("id").is_none());
}

/// A connector written for the first version is taken for good; one for a version EDM does not
/// know yet is not.
#[test]
fn a_connector_of_an_older_version_is_taken() {
    assert!(TAKEN.contains(&1) && TAKEN.contains(&PROTOCOL));
    assert!(!TAKEN.contains(&0) && !TAKEN.contains(&(PROTOCOL + 1)));
}

#[test]
fn a_connector_may_leave_out_what_it_does_not_know() {
    let line =
        br#"{"jsonrpc":"2.0","id":7,"result":{"targets":[{"url":"https://example.com/a"}]}}"#;
    let Ok(Message::Answer(7, Ok(result))) = read_line(line, &|_| true) else {
        panic!("not read");
    };
    let Ok(Resolved::Targets(targets)) = serde_json::from_value(result) else {
        panic!("not targets");
    };
    assert_eq!(targets[0].url, "https://example.com/a");
    assert_eq!(targets[0].size, None);
}

#[test]
fn rubbish_is_an_error() {
    let read = |line: &str| read_line(line.as_bytes(), &|id| id == 7).unwrap_err();
    for line in ["", "\n", "hello", "{", r#"{"jsonrpc":"2.0""#] {
        assert_eq!(read(line), Bad::NotJson, "{line}");
    }
    assert_eq!(read_line(b"\"\xff\"", &|_| true), Err(Bad::NotJson));
    assert_eq!(read(&"[".repeat(100_000)), Bad::NotJson);

    for line in [
        r#"{"id":7,"result":{}}"#,
        r#"{"jsonrpc":"1.0","id":7,"result":{}}"#,
        r#"{"jsonrpc":2.0,"id":7,"result":{}}"#,
    ] {
        assert_eq!(read(line), Bad::Version, "{line}");
    }
    assert_eq!(
        read(r#"{"jsonrpc":"2.0","id":8,"result":{}}"#),
        Bad::UnknownId
    );
    for line in [
        "7",
        "[]",
        r#"{"jsonrpc":"2.0"}"#,
        r#"{"jsonrpc":"2.0","id":7}"#,
        r#"{"jsonrpc":"2.0","id":-7,"result":{}}"#,
        r#"{"jsonrpc":"2.0","id":7,"result":{},"error":{"code":1,"message":""}}"#,
        r#"{"jsonrpc":"2.0","id":7,"error":"no"}"#,
        r#"{"jsonrpc":"2.0","id":7,"method":"connector.dance","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":7,"method":"connector.resolve"}"#,
        r#"{"jsonrpc":"2.0","method":"connector.cancel","params":7}"#,
        r#"{"jsonrpc":"2.0","method":"engine.status","params":{"row":3}}"#,
    ] {
        assert!(matches!(read(line), Bad::Shape(_)), "{line}");
    }
}

#[test]
fn a_line_has_a_longest() {
    let said = |len| {
        let said = "a".repeat(len);
        Message::Notice(Notice::Progress { id: None, said })
    };
    let around = write_line(&said(0)).unwrap().len();
    let longest = write_line(&said(LONGEST - around)).unwrap();
    assert_eq!(longest.len(), LONGEST);
    assert!(read_line(longest.as_bytes(), &|_| true).is_ok());
    assert_eq!(write_line(&said(LONGEST - around + 1)), Err(Bad::TooLong));
    let longer = format!(" {longest}");
    assert_eq!(read_line(longer.as_bytes(), &|_| true), Err(Bad::TooLong));
}

#[test]
fn a_secret_is_sent_and_not_shown() {
    for (request, secret) in [
        (Request::Hello(hello()), "me:pw"),
        (Request::Resolve(resolve()), "k-123"),
        (Request::Resolve(resolve()), "c-456"),
    ] {
        let message = Message::Ask(1, Box::new(request));
        assert!(back(message.clone()).contains(secret));
        assert!(!format!("{message:?}").contains(secret));
    }
}
