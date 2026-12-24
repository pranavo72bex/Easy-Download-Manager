// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector `edm.video` as EDM talks to it: a message a line on standard input, an answer a
//! line on standard output (`edm_connector::rpc`), until its input ends; or, where no other process
//! is started, as a function ([`linked`]).

use crate::pagemedia;
use crate::youtube::{self, read_asked, Ask};
use crate::Error;
use edm_connector::rpc::{
    self, Bad, Fault, Hello, Message, Notice, Request, Resolve, Resolved, Welcome, FAILED,
    NOT_MINE, PROTOCOL, TRY_LATER,
};
use edm_media::asked::Quality;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::future::Future;
use std::io::{BufRead as _, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinSet};

type Answer = Result<Value, Fault>;

/// Answers EDM until its input ends, which is how it is asked to stop.
pub fn run() -> std::io::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    edm_net::share_one_client();
    let ended = runtime.block_on(answer_all(read_lines()));
    // A player's script still running is not waited for.
    runtime.shutdown_background();
    ended
}

/// The lines of standard input, read by a thread of their own: a line half read would be lost
/// where [`answer_all`] turns to an answer.
fn read_lines() -> mpsc::UnboundedReceiver<Vec<u8>> {
    let (send, lines) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        loop {
            let mut line = Vec::new();
            let most = rpc::LONGEST as u64 + 1;
            match (&mut input).take(most).read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            if send.send(line).is_err() {
                break;
            }
        }
    });
    lines
}

/// Answers `request` in the process that asks, where it starts none for it (Android, the browser's
/// host): what came up on the way, and the answer.
pub fn linked(request: Request) -> Pin<Box<dyn Future<Output = (Vec<Notice>, Answer)> + Send>> {
    static TOLD: Mutex<Option<Arc<Told>>> = Mutex::new(None);
    Box::pin(async move {
        let answer = match request {
            Request::Hello(hello) => {
                *crate::lock(&TOLD) = Some(Arc::new(Told::new(hello)));
                welcome()
            }
            Request::VideoClients { clients } => take_clients(clients),
            // Its settings say the proxy and the folder, so it needs no greeting first.
            Request::Resolve(ask) => {
                let told = crate::lock(&TOLD).clone().unwrap_or_default();
                resolve(&told, &ask).await
            }
            _ => Err(failed(NOT_THIS)),
        };
        (unsolved().collect(), answer)
    })
}

const NOT_THIS: &str = "not something this connector does";

fn welcome() -> Answer {
    as_json(serde_json::to_value(Welcome {
        protocol: PROTOCOL,
        id: "edm.video".into(),
    }))
}

fn take_clients(clients: Vec<youtube::PlayerClient>) -> Answer {
    youtube::set_player_clients(clients);
    Ok(json!({}))
}

fn unsolved() -> impl Iterator<Item = Notice> {
    let players = youtube::take_unsolved_players().into_iter();
    players.map(|player| Notice::Unsolved { player })
}

async fn answer_all(mut lines: mpsc::UnboundedReceiver<Vec<u8>>) -> std::io::Result<()> {
    let mut told: Option<Arc<Told>> = None;
    let mut reads: JoinSet<Answer> = JoinSet::new();
    // Each request is answered once, by whoever takes it out of here: EDM ends a connector that
    // answers twice, and one that does not answer what was cancelled.
    let mut running: HashMap<u64, AbortHandle> = HashMap::new();
    loop {
        tokio::select! {
            line = lines.recv() => {
                let Some(line) = line else { return Ok(()) };
                match rpc::read_line(&line, &|_| false) {
                    Ok(Message::Ask(number, request)) => match (*request, &told) {
                        (Request::Hello(hello), _) => {
                            told = Some(Arc::new(Told::new(hello)));
                            say(number, welcome())?;
                        }
                        (Request::VideoClients { clients }, _) => say(number, take_clients(clients))?,
                        (Request::Resolve(ask), Some(told)) => {
                            let told = told.clone();
                            running.insert(number, reads.spawn(async move { resolve(&told, &ask).await }));
                        }
                        // Read before it knows the proxy, a page would go out past it.
                        (Request::Resolve(_), None) => {
                            say(number, Err(failed("asked before connector.hello")))?;
                        }
                        _ => say(number, Err(failed(NOT_THIS)))?,
                    },
                    Ok(Message::Cancel(number)) => {
                        if let Some(read) = running.remove(&number) {
                            read.abort();
                            say(number, Err(failed("cancelled")))?;
                        }
                    }
                    Ok(Message::Answer(..) | Message::Notice(_)) => {}
                    Err(Bad::TooLong) => {
                        return Err(std::io::Error::other("a line longer than a message may be"));
                    }
                    Err(bad) => eprintln!("a line that is no message: {bad:?}"),
                }
            }
            Some(read) = reads.join_next_with_id() => {
                let (task, answer) = read.unwrap_or_else(|why| {
                    (why.id(), Err(failed("the page's reader stopped")))
                });
                let number = running.iter().find(|(_, r)| r.id() == task).map(|(n, _)| *n);
                if let Some(number) = number {
                    running.remove(&number);
                    for player in unsolved() {
                        write(&rpc::write_line(&Message::Notice(player)))?;
                    }
                    say(number, answer)?;
                }
            }
        }
    }
}

fn say(number: u64, answer: Answer) -> std::io::Result<()> {
    write(
        &rpc::write_line(&Message::Answer(number, answer)).or_else(|_| {
            let why = failed("the page says more than one answer can carry");
            rpc::write_line(&Message::Answer(number, Err(why)))
        }),
    )
}

fn write(line: &Result<String, Bad>) -> std::io::Result<()> {
    let line = line
        .as_ref()
        .map_err(|bad| std::io::Error::other(format!("{bad:?}")))?;
    let mut out = std::io::stdout().lock();
    out.write_all(line.as_bytes())?;
    out.flush()
}

/// What `connector.hello` said that a reading needs.
#[derive(Default)]
struct Told {
    proxy: Option<String>,
    data: PathBuf,
}

impl Told {
    fn new(hello: Hello) -> Self {
        let network = hello.network;
        edm_net::only_through::set_only_through(network.only_through.as_deref());
        edm_net::agents::set_identify_as_dm(network.identify_as_dm);
        let data = PathBuf::from(hello.data_dir);
        youtube::set_kept_players(Some(data.join("players")));
        Self {
            proxy: network.proxy.map(|p| p.0),
            data,
        }
    }

    /// The client for `ask`: through the proxy it names, which may be none, or the greeting's.
    fn client(&self, ask: &Resolve) -> Result<reqwest::Client, Error> {
        let proxy = match ask.settings.0.get("proxy") {
            Some(own) => own.as_str().map(str::to_owned),
            None => edm_net::proxy::route_for(self.proxy.as_deref(), &ask.url),
        };
        Ok(match proxy {
            Some(proxy) => edm_net::builder()
                .proxy(reqwest::Proxy::all(proxy)?)
                .build()?,
            None => edm_net::client(),
        })
    }
}

/// A video's reading, or the videos of a list as `edm_connector::reading::Playlist`: the address
/// says which, to EDM as well.
async fn resolve(told: &Told, ask: &Resolve) -> Answer {
    let url = ask.url.as_str();
    let list = youtube::is_list(url);
    if !ask.page && !list && youtube::video_id(url).is_none() {
        return Err(Fault {
            code: NOT_MINE,
            message: "not a video page or a playlist".into(),
        });
    }
    if let Some(why) = edm_net::only_through::look() {
        return Err(Fault {
            code: TRY_LATER,
            message: why,
        });
    }
    if ask.page {
        return other_page(told, ask).await;
    }
    let cookies = ask.cookies.as_ref();
    // EDM sends those of YouTube's own host, whatever short link `url` is.
    let sign_in =
        cookies.and_then(|c| crate::cookies::SignIn::new(&edm_net::youtube::origin(), &c.0));
    let read = async {
        let client = told.client(ask)?;
        if list {
            let list = youtube::read_playlist(&client, url, sign_in.as_ref()).await?;
            return Ok(json!(list).to_string());
        }
        // How the core asks for what `quality` has no word for.
        let set = |key: &str| ask.settings.0.get(key);
        let on = |key: &str| set(key).and_then(Value::as_bool);
        let text = |key: &str| set(key).and_then(Value::as_str);
        if on("player_only").unwrap_or(false) {
            let page = youtube::watch_page_of(&client, url, sign_in.as_ref()).await?;
            return Ok(youtube::player_in(&page).unwrap_or_default().to_owned());
        }
        let quality = ask.quality.as_deref().unwrap_or_default();
        let container = Quality::container_of(quality);
        let caption = Quality::caption_of(quality);
        let wanted = Ask {
            url,
            quality: Quality::named(quality),
            container: container.as_deref().filter(|_| caption.is_none()),
            frame_rate: Quality::frame_rate_of(quality),
            format: Quality::format_of(quality),
            caption: caption.as_ref().map(|(language, asr)| (&**language, *asr)),
            without_numbered: on("without_numbered").unwrap_or(false),
            mp4_only: on("mp4_only").unwrap_or(false),
            codec: text("codec"),
            language: text("language"),
            prefer_h264: on("prefer_h264").unwrap_or(false),
            sign_in: sign_in.as_ref(),
            staging: text("staging").map_or(told.data.as_path(), Path::new),
        };
        read_asked(&client, &wanted).await
    };
    match read.await {
        Ok(reading) => as_json(serde_json::to_value(Resolved::Reading(reading))),
        Err(why) => Err(not_read(&why)),
    }
}

/// What a page of any other site carries, or with the setting `card` what to show of it.
async fn other_page(told: &Told, ask: &Resolve) -> Answer {
    let card = ask.settings.0.get("card").and_then(Value::as_bool);
    let read = async {
        let client = told.client(ask)?;
        if card == Some(true) {
            let card = pagemedia::card_at(&client, &ask.url).await;
            return Ok(card.map(Resolved::Card));
        }
        let media = pagemedia::media_at(&client, &ask.url).await?;
        Ok(media.map(|media| Resolved::Targets(vec![media])))
    };
    match read.await {
        Ok(Some(found)) => as_json(serde_json::to_value(found)),
        Ok(None) => Err(Fault {
            code: NOT_MINE,
            message: "the page carries no video or sound".into(),
        }),
        Err(why) => Err(not_read(&why)),
    }
}

fn not_read(why: &Error) -> Fault {
    if edm_net::transient(why) {
        return Fault {
            code: TRY_LATER,
            message: why.to_string(),
        };
    }
    failed(why)
}

fn as_json(result: serde_json::Result<Value>) -> Answer {
    result.map_err(failed)
}

fn failed(why: impl ToString) -> Fault {
    Fault {
        code: FAILED,
        message: why.to_string(),
    }
}
