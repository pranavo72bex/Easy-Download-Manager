// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! BitTorrent, the one kind of download the browser side cannot do at all.
//!
//! An extension has no sockets, so a magnet link is the clearest case of
//! something only the desktop engine can take. The engine is a connector's (`edm.torrent`, or one
//! a person added); this gives it the
//! same shape as the HTTP downloader: given a URL and the shared `Options`,
//! it reports progress and returns a `Finished`, so the queue drives a
//! torrent exactly as it drives a file and nothing above this line has to
//! know the difference.
//!
//! A torrent's whole lifetime is one call the queue already knows how to start, pause and
//! resume: the connector lets go of it as the call ends, a paused torrent's files stay on disk,
//! and a fresh run resumes from them.

use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use std::path::{Path, PathBuf};

use crate::connectors::queue_item::Standing;
use crate::connectors::rpc::{Hidden, Limits, Setup, Source, Start, State, Status};
use crate::connectors::{runs, telling, Trouble, RUNS_TORRENTS};
use engine::{Ask, Engine};
use futures_util::StreamExt;
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

use crate::download::{Finished, Options, Update};
use crate::{category, Error};

mod blocklist;
mod chosen;
mod engine;
mod follow;
mod placing;
pub(crate) mod republish;
mod run;
mod staging;
use blocklist::blocklist_file;
pub use chosen::{Share, TorrentPrivacy};
pub(crate) use follow::{ask_announce, hold_sharing};
use follow::{sharing_held, Follow};
#[cfg(all(test, unix))]
use placing::copy_across;
#[cfg(test)]
use placing::folder_name;
use placing::place;
use run::*;

/// A torrent's swarm as its engine last saw it: shown beside the bytes, as
/// a torrent has peers where a file has connections.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Swarm {
    /// Peers connected now.
    pub connected: u32,
    /// Peers known: every address found for it this run, connected or not.
    pub known: u32,
    /// Of those connected, the seeders: peers with the whole torrent. The rest connected are
    /// leechers, still fetching it themselves.
    pub seeders: u32,
    /// Bytes sent to peers this run.
    pub uploaded: u64,
    /// Bytes a second sent to peers, over the last sample.
    pub upload_speed: f64,
}

impl Swarm {
    /// Peers connected that are still fetching the torrent themselves (leechers).
    pub fn leechers(&self) -> u32 {
        self.connected.saturating_sub(self.seeders)
    }

    /// The swarm as the engine's sample counts it, with the upload speed since
    /// the sample before (`before`, `dt` seconds earlier).
    fn of(stats: &Status, before: Option<u64>, dt: f64) -> Swarm {
        let connected = stats.peers_connected.unwrap_or(0);
        let uploaded = stats.uploaded_bytes;
        Swarm {
            connected,
            known: stats.peers_seen.unwrap_or(0).max(connected),
            seeders: stats.seeders_connected.unwrap_or(0).min(connected),
            uploaded,
            upload_speed: match before {
                Some(before) if dt > 0.0 => uploaded.saturating_sub(before) as f64 / dt,
                _ => 0.0,
            },
        }
    }
}

/// What only a torrent's download reads, beside the file download's options.
#[derive(Debug, Clone, Default)]
pub struct TorrentOptions {
    /// The files to fetch, by their place in the torrent; `None` is every file.
    pub only: Option<Vec<usize>>,
    /// The wanted files tier by tier where their priorities differ ([`tiers`]):
    /// the first is asked for, the next added once it is whole. Empty where
    /// they are fetched together.
    pub tiers: Vec<Vec<usize>>,
    /// Where the list of peers never connected to is: an address on the web,
    /// or a file on this computer. `None` for no list.
    pub blocklist: Option<String>,
    /// Keep a finished torrent shared, and how long; `None` stops it once its
    /// files are whole.
    pub share: Option<Share>,
    /// Peers found only through the torrent's trackers: no DHT and no local
    /// discovery, which announce this computer to the public network. Set by
    /// the tests, which run their swarms on loopback.
    pub no_public_discovery: bool,
    /// What the session tells peers, trackers and the router.
    pub privacy: TorrentPrivacy,
    /// Where the DHT nodes a session knew are kept for the next one ([`crate::paths::DHT_NODES`]
    /// in EDM's home); `None` keeps none.
    pub dht_nodes: Option<PathBuf>,
    /// Trackers added beside the torrent's own, `Entry::trackers`.
    pub trackers: Vec<String>,
}

impl TorrentOptions {
    /// Every file wanted, by its place in the torrent: all the tiers where
    /// there are several, else `only`. `None` is every file.
    pub fn wanted(&self) -> Option<Vec<usize>> {
        if self.tiers.is_empty() {
            return self.only.clone();
        }
        let mut all: Vec<usize> = self.tiers.iter().flatten().copied().collect();
        all.sort_unstable();
        Some(all)
    }
}

/// A finished torrent being shared: what it has sent, of a size of `size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sharing {
    /// What it has sent since it finished, in bytes.
    pub sent: u64,
    /// Its size, in bytes.
    pub size: u64,
    /// Where its session listens for peers, where it does.
    pub listening: Option<std::net::SocketAddr>,
}

type Shared = std::collections::HashMap<PathBuf, (Sharing, CancellationToken)>;

/// The finished torrents being shared, by where their files are.
fn shared() -> std::sync::MutexGuard<'static, Shared> {
    static SHARED: std::sync::OnceLock<std::sync::Mutex<Shared>> = std::sync::OnceLock::new();
    crate::lock(SHARED.get_or_init(Default::default))
}

/// Whether the finished torrent at `path` is being shared, and how far.
pub fn sharing(path: &Path) -> Option<Sharing> {
    shared().get(path).map(|(sharing, _)| *sharing)
}

/// Whether any finished torrent is being shared.
pub fn sharing_any() -> bool {
    !shared().is_empty()
}

/// Stops sharing the finished torrent at `path`, as its row is removed or its
/// files deleted: its session lets go of the files.
pub fn stop_sharing(path: &Path) {
    if let Some((_, token)) = shared().remove(path) {
        token.cancel();
    }
}

/// One file of a torrent, and whether it is fetched.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TorrentFile {
    /// Its path inside the torrent, folders apart by `/`.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// Whether it is fetched: every file is, until a person leaves it out.
    #[serde(default = "fetched")]
    pub wanted: bool,
    /// When it is fetched beside the torrent's other files.
    #[serde(default, skip_serializing_if = "Priority::is_normal")]
    pub priority: Priority,
}

/// When a torrent's file is fetched: the High ones first, the Low ones once
/// every other is whole. The torrent library has no priority between files,
/// only a file in or out, so EDM asks for one tier at a time and adds the next
/// as the last is complete; with every file Normal nothing changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    /// Fetched before the others.
    High,
    /// As every file is, until a person says otherwise.
    #[default]
    Normal,
    /// Fetched once every other file is whole.
    Low,
}

impl Priority {
    /// Whether it is the default, which the queue file leaves unwritten.
    pub fn is_normal(&self) -> bool {
        *self == Priority::Normal
    }
}

/// The wanted files in the order they are fetched, by their place in the
/// torrent: the High, then the Normal, then the Low, each tier that has a
/// file. One tier, or none, is the torrent fetched as a whole.
pub fn tiers(files: &[TorrentFile]) -> Vec<Vec<usize>> {
    [Priority::High, Priority::Normal, Priority::Low]
        .iter()
        .map(|p| {
            files
                .iter()
                .enumerate()
                .filter(|(_, f)| f.wanted && f.priority == *p)
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
        })
        .filter(|tier| !tier.is_empty())
        .collect()
}

fn fetched() -> bool {
    true
}

/// The files to fetch, by their place in the torrent, where some are left
/// out; `None` where every file is wanted (or none is known yet).
pub fn only_files(files: &[TorrentFile]) -> Option<Vec<usize>> {
    files.iter().any(|f| !f.wanted).then(|| {
        files
            .iter()
            .enumerate()
            .filter(|(_, f)| f.wanted)
            .map(|(i, _)| i)
            .collect()
    })
}

/// A torrent's files as now reported, with the choices already made kept
/// where the list is the same one (each name and size in its place).
pub fn merged_files(kept: &[TorrentFile], reported: Vec<TorrentFile>) -> Vec<TorrentFile> {
    let same = kept.len() == reported.len()
        && kept
            .iter()
            .zip(&reported)
            .all(|(k, r)| k.name == r.name && k.size == r.size);
    if same {
        kept.to_vec()
    } else {
        reported
    }
}

/// Whether this is a download for the torrent engine rather than the HTTP one.
///
/// A `.torrent` served over HTTP is caught here too: fetched as a file it
/// would save the few kilobytes of metainfo rather than the gigabytes it
/// describes, which is never what anyone means by downloading a torrent.
pub fn is_torrent(url: &str) -> bool {
    is_magnet(url) || ends_with_ignoring_case(strip_query(url.trim()), ".torrent")
}

/// Whether this is a magnet link. A scheme is case-insensitive, so
/// `Magnet:` is one too, and would otherwise have been fetched over HTTP.
fn is_magnet(url: &str) -> bool {
    url.trim()
        .get(..7)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("magnet:"))
}

/// The path of a `file://` address, which is how a desktop's file manager
/// hands EDM a `.torrent` it was asked to open.
pub fn local_file(url: &str) -> Option<std::path::PathBuf> {
    let url = url.trim();
    if !url.get(..7)?.eq_ignore_ascii_case("file://") {
        return None;
    }
    url::Url::parse(url).ok()?.to_file_path().ok()
}

/// The `file://` address of a path on this computer.
pub fn file_url(path: &std::path::Path) -> Option<String> {
    url::Url::from_file_path(path).ok().map(String::from)
}

fn ends_with_ignoring_case(s: &str, suffix: &str) -> bool {
    s.len() >= suffix.len()
        && s.get(s.len() - suffix.len()..)
            .is_some_and(|end| end.eq_ignore_ascii_case(suffix))
}

fn strip_query(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or(url)
}

/// Why a torrent is not started in this run or on this network, before any socket is opened.
fn refused_here(url: &str, options: &Options) -> Result<(), Error> {
    // A check that makes torrents (`scripts/chrome-check.py`) holds them off the network: a
    // program at a new path listening for peers raises Windows' firewall question each run.
    if crate::env::get_os("EDM_NO_SWARM").is_some_and(|v| !v.is_empty()) {
        return Err(Error::Internal(
            "torrents are held off the network in this run (EDM_NO_SWARM)".into(),
        ));
    }
    if let Some(why) = options.no_route_through_system_proxy(url, "a torrent") {
        return Err(Error::Internal(why));
    }
    // Held to one network, a torrent's every socket is bound to its adapter; on Windows the
    // library cannot bind to an adapter, so a torrent is not started there rather than sent
    // around it.
    if let Some(name) = crate::only_through::only_through().filter(|_| cfg!(windows)) {
        return Err(Error::Internal(crate::only_through::refused_words(
            "a torrent",
            &name,
        )));
    }
    Ok(())
}

/// How often the row is redrawn while a torrent transfers.
const TICK: Duration = Duration::from_millis(500);

/// Has a connector run the download at `url` to completion, reporting as it goes.
///
/// `client` is EDM's own, so a `.torrent` fetched over HTTP goes through
/// whatever proxy the file downloads use. The swarm is the connector's to reach,
/// and it is told the proxy too: it uses SOCKS5, and refuses any other rather than announcing to
/// trackers and peers directly on a machine configured to make no direct connection.
pub async fn download_torrent(
    client: &reqwest::Client,
    url: &str,
    options: &Options,
    report: Option<Sender<Update>>,
) -> Result<Finished, Error> {
    if is_torrent(url) {
        refused_here(url, options)?;
    }
    // Without a connector there is no engine: none is built into EDM.
    let missing = || Error::Internal(Trouble::NotOn(Standing::Missing).words("BitTorrent"));
    let (all, id) = match runs(url, options) {
        Some(found) => found,
        None => {
            let all = options.connectors.as_ref().ok_or_else(missing)?;
            (all, RUNS_TORRENTS.to_owned())
        }
    };

    /* Staged like every other download, under its own parts directory, and
     * moved into the download folder only when whole. Written straight into
     * the download folder, a paused torrent's half-fetched files would sit
     * there looking finished, and removing the row would leave them: the
     * queue clears a row's parts directory, and a torrent's would be empty. */
    let dir = staging::staging(&options.parts_dir).map_err(Error::Disk)?;
    // This torrent's claim on the shared ceiling, given back on every exit.
    let _share = options.limiter.share();
    // The peers never to connect to, where a list is set.
    let blocklist_url = match &options.torrent.blocklist {
        Some(address) => {
            let list = blocklist_file(client, address, &options.parts_dir);
            Some(crate::download::or_stop(&options.control, list).await?)
        }
        None => None,
    };
    let metainfo = metainfo_of(client, url, options).await?;
    let magnet = metainfo.is_none().then(|| url.to_owned());
    run::tell_magnet(report.as_ref(), magnet).await;

    let proxy = options.proxy_for(url);
    let torrent = &options.torrent;
    let private = torrent.no_public_discovery;
    let setup = Setup {
        private,
        // Reachable by peers while it downloads, as phone torrent apps are: only the peers EDM
        // dialled were used, and seeders behind a router of their own never reached it. Not behind
        // a proxy, which would show the real address.
        listen: proxy.is_none(),
        // The router asked to forward that port (UPnP), on the public network alone.
        upnp: !private && !torrent.privacy.no_upnp,
        dht_nodes: torrent
            .dht_nodes
            .as_ref()
            .filter(|_| !private)
            .map(|file| file.to_string_lossy().into_owned()),
        blocklist_url,
        hide_identity: torrent.privacy.hide_identity,
        proxy: Some(Hidden(proxy.unwrap_or_default())),
    };
    let ask = Ask {
        all: all.clone(),
        id,
        start: Start {
            // Numbered as it is started.
            row: 0,
            source: Source::Url(url.to_owned()),
            dir: dir.to_string_lossy().into_owned(),
            only: torrent.only.clone(),
            trackers: torrent.trackers.clone(),
            limits: Limits {
                download_bps: download_cap(options).await.map(NonZeroU32::get),
                upload_bps: None,
            },
            setup,
        },
        metainfo,
    };

    /* Raced against the row's control: a magnet's metadata comes from its
     * peers, and with no peer answering the start waits with no end. Stopped here,
     * the connector is told to let its half-made lookup go. */
    let (say, words) = tokio::sync::mpsc::unbounded_channel();
    let at = options.parts_dir.join("metainfo.torrent");
    let engine = telling(options, &report, ask.start(&at, say), words).await?;
    run::tell_magnet(report.as_ref(), Some(engine.magnet.clone())).await;

    let (finished, staged) = run_to_end(engine, options, report.as_ref()).await?;
    share_finished(options, ask, &staged, &finished);
    Ok(finished)
}

/// Sees `engine`'s torrent to its end and puts what is whole in its place: what finished, and
/// where it was staged.
async fn run_to_end(
    engine: Engine,
    options: &Options,
    report: Option<&Sender<Update>>,
) -> Result<(Finished, PathBuf), Error> {
    check_files(&engine, options, report).await?;

    /* Tier by tier where the files' priorities differ: the library counts
     * only the files asked for, so the row's total is every wanted file's,
     * and its "finished" ends a tier rather than the torrent. */
    let tiers = options.torrent.tiers.clone();
    let tiered_total = tiered_total(&engine, &tiers);

    transfer(&engine, options, report, &tiers, tiered_total).await?;

    let (name, bytes, staged) = finished_files(&engine, options)?;

    // Let go of by the engine, files kept, so nothing holds them open
    // while they are moved into place.
    engine
        .forget(false)
        .await
        .map_err(|e| Error::Internal(format!("the finished torrent could not be released: {e}")))?;

    let (path, category, verified, left_behind) = place(&staged, &name, options).await?;
    // Empty now, so the queue clears the parts folder that holds it.
    let _ = tokio::fs::remove_dir(&engine.dir).await;

    let finished = Finished {
        left_behind,
        disguised: None,
        path,
        bytes,
        // A torrent has no fixed connection count; it is however many peers
        // happen to be in the swarm. Zero rather than a number that means
        // something different from what the column says everywhere else.
        connections: 0,
        category,
        verified,
        mirrors: 0,
    };
    Ok((finished, staged))
}

/// Shares a finished torrent's files from where they are until its share is
/// done, in a session of its own beside the queue: the row is complete and its
/// files are the person's from the start. The session never fetches: files that
/// are no longer the torrent's whole end the sharing rather than being fetched
/// again.
fn keep_sharing(path: PathBuf, ask: Ask, at: PathBuf, size: u64, share: Share) {
    if share.ratio <= 0.0 || share.minutes == 0 || size == 0 {
        return;
    }
    let token = CancellationToken::new();
    let first = Sharing {
        sent: 0,
        size,
        listening: None,
    };
    if let Some((_, older)) = shared().insert(path.clone(), (first, token.clone())) {
        older.cancel();
    }
    tokio::spawn(async move {
        // One that ends early (files moved or changed, no session) ends quietly: the row is
        // complete either way, and only its "Sharing" goes.
        let ran_its_course = share_until(&path, ask, &at, size, share, &token)
            .await
            .unwrap_or(false);
        token.cancel();
        republish::leave(&path);
        // Nothing reads the files now: on a phone they go where other apps see them (row N9).
        republish::after_sharing(path, ran_its_course).await;
    });
}

/// The sharing itself: until `share` is done, the token is cancelled, or the
/// files stop being the torrent's whole.
async fn share_until(
    path: &Path,
    ask: Ask,
    at: &Path,
    size: u64,
    share: Share,
    token: &CancellationToken,
) -> Result<bool, Error> {
    let (say, _) = tokio::sync::mpsc::unbounded_channel();
    let engine = tokio::select! {
        () = token.cancelled() => return Ok(false),
        engine = ask.start(at, say) => engine?,
    };
    let mut deadline = Instant::now() + Duration::from_secs(share.minutes.saturating_mul(60));
    let goal = (size as f64 * share.ratio).ceil() as u64;
    let mut follow = Follow::new(PathBuf::new());
    // Since when its sharing is held with the downloads (`hold_sharing`), while it is.
    let mut held_since: Option<Instant> = None;
    let mut done = false; // the ratio sent or the time up, not stopped or failed
    loop {
        if token.is_cancelled() {
            break;
        }
        let stats = engine.stats()?;
        match stats.state {
            State::Initializing => {}
            State::Error => {
                break;
            }
            _ if !stats.finished => {
                let _ = engine.forget(false).await;
                return Err(Error::Internal("its files are no longer whole".into()));
            }
            _ => {}
        }
        let sent = stats.uploaded_bytes;
        if let Some((sharing, _)) = shared().get_mut(path) {
            *sharing = Sharing {
                sent,
                size,
                listening: engine.listens,
            };
        }
        if sent >= goal || (held_since.is_none() && Instant::now() >= deadline) {
            done = true;
            break;
        }
        if sharing_held() {
            // Paused while live, each tick: one still checking its files is paused once live.
            let _ = engine.pause().await;
            held_since.get_or_insert_with(Instant::now);
        } else if let Some(since) = held_since.take() {
            // The time held is not counted, and started again it announces itself afresh.
            deadline += since.elapsed();
            let _ = engine.resume().await;
            follow.settle();
        } else {
            follow.follow(&engine).await;
        }
        tokio::select! {
            () = token.cancelled() => break,
            () = tokio::time::sleep(TICK) => {}
        }
    }
    let _ = engine.forget(false).await;
    Ok(done)
}

/// What a torrent reports as downloaded: the engine's count, held to the
/// total and never below what was reported before.
fn high_water(before: Option<u64>, progress: u64, total: Option<u64>) -> u64 {
    progress
        .min(total.unwrap_or(u64::MAX))
        .max(before.unwrap_or(0))
}

/// The shared download ceiling, in the shape the engine wants it.
///
/// This torrent's part of the limiter every HTTP download shares, re-read
/// every tick, so one ceiling governs files, torrents and video runs
/// together as they start and stop. Zero
/// — no limit — becomes `None`, which is the engine's word for the same thing.
async fn download_cap(options: &Options) -> Option<NonZeroU32> {
    let bps = options.limiter.part().await;
    u32::try_from(bps).ok().and_then(NonZeroU32::new)
}

/// Fetches a `.torrent` file, bounded so a link that is not one cannot ask
/// for an unbounded allocation.
async fn fetch_metainfo(
    client: &reqwest::Client,
    url: &str,
    referrer: Option<&str>,
    sign_in: Option<&crate::cookies::SignIn>,
) -> Result<Vec<u8>, Error> {
    // A metainfo file is kilobytes; ten megabytes is far past any real one
    // and small enough that a mislabelled link cannot exhaust memory.
    const CAP: usize = 10 * 1024 * 1024;
    let too_large = || Error::Internal("that .torrent file is implausibly large".into());

    let res = crate::auth::send(
        client,
        crate::download::get(client, url, referrer, sign_in),
        url,
    )
    .await?;
    let res = Error::refused_or(res).await?;
    // A stated length past the cap is rejected before a byte is read.
    if res.content_length().is_some_and(|len| len > CAP as u64) {
        return Err(too_large());
    }

    // And enforced while reading, because Content-Length is a claim: a body
    // that keeps coming past the cap is stopped rather than buffered whole.
    let mut body = Vec::new();
    let mut chunks = res.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk?;
        if body.len() + chunk.len() > CAP {
            return Err(too_large());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[cfg(test)]
mod tests;

/// Whether a file's path inside a torrent stays inside the folder the torrent
/// goes in: plain parts only, and on Windows none that names a drive, a stream
/// or a device, or ends in a dot or space.
fn plain_torrent_path(path: &std::path::Path) -> bool {
    use std::path::Component;
    let mut any = false;
    for part in path.components() {
        let Component::Normal(name) = part else {
            return false;
        };
        any = true;
        let name = name.to_string_lossy();
        if name.contains('\0') {
            return false;
        }
        if cfg!(windows)
            && (name.contains(':')
                || name.ends_with('.')
                || name.ends_with(' ')
                || crate::probe::reserved_on_windows(&name))
        {
            return false;
        }
    }
    any
}

#[cfg(test)]
mod path_tests {
    use super::plain_torrent_path;
    use std::path::Path;

    #[test]
    fn a_torrent_file_path_must_stay_inside_its_folder() {
        assert!(plain_torrent_path(Path::new("album/01 track.mp3")));
        assert!(!plain_torrent_path(Path::new("")));
        assert!(!plain_torrent_path(Path::new("../x")));
        assert!(!plain_torrent_path(Path::new("/etc/x")));
        assert!(!plain_torrent_path(Path::new("album/a\0b.mp3")));
    }

    #[cfg(windows)]
    #[test]
    fn windows_drives_streams_and_devices_are_refused() {
        assert!(!plain_torrent_path(Path::new("D:/x/y.exe")));
        assert!(!plain_torrent_path(Path::new("a/b:stream")));
        assert!(!plain_torrent_path(Path::new("a/NUL")));
        assert!(!plain_torrent_path(Path::new("a/b.")));
    }
}
