// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector `edm.torrent` as EDM talks to it: a message a line on standard input, an answer a
//! line on standard output (`edm_connector::rpc`), until its input ends. Its rows run beside one
//! another, each in a session of its own.

use edm_connector::rpc::{
    self, Bad, Done, Fault, File, Message, Network, Notice, Request, Source, Start, Started, State,
    Status, Welcome, FAILED, PROTOCOL,
};
use edm_net::{only_through, proxy};
use edm_torrent::{swarm_proxy, Session, Setup, Torrent};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::io::{BufRead as _, Read as _, Write as _};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinSet};
use tokio_util::sync::{CancellationToken, DropGuard};

type Answer = Result<Value, Fault>;

const NOT_THIS: &str = "not something this connector does";

/// How often each row says how it stands.
const TICK: Duration = Duration::from_millis(500);

/// How many of those pass before a row still starting says so: a magnet may look for its files
/// for minutes, and EDM ends a connector that is silent for two.
const STARTING_TICKS: u32 = 20;

/// A row whose torrent is added. Letting it go shuts its session down.
struct Row {
    session: Session,
    torrent: Torrent,
    _ends: DropGuard,
}

/// What a request came to.
enum Did {
    Answered(Answer),
    Began(u64, Box<Row>, Started),
}

/// A request still running.
struct Asked {
    task: AbortHandle,
    starts: bool,
}

/// Answers EDM until its input ends, which is how it is asked to stop.
pub fn run() -> std::io::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        // One for each core gained nothing at 450 MB/s (docs/current.md, 2026-12-27).
        .worker_threads(2)
        .enable_all()
        .build()?;
    let ended = runtime.block_on(answer_all(read_lines(), |line: &str| {
        let mut out = std::io::stdout().lock();
        out.write_all(line.as_bytes())?;
        out.flush()
    }));
    runtime.shutdown_background();
    ended
}

/// The same inside EDM's own process, where none may be started (Android): EDM's messages come in
/// `lines`, and the answers go to `said`.
pub fn linked(
    lines: mpsc::UnboundedReceiver<String>,
    said: mpsc::UnboundedSender<String>,
) -> Pin<Box<dyn Future<Output = ()> + Send>> {
    let write = move |line: &str| {
        said.send(line.to_owned())
            .map_err(|_| std::io::Error::other("EDM no longer listens"))
    };
    Box::pin(async move { drop(answer_all(lines, write).await) })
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

async fn answer_all(
    mut lines: mpsc::UnboundedReceiver<impl AsRef<[u8]> + Send>,
    mut write: impl FnMut(&str) -> std::io::Result<()> + Send,
) -> std::io::Result<()> {
    let mut network: Option<Arc<Network>> = None;
    let mut rows: HashMap<u64, Arc<Row>> = HashMap::new();
    let mut asks: JoinSet<Did> = JoinSet::new();
    // Each request is answered once, by whoever takes it out of here.
    let mut running: HashMap<u64, Asked> = HashMap::new();
    let mut tick = tokio::time::interval(TICK);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut ticks = 0_u32;
    loop {
        tokio::select! {
            line = lines.recv() => {
                let Some(line) = line else { return Ok(()) };
                let (number, request) = match rpc::read_line(line.as_ref(), &|_| false) {
                    Ok(Message::Ask(number, request)) => (number, *request),
                    Ok(Message::Cancel(number)) => {
                        if let Some(asked) = running.remove(&number) {
                            asked.task.abort();
                            say(&mut write, number, Err(failed("cancelled")))?;
                        }
                        continue;
                    }
                    Ok(Message::Answer(..) | Message::Notice(_)) => continue,
                    Err(Bad::TooLong) => {
                        return Err(std::io::Error::other("a line longer than a message may be"));
                    }
                    Err(bad) => {
                        eprintln!("a line that is no message: {bad:?}");
                        continue;
                    }
                };
                let starts = matches!(request, Request::Start(_));
                let task = match request {
                    Request::Hello(hello) => {
                        only_through::set_only_through(hello.network.only_through.as_deref());
                        network = Some(Arc::new(hello.network));
                        say(&mut write, number, welcome())?;
                        continue;
                    }
                    Request::Start(start) => {
                        // Started before it knows the proxy, a row would go out past it.
                        let Some(network) = network.clone() else {
                            say(&mut write, number, Err(failed("asked before connector.hello")))?;
                            continue;
                        };
                        asks.spawn(async move {
                            match begin(&network, &start).await {
                                Ok((row, started)) => Did::Began(start.row, Box::new(row), started),
                                Err(why) => Did::Answered(Err(failed(why))),
                            }
                        })
                    }
                    Request::Remove { row, delete_files } => {
                        let row = rows.remove(&row);
                        asks.spawn(async move {
                            Did::Answered(match row {
                                Some(row) => remove(&row, delete_files).await,
                                None => Ok(json!({})),
                            })
                        })
                    }
                    request => {
                        let row = match row_of(&request) {
                            Some(row) => rows.get(&row).cloned().ok_or("no such row"),
                            None => Err(NOT_THIS),
                        };
                        let row = match row {
                            Ok(row) => row,
                            Err(why) => {
                                say(&mut write, number, Err(failed(why)))?;
                                continue;
                            }
                        };
                        // Taken here, so that the last limits said are those that stand.
                        if let Request::SetLimits { limits, .. } = request {
                            row.session.set_download_bps(some(limits.download_bps));
                            row.session.set_upload_bps(some(limits.upload_bps));
                            say(&mut write, number, Ok(json!({})))?;
                            continue;
                        }
                        asks.spawn(async move { Did::Answered(ask(&row, request).await) })
                    }
                };
                running.insert(number, Asked { task, starts });
            }
            Some(did) = asks.join_next_with_id() => {
                let (task, did) = did.unwrap_or_else(|why| {
                    (why.id(), Did::Answered(Err(failed("the torrent engine stopped"))))
                });
                let number = running.iter().find(|(_, a)| a.task.id() == task).map(|(n, _)| *n);
                // A row begun as its start was cancelled is let go here.
                let Some(number) = number else { continue };
                running.remove(&number);
                say(&mut write, number, match did {
                    Did::Answered(answer) => answer,
                    Did::Began(place, row, started) => {
                        rows.insert(place, Arc::from(row));
                        as_json(serde_json::to_value(started))
                    }
                })?;
            }
            _ = tick.tick() => {
                ticks = ticks.wrapping_add(1);
                for (place, row) in &rows {
                    write(&notice(Notice::Status(status(*place, row)))?)?;
                }
                if ticks.is_multiple_of(STARTING_TICKS) {
                    for (number, _) in running.iter().filter(|(_, a)| a.starts) {
                        let said = "Looking for the torrent's files".to_owned();
                        write(&notice(Notice::Progress { id: Some(*number), said })?)?;
                    }
                }
            }
        }
    }
}

/// The row `request` is about, where it is about one.
fn row_of(request: &Request) -> Option<u64> {
    match request {
        Request::SelectFiles { row, .. }
        | Request::SetLimits { row, .. }
        | Request::Pause { row }
        | Request::Resume { row }
        | Request::Reannounce { row } => Some(*row),
        _ => None,
    }
}

/// A speed limit; zero is none.
fn some(bps: Option<u32>) -> Option<NonZeroU32> {
    bps.and_then(NonZeroU32::new)
}

/// Adds the torrent `start` names, over the files already in its folder.
async fn begin(network: &Network, start: &Start) -> Result<(Row, Started), String> {
    if let Some(name) = network.only_through.as_ref().filter(|_| cfg!(windows)) {
        return Err(only_through::refused_words("a torrent", name));
    }
    let setup = &start.setup;
    // The engine would fetch any other itself, past the proxy.
    if setup
        .blocklist_url
        .as_ref()
        .is_some_and(|b| !b.starts_with("file:"))
    {
        return Err("a torrent's blocklist must be a file on this computer".into());
    }
    let proxy = match &setup.proxy {
        Some(own) => Some(own.0.clone()).filter(|p| !p.is_empty()),
        // A swarm has no address of its own for the proxy's script to judge.
        None => proxy::route_for(network.proxy.as_ref().map(|p| p.0.as_str()), "magnet:"),
    };
    let proxy = swarm_proxy(proxy.as_deref())?;
    let proxied = proxy.is_some();
    let source = match &start.source {
        Source::Url(link) => edm_torrent::Source::magnet(link, &start.trackers, proxied),
        Source::File(path) => {
            let bytes = tokio::fs::read(path)
                .await
                .map_err(|e| format!("could not read the torrent file {path}: {e}"))?;
            edm_torrent::Source::file(&bytes, &start.trackers, proxied)
        }
    }?;
    let magnet = source.link()?;

    let private = proxied || setup.private;
    let cancel = CancellationToken::new();
    let ends = cancel.clone().drop_guard();
    let session = Session::start(Setup {
        output: PathBuf::from(&start.dir),
        // Neither the DHT nor local discovery can go through a proxy.
        private,
        // A port open behind a proxy shows the real address.
        listen: setup.listen && !proxied,
        upnp: setup.upnp && !private,
        dht_nodes: setup
            .dht_nodes
            .as_ref()
            .filter(|_| !private)
            .map(PathBuf::from),
        blocklist_url: setup.blocklist_url.clone(),
        cancel,
        download_bps: some(start.limits.download_bps),
        upload_bps: some(start.limits.upload_bps),
        socks5: proxy,
        bind_device: network.only_through.clone(),
        hide_identity: setup.hide_identity,
    })
    .await
    .map_err(|e| format!("the torrent engine would not start: {e}"))?;
    let folder = Some(Path::new(&start.dir));
    let torrent = session
        .add_following(source, start.only.clone(), folder, only_through::moves)
        .await
        .map_err(|e| format!("the torrent could not be added: {e}"))?
        .ok_or("the torrent produced no handle")?;
    let files = torrent.files()?.into_iter().map(|file| File {
        path: file.relative.to_string_lossy().into_owned(),
        len: file.len,
    });
    let started = Started {
        name: torrent.name(),
        info_hash: torrent.info_hash(),
        magnet,
        files: files.collect(),
        listens: session.listen_addr(),
    };
    let row = Row {
        session,
        torrent,
        _ends: ends,
    };
    Ok((row, started))
}

async fn remove(row: &Row, delete_files: bool) -> Answer {
    let gone = row.session.forget(row.torrent.id(), delete_files).await;
    gone.map(|()| json!({})).map_err(failed)
}

async fn ask(row: &Row, request: Request) -> Answer {
    let (session, torrent) = (&row.session, &row.torrent);
    let done = match request {
        Request::SelectFiles { only, .. } => {
            let count = torrent.files().map_err(failed)?.len();
            let only: HashSet<usize> = match only {
                Some(only) => only.into_iter().collect(),
                None => (0..count).collect(),
            };
            let asked = session.ask_for(torrent, &only).await;
            return asked.map(|()| json!({})).map_err(failed);
        }
        Request::Pause { .. } => session.pause(torrent).await,
        Request::Resume { .. } => session.resume(torrent).await,
        Request::Reannounce { .. } => session.reannounce(torrent).await,
        _ => return Err(failed(NOT_THIS)),
    };
    as_json(serde_json::to_value(Done {
        done: done.map_err(failed)?,
    }))
}

fn status(place: u64, row: &Row) -> Status {
    let stats = row.torrent.stats();
    Status {
        row: place,
        state: match stats.state {
            edm_torrent::State::Initializing => State::Initializing,
            edm_torrent::State::Live => State::Live,
            edm_torrent::State::Paused => State::Paused,
            edm_torrent::State::Error => State::Error,
        },
        error: stats.error,
        progress_bytes: stats.progress_bytes,
        uploaded_bytes: stats.uploaded_bytes,
        total_bytes: stats.total_bytes,
        finished: stats.finished,
        peers_connected: stats.peers_connected,
        peers_seen: stats.peers_seen,
        seeders_connected: stats.seeders_connected,
    }
}

fn welcome() -> Answer {
    as_json(serde_json::to_value(Welcome {
        protocol: PROTOCOL,
        id: "edm.torrent".into(),
    }))
}

fn say(
    write: &mut impl FnMut(&str) -> std::io::Result<()>,
    number: u64,
    answer: Answer,
) -> std::io::Result<()> {
    let line = rpc::write_line(&Message::Answer(number, answer)).or_else(|_| {
        let why = failed("the torrent names more files than one answer can carry");
        rpc::write_line(&Message::Answer(number, Err(why)))
    });
    write(&line.map_err(unwritten)?)
}

fn notice(notice: Notice) -> std::io::Result<String> {
    rpc::write_line(&Message::Notice(notice)).map_err(unwritten)
}

fn unwritten(bad: Bad) -> std::io::Error {
    std::io::Error::other(format!("{bad:?}"))
}

fn as_json(made: serde_json::Result<Value>) -> Answer {
    made.map_err(|e| failed(e.to_string()))
}

fn failed(why: impl Into<String>) -> Fault {
    Fault {
        code: FAILED,
        message: why.into(),
    }
}
