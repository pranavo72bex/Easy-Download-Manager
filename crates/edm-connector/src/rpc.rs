// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use crate::reading::Served;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value as Json};
use std::collections::BTreeMap;
use std::fmt;

/// The version of these messages, as both sides say it in `connector.hello`.
pub const PROTOCOL: u32 = 1;

/// The versions EDM takes from a connector. The first stays 1: a person's own connector goes on
/// working when [`PROTOCOL`] is raised.
pub const TAKEN: std::ops::RangeInclusive<u32> = 1..=PROTOCOL;

/// The longest line either side takes, its end included.
pub const LONGEST: usize = 8 * 1024 * 1024;

/// It failed: the words are for the row.
pub const FAILED: i64 = -32000;
/// The link is not one of this connector's.
pub const NOT_MINE: i64 = -32001;
/// It may work later.
pub const TRY_LATER: i64 = -32002;
/// A person has to set the connector up first.
pub const NEEDS_SETTING_UP: i64 = -32003;

/// Something that may hold a secret: `Debug` does not write it, the message does.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Hidden<T>(pub T);

impl<T> fmt::Debug for Hidden<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(hidden)")
    }
}

/// One message, as one line carries it.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// EDM asks, and waits for the answer with this number.
    Ask(u64, Box<Request>),
    /// EDM no longer wants the answer with this number.
    Cancel(u64),
    /// The connector answers what was asked under this number. Read a result with
    /// `serde_json::from_value` as the type its [`Request`] names.
    Answer(u64, Result<Json, Fault>),
    /// The connector says something unasked.
    Notice(Notice),
}

/// What EDM asks. Written on its own it is `{method: params}`, and [`write_line`] puts the two under
/// their names: serde's own way to do that is 120 KB of the program.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Request {
    /// The first message. Answered with [`Welcome`].
    #[serde(rename = "connector.hello")]
    Hello(Hello),
    /// What is behind a link. Answered with [`Resolved`].
    #[serde(rename = "connector.resolve")]
    Resolve(Resolve),
    /// Read a site's pages for the files it links to. Answered with [`Crawled`]; a
    /// `connector.cancel` stops it and it still answers with what it found, `stopped` true.
    #[serde(rename = "connector.crawl")]
    Crawl(CrawlAsk),
    /// Save a site's pages and what they need for offline reading, under `folder`. Answered with
    /// [`Copied`]; a `connector.cancel` stops it and it still answers with what it saved.
    #[serde(rename = "connector.copy")]
    Copy(CopyAsk),
    /// A download is whole. Only for one that asks for it and may have it; any answer will do.
    #[serde(rename = "connector.finished")]
    Finished(Finished),
    /// Start a row. Answered with [`Started`].
    #[serde(rename = "engine.start")]
    Start(Start),
    /// Fetch only these files of a row. Answered with `{}`.
    #[serde(rename = "engine.select_files")]
    SelectFiles {
        /// The row.
        row: u64,
        /// The files' places in [`Started::files`]; `None` is all of them.
        only: Option<Vec<usize>>,
    },
    /// Change a row's speed limits. Answered with `{}`.
    #[serde(rename = "engine.set_limits")]
    SetLimits {
        /// The row.
        row: u64,
        /// Its limits from now on.
        #[serde(flatten)]
        limits: Limits,
    },
    /// Stop a row and keep what it has. Answered with [`Done`].
    #[serde(rename = "engine.pause")]
    Pause {
        /// The row.
        row: u64,
    },
    /// Go on with a paused row. Answered with [`Done`].
    #[serde(rename = "engine.resume")]
    Resume {
        /// The row.
        row: u64,
    },
    /// Ask a row's trackers again. Answered with [`Done`].
    #[serde(rename = "engine.reannounce")]
    Reannounce {
        /// The row.
        row: u64,
    },
    /// Forget a row. Answered with `{}`.
    #[serde(rename = "engine.remove")]
    Remove {
        /// The row.
        row: u64,
        /// Its files go too.
        delete_files: bool,
    },
    /// How YouTube is asked from now on, before the connector's own way. For `edm.video` alone.
    /// Answered with `{}`.
    #[serde(rename = "video.clients")]
    VideoClients(Served),
}

/// A download that is whole, for a connector told of each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finished {
    /// The download.
    pub finished: FinishedFile,
    /// The connector's settings, as in [`Resolve::settings`].
    pub settings: Hidden<Map<String, Json>>,
}

/// What a connector is told of a finished download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinishedFile {
    /// What it is called.
    pub name: String,
    /// Where it is, in full; a folder where the download is many files.
    pub path: String,
    /// In bytes, where it is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// The link it came from, with no sign-in in it.
    pub url: String,
}

/// What a connector says unasked, written on its own as a [`Request`] is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Notice {
    /// Words for the row while a request runs.
    #[serde(rename = "connector.progress")]
    Progress {
        /// The request they are about. It may be left out where only one runs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<u64>,
        /// The words.
        said: String,
    },
    /// How a row stands: at least once a second while it runs.
    #[serde(rename = "engine.status")]
    Status(Status),
    /// How far a site read has come: pages read and files found. At least once a second while it
    /// runs. From `edm.crawl` alone.
    #[serde(rename = "connector.pages")]
    Pages {
        /// The request it is about. It may be left out where only one runs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<u64>,
        /// Pages read so far.
        pages: usize,
        /// Files found so far.
        files: usize,
    },
    /// A video player whose checks could not be answered. From `edm.video` alone.
    #[serde(rename = "video.unsolved")]
    Unsolved {
        /// Its script's id.
        player: String,
    },
}

/// EDM says who it is and how the network may be used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    /// [`PROTOCOL`].
    pub protocol: u32,
    /// EDM's version.
    pub edm: String,
    /// The person's language, as `de` or `pt-BR`.
    pub locale: String,
    /// A folder the connector may keep things in.
    pub data_dir: String,
    /// How the network may be used.
    pub network: Network,
}

/// How the network may be used.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Network {
    /// The one network adapter to use, by its system name.
    #[serde(default)]
    pub only_through: Option<String>,
    /// The proxy's address, with its sign-in where it has one.
    #[serde(default)]
    pub proxy: Option<Hidden<String>>,
    /// Say to sites that it is a download manager.
    #[serde(default)]
    pub identify_as_dm: bool,
}

/// The connector says who it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Welcome {
    /// The version it was written for, one of [`TAKEN`].
    pub protocol: u32,
    /// Its manifest's `id`.
    pub id: String,
}

/// A link to look behind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolve {
    /// The link.
    pub url: String,
    /// The connector's settings by their keys.
    #[serde(default)]
    pub settings: Hidden<Map<String, Json>>,
    /// The [`Choice::id`] a person chose, where they did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    /// The site's cookies, where a person allows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cookies: Option<Hidden<String>>,
    /// The link is a page already seen. For `edm.video` alone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub page: bool,
}

/// What a connector is asked to read of a site: the Grabber's search, as the connector reads it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CrawlAsk {
    /// The start page, with the login Options › Sign-ins keeps for the site where it has one.
    pub page: String,
    /// File types wanted, without dots; empty takes every file.
    #[serde(default)]
    pub types: Vec<String>,
    /// Pages past the start page to read; 0 reads the start page alone.
    #[serde(default)]
    pub depth: u8,
    /// Read pages on other sites than the start page's too.
    #[serde(default)]
    pub other_sites: bool,
    /// Only files whose path has one of these in it; empty is any.
    #[serde(default)]
    pub include: Vec<String>,
    /// Files and pages whose path has one of these in it are left out.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Minutes to read pages for before it stops with what it has; 0 is no limit but the page
    /// most.
    #[serde(default)]
    pub minutes: u64,
    /// Smallest file in KB to keep; 0 is any.
    #[serde(default)]
    pub min_kb: u64,
    /// Largest file in KB to keep; 0 is any.
    #[serde(default)]
    pub max_kb: u64,
    /// The connector's settings by their keys.
    #[serde(default)]
    pub settings: Hidden<Map<String, Json>>,
}

/// What a connector is asked to save for offline reading: a site read, written under `folder`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CopyAsk {
    /// The site's scope, as [`CrawlAsk`].
    #[serde(flatten)]
    pub scope: CrawlAsk,
    /// The folder to write the pages and the files they need into.
    pub folder: String,
}

/// What a site read found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crawled {
    /// The files' addresses, each once, in the order they were found.
    pub files: Vec<String>,
    /// How many pages were read.
    pub pages: usize,
    /// Whether it stopped at its time limit or was cancelled, with pages left to read.
    #[serde(default)]
    pub stopped: bool,
}

/// What an offline copy saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Copied {
    /// How many pages were saved.
    pub pages: usize,
    /// How many files the pages need were saved beside them.
    pub resources: usize,
    /// The start page's saved file, to open first.
    pub index: String,
    /// Whether it stopped early with more to read.
    #[serde(default)]
    pub stopped: bool,
}

/// What is behind a link: one of these.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resolved {
    /// What to fetch. The first is the row's; more become rows of their own.
    Targets(Vec<Target>),
    /// What a person can choose from. The link is asked for again with the chosen one.
    Choices(Vec<Choice>),
    /// A video page as it was read. From `edm.video` alone.
    Reading(String),
    /// What to show of another site's page. From `edm.video` alone.
    Card(Card),
}

/// A video as a person knows it, before it is fetched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    /// Its title.
    pub title: String,
    /// The site it is on.
    pub site: String,
    /// Its length in seconds, where the page says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u64>,
    /// The address of its picture, where the page names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
}

/// One file to fetch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    /// Its address.
    pub url: String,
    /// What to call it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// What to send with the request.
    #[serde(default)]
    pub headers: Hidden<BTreeMap<String, String>>,
    /// Its sound, where that is apart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_track_url: Option<String>,
    /// Its size in bytes, where known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// One thing to choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    /// What comes back as [`Resolve::quality`].
    pub id: String,
    /// What a person reads.
    pub label: String,
}

/// A row to start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    /// The row's number: every later message about it carries it.
    pub row: u64,
    /// What to start from.
    pub source: Source,
    /// The folder to write into.
    pub dir: String,
    /// The files' places to fetch; `None` is all of them.
    #[serde(default)]
    pub only: Option<Vec<usize>>,
    /// Trackers to ask besides its own.
    #[serde(default)]
    pub trackers: Vec<String>,
    /// Its speed limits.
    #[serde(default)]
    pub limits: Limits,
    /// How its engine is set.
    pub setup: Setup,
}

/// What a row starts from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// A link, as `magnet:`.
    Url(String),
    /// A file on this computer, by its path.
    File(String),
}

/// Speed limits in bytes a second; `None` is no limit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    /// The most fetched.
    #[serde(default)]
    pub download_bps: Option<u32>,
    /// The most sent.
    #[serde(default)]
    pub upload_bps: Option<u32>,
}

/// How the engine is set. The adapter is [`Hello::network`]'s.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// Only the trackers find peers.
    #[serde(default)]
    pub private: bool,
    /// Peers may connect to this computer.
    #[serde(default)]
    pub listen: bool,
    /// The router is asked to let them in.
    #[serde(default)]
    pub upnp: bool,
    /// The file the engine keeps its known DHT nodes in.
    #[serde(default)]
    pub dht_nodes: Option<String>,
    /// The list of peers never to connect to.
    #[serde(default)]
    pub blocklist_url: Option<String>,
    /// Peers and trackers are not told which client this is.
    #[serde(default)]
    pub hide_identity: bool,
    /// The proxy this row goes through, empty for none; left out, it is [`Hello::network`]'s.
    #[serde(default)]
    pub proxy: Option<Hidden<String>>,
}

/// A row has started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    /// What to call it.
    #[serde(default)]
    pub name: Option<String>,
    /// Its hash, in hex.
    pub info_hash: String,
    /// A link anyone can start the same from.
    pub magnet: String,
    /// Its files.
    pub files: Vec<File>,
    /// The address peers may connect to, where there is one.
    #[serde(default)]
    pub listens: Option<std::net::SocketAddr>,
}

/// One file of a row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    /// Its path within the row's folder.
    pub path: String,
    /// Its size in bytes.
    pub len: u64,
}

/// Whether what was asked was done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    /// It was.
    pub done: bool,
}

/// How a row stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// The row.
    pub row: u64,
    /// What it is doing.
    pub state: State,
    /// Why it stopped, where it did.
    #[serde(default)]
    pub error: Option<String>,
    /// Bytes fetched and checked.
    pub progress_bytes: u64,
    /// Bytes sent.
    pub uploaded_bytes: u64,
    /// Bytes of the files wanted.
    pub total_bytes: u64,
    /// Every wanted file is whole.
    pub finished: bool,
    /// Peers connected now.
    #[serde(default)]
    pub peers_connected: Option<u32>,
    /// Peers heard of.
    #[serde(default)]
    pub peers_seen: Option<u32>,
    /// Those connected that have all of it.
    #[serde(default)]
    pub seeders_connected: Option<u32>,
}

/// What a row is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Reading what it is, or checking what is there.
    Initializing,
    /// Fetching or sharing.
    Live,
    /// Paused.
    Paused,
    /// Stopped by an error.
    Error,
}

/// Why a request was not answered with a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fault {
    /// [`FAILED`], [`NOT_MINE`], [`TRY_LATER`] or [`NEEDS_SETTING_UP`]; any other is a failure.
    pub code: i64,
    /// Words for the row.
    pub message: String,
}

/// Why a line is no message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bad {
    /// Longer than [`LONGEST`].
    TooLong,
    /// Not JSON in UTF-8.
    NotJson,
    /// `jsonrpc` is not `"2.0"`.
    Version,
    /// An answer to something nobody asked.
    UnknownId,
    /// JSON, but none of the messages. The text is for the connector's log.
    Shape(String),
}

/// A line a connector of the short form writes: one of these.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Short {
    /// Words for the row.
    Said(String),
    /// The answer, as [`Resolved::Targets`].
    Targets(Vec<Target>),
    /// The answer, as [`Resolved::Choices`].
    Choices(Vec<Choice>),
    /// It failed: words for the row.
    Error(String),
}

/// The one line a connector of the short form is given, a [`Resolve`] or a [`Finished`], the end
/// included.
pub fn write_short(ask: &impl Serialize) -> Result<String, Bad> {
    let mut line = serde_json::to_string(ask).map_err(shape)?;
    line.push('\n');
    if line.len() > LONGEST {
        return Err(Bad::TooLong);
    }
    Ok(line)
}

/// What a line of the short form says.
pub fn read_short(line: &[u8]) -> Result<Short, Bad> {
    if line.len() > LONGEST {
        return Err(Bad::TooLong);
    }
    let json: Json = serde_json::from_slice(line).map_err(|_| Bad::NotJson)?;
    serde_json::from_value(json).map_err(shape)
}

#[derive(Deserialize)]
struct Envelope {
    jsonrpc: Option<Json>,
    id: Option<u64>,
    method: Option<String>,
    params: Option<Json>,
    result: Option<Json>,
    error: Option<Fault>,
}

/// A message as its line, the end included.
pub fn write_line(message: &Message) -> Result<String, Bad> {
    let body = match message {
        Message::Ask(id, request) => call(request).map(|mut body| {
            body["id"] = json!(id);
            body
        }),
        Message::Cancel(id) => Ok(json!({"method": "connector.cancel", "params": {"id": id}})),
        Message::Answer(id, Ok(result)) => Ok(json!({"id": id, "result": result})),
        Message::Answer(id, Err(fault)) => Ok(json!({"id": id, "error": fault})),
        Message::Notice(notice) => call(notice),
    };
    let mut body = body.map_err(shape)?;
    body["jsonrpc"] = json!("2.0");
    // JSON writes a line break within a text as `\n`, so the only one is the line's end.
    let line = format!("{body}\n");
    if line.len() > LONGEST {
        return Err(Bad::TooLong);
    }
    Ok(line)
}

/// The message a line carries. `asked` says whether an answer with this number is waited for.
pub fn read_line(line: &[u8], asked: &dyn Fn(u64) -> bool) -> Result<Message, Bad> {
    if line.len() > LONGEST {
        return Err(Bad::TooLong);
    }
    let json: Json = serde_json::from_slice(line).map_err(|_| Bad::NotJson)?;
    if !json.is_object() {
        return Err(Bad::Shape("not an object".into()));
    }
    let envelope: Envelope = serde_json::from_value(json).map_err(shape)?;
    if envelope.jsonrpc != Some(json!("2.0")) {
        return Err(Bad::Version);
    }
    match envelope {
        Envelope {
            method: Some(method),
            params,
            id,
            result: None,
            error: None,
            ..
        } => {
            let params = params.unwrap_or_default();
            if id.is_none() && method == "connector.cancel" {
                return params["id"]
                    .as_u64()
                    .map(Message::Cancel)
                    .ok_or_else(|| Bad::Shape("connector.cancel without an id".into()));
            }
            let call = Json::Object(Map::from_iter([(method, params)]));
            match id {
                Some(id) => Ok(Message::Ask(
                    id,
                    serde_json::from_value(call).map_err(shape)?,
                )),
                None => Ok(Message::Notice(
                    serde_json::from_value(call).map_err(shape)?,
                )),
            }
        }
        Envelope {
            method: None,
            id: Some(id),
            result,
            error,
            ..
        } => {
            let answer = match (result, error) {
                (Some(result), None) => Ok(result),
                (None, Some(fault)) => Err(fault),
                _ => return Err(Bad::Shape("neither one result nor one error".into())),
            };
            if !asked(id) {
                return Err(Bad::UnknownId);
            }
            Ok(Message::Answer(id, answer))
        }
        _ => Err(Bad::Shape("neither a method nor an answer".into())),
    }
}

/// `{method: params}` as `{"method": method, "params": params}`.
fn call(said: &impl Serialize) -> serde_json::Result<Json> {
    let mut one = serde_json::to_value(said)?;
    let one = one.as_object_mut().map(std::mem::take).unwrap_or_default();
    Ok(one
        .into_iter()
        .next()
        .map(|(method, params)| json!({"method": method, "params": params}))
        .unwrap_or_default())
}

fn shape(error: serde_json::Error) -> Bad {
    Bad::Shape(error.to_string())
}

#[cfg(test)]
mod tests;
