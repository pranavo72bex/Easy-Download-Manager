// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a row of the download list says, in words both windows show: its
//! status (with why it waits, retries or failed), its size, its folder.
//! What the last read of the list told beside the rows (ranges being tried
//! again, torrents' swarms, finished rows another has taken the file of,
//! the download limit) is kept here per thread, set by each read.

use std::collections::HashMap;

use edm_core::{Entry, Id, State};

use crate::format;
use crate::i18n::t;

/// A state's own word, as the wire spells it.
pub fn kind(state: &State) -> &'static str {
    match state {
        State::Queued => "queued",
        State::Running => "running",
        State::Paused => "paused",
        State::Completed => "completed",
        State::Failed(_) => "failed",
        State::Cancelled => "cancelled",
    }
}

pub use edm_shell::app::names::category_word;

pub use edm_shell::app::rules::link_expired;

/// The name a row is shown by, and its kind: the application's
/// (`edm_shell::app::names`).
pub use edm_shell::app::names::{kind_of, name_of};

/// Why a row paused by itself, in plain words: a full disk names its
/// folder, as a failed one does.
pub fn stalled_said(row: &Entry) -> String {
    let words = crate::i18n::t;
    match format::reason(&row.stalled) {
        Some("the disk is full") if !going_into(row).is_empty() => {
            crate::i18n::fill(words("the disk is full in {}"), &[&going_into(row)])
        }
        Some(plain) => words(plain).to_string(),
        None => row.stalled.clone(),
    }
}

/// What the Status column says.
pub fn status_of(row: &Entry) -> String {
    status_in(row, t)
}

thread_local! {
    /// The rows a range is being retried for, as the last refresh found
    /// them: the attempt and how many there may be (0 for no end). Kept
    /// beside the rows, which the engine hands over without it.
    static RETRYING: std::cell::RefCell<HashMap<Id, (u32, u32, String)>> =
        std::cell::RefCell::new(HashMap::new());
    /// When each retrying row tries again.
    static NEXT_TRY: std::cell::RefCell<HashMap<Id, std::time::Instant>> =
        std::cell::RefCell::new(HashMap::new());
}

/// What the engine now says about retries, for the statuses drawn next.
pub fn set_retrying(now: HashMap<Id, (u32, u32, String, std::time::Instant)>) {
    NEXT_TRY.with(|n| {
        *n.borrow_mut() = now.iter().map(|(id, r)| (*id, r.3)).collect();
    });
    RETRYING.with(|r| {
        *r.borrow_mut() = now
            .into_iter()
            .map(|(id, (attempt, of, why, _))| (id, (attempt, of, why)))
            .collect();
    });
}

/// Whether any row is waiting to try again, as the last refresh found them.
#[must_use]
pub fn retrying_any() -> bool {
    RETRYING.with(|r| !r.borrow().is_empty())
}

/// How long until a retrying row tries again: nothing once it is due.
pub fn next_try(id: Id) -> Option<std::time::Duration> {
    let at = NEXT_TRY.with(|n| n.borrow().get(&id).copied())?;
    at.checked_duration_since(std::time::Instant::now())
        .filter(|left| !left.is_zero())
}

thread_local! {
    /// Whether the download limit, not the schedule, is what holds rows
    /// that wait by themselves, as the last refresh found it.
    static LIMIT_HOLDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// Each running torrent's swarm, as the last refresh found it.
    static SWARMS: std::cell::RefCell<HashMap<Id, edm_core::Swarm>> =
        std::cell::RefCell::new(HashMap::new());
}

/// What the engine now says of each running torrent's swarm.
pub fn set_swarms(now: HashMap<Id, edm_core::Swarm>) {
    SWARMS.with(|s| *s.borrow_mut() = now);
}

/// A running torrent's swarm, as the last refresh found it.
pub fn swarm_of(id: Id) -> Option<edm_core::Swarm> {
    SWARMS.with(|s| s.borrow().get(&id).copied())
}

/// What holds waiting rows now, for the statuses drawn next.
pub fn set_limit_holds(now: bool) {
    LIMIT_HOLDS.with(|l| l.set(now));
}

thread_local! {
    /// What of the computer's state holds every row (a metered connection, a low battery), as
    /// the last refresh found it.
    static HELD_BY: std::cell::Cell<Option<edm_core::Hold>> = const { std::cell::Cell::new(None) };
}

/// What of the computer's state holds the rows now, for the statuses drawn next.
pub fn set_held_by(now: Option<edm_core::Hold>) {
    HELD_BY.with(|h| h.set(now));
}

/// What of the computer's state holds the rows, as the last refresh found it.
fn held_now() -> Option<edm_core::Hold> {
    HELD_BY.with(std::cell::Cell::get)
}

thread_local! {
    /// How long until the download limit allows more, and when a closed schedule opens ("23:00",
    /// "Mon 01:00"), as the last refresh found them: a waiting row says until when.
    static HOLD_TIMES: std::cell::RefCell<(Option<std::time::Duration>, Option<String>)> =
        const { std::cell::RefCell::new((None, None)) };
}

/// Until when waiting rows are held, for the statuses drawn next: the download limit's wait
/// (`allowance`), and when the schedule opens where it is closed.
pub fn set_hold_times(allowance: Option<std::time::Duration>, schedule: &edm_core::Schedule) {
    let opens = (schedule.enabled && !schedule.open())
        .then(|| crate::held::opens_next(schedule))
        .flatten();
    HOLD_TIMES.with(|h| *h.borrow_mut() = (allowance, opens));
}

/// The attempt, how many there may be (0 for no end) and why, for a row
/// a range is being tried again for, as the last read found it.
pub fn retrying(id: Id) -> Option<(u32, u32, String)> {
    RETRYING.with(|r| r.borrow().get(&id).cloned())
}

/// What the engine said of a failure, word for word, where the status
/// says it in plainer words: shown on hover.
pub fn failure_as_said(row: &Entry) -> Option<&str> {
    match &row.state {
        State::Failed(raw) if format::reason(raw).is_some() => Some(raw),
        _ => None,
    }
}

/// Row rules the status bar and the list share: the application's.
pub use edm_shell::app::rules::{fetched_all, waits_for_its_queue};

/// A fraction as a whole percent, rounded down.
pub fn whole_percent(fraction: f64) -> u32 {
    (fraction * 100.0).clamp(0.0, 100.0).floor() as u32
}

/// The folder a row's file is in, once finished, or the one it was asked
/// to go to; empty where that is the download folder's own choice.
pub fn folder_of(row: &Entry) -> String {
    if !row.path.is_empty() {
        return std::path::Path::new(&row.path)
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
    }
    row.save_dir.clone().unwrap_or_default()
}

/// Whether Windows may be asking about EDM and the network (`edm_shell::firewall`); never in the
/// unit tests, which say a row's words without a firewall.
fn firewall_may_ask() -> bool {
    !cfg!(test) && edm_shell::firewall::may_ask()
}

/// What the Status column says, in English whatever the window's language: what the control
/// protocol reports, so a script reads the same words on
/// every machine.
pub fn status_in_english(row: &Entry) -> String {
    status_in(row, |english| english)
}

/// What the Status column says, each word through `words` (the language in
/// force, or English for the control port).
pub fn status_in(row: &Entry, words: fn(&'static str) -> &'static str) -> String {
    let state = state_in(row, words);
    // What the download said of itself (`Entry::said`), after its state.
    // A premiere waited for says what for in its state's place: "Starting…" read as stuck
    //.
    let premiere =
        matches!(row.state, State::Running) && edm_core::videopage::waits_for_premiere(&row.said);
    match note_in(&row.said, words) {
        Some(note) if premiere => crate::i18n::fill(words("Waiting: {}"), &[&note]),
        Some(note) if !state.is_empty() => format!("{state} · {note}"),
        Some(note) => note,
        None => state,
    }
}

/// A download's note (`edm_core::NOTES`, a number in it where its template has `{}`) in the
/// language `words` gives; `None` for none, or one no template matches.
pub fn note_in(said: &str, words: fn(&'static str) -> &'static str) -> Option<String> {
    if said.is_empty() {
        return None;
    }
    edm_core::NOTES
        .iter()
        .find_map(|&template| match template.split_once("{}") {
            None => (said == template).then(|| words(template).to_string()),
            Some((before, after)) => {
                let number = said.strip_prefix(before)?.strip_suffix(after)?;
                number
                    .chars()
                    .all(|c| c.is_ascii_digit())
                    .then(|| crate::i18n::fill(words(template), &[&number]))
            }
        })
}

/// The row's own state in words, without its note.
fn state_in(row: &Entry, words: fn(&'static str) -> &'static str) -> String {
    match &row.state {
        State::Running => running_in(row, words),
        State::Queued => words("Queued").into(),
        State::Paused => paused_in(row, words),
        State::Completed => completed_in(row, words),
        State::Failed(_) => failed_in(row, words),
        State::Cancelled => words("Cancelled").into(),
    }
}

/// A download under way in words: retrying, how far it is, or what it waits for; empty for
/// one that is not under way.
fn running_in(row: &Entry, words: fn(&'static str) -> &'static str) -> String {
    match &row.state {
        // Said while a range waits to be tried again: the bar drops back
        // and climbs, which read as a fault.
        // With why, where EDM can say it plainly: "Retrying (attempt 5 of
        // 10)" alone read as EDM stuck on nothing.
        State::Running if retrying(row.id).is_some() => match retrying(row.id) {
            Some((attempt, of, why)) => {
                let cause = format::retry_cause(&why).map(words);
                let said = match (of > 0, cause) {
                    (true, Some(cause)) => {
                        crate::i18n::fill(words("{} (retry {} of {})"), &[&cause, &attempt, &of])
                    }
                    (true, None) => {
                        crate::i18n::fill(words("Retrying (attempt {} of {})"), &[&attempt, &of])
                    }
                    (false, Some(cause)) => {
                        crate::i18n::fill(words("{} (retry {})"), &[&cause, &attempt])
                    }
                    (false, None) => crate::i18n::fill(words("Retrying (attempt {})"), &[&attempt]),
                };
                // When it tries again, so a wait is not taken for a stall.
                match next_try(row.id) {
                    Some(left) => format!(
                        "{said} · {}",
                        crate::i18n::fill(words("next try in {}"), &[&format::span(left)])
                    ),
                    None => said,
                }
            }
            None => String::new(),
        },
        State::Running => match row.progress.fraction() {
            // A torrent with nothing arriving is waiting for peers, said:
            // "0%" stood there with nothing to say why.
            Some(f)
                if edm_core::is_torrent(&row.url)
                    && row.progress.speed < 1.0
                    && !fetched_all(row) =>
            {
                format!("{}% · {}", whole_percent(f), words("waiting for peers"))
            }
            // Every byte in, its parts being put together: said, not "100%"
            // for as long as that takes, tens of seconds for a large file
            // on a slow disk.
            Some(_) if fetched_all(row) => words("Joining parts…").into(),
            // Whole percents everywhere, rounded down so 99.9 is not 100:
            // the list said 28.88% beside a bar saying 28%.
            Some(f) => format!("{}%", whole_percent(f)),
            // A length the server did not say: what has arrived, and how
            // fast, rather than "Starting…" for the whole run.
            None if row.progress.downloaded > 0 => {
                if row.progress.speed > 1.0 {
                    format!(
                        "{} · {}",
                        format::bytes(row.progress.downloaded),
                        format::rate(row.progress.speed)
                    )
                } else {
                    format::bytes(row.progress.downloaded)
                }
            }
            // A torrent with nothing yet is looking for peers, for as long
            // as that takes; "Starting…" read as stuck.
            // The first torrent makes Windows ask, in a window of its own that
            // can sit behind others, whether EDM may use the network: said
            // until Windows has an answer for EDM.
            None if edm_core::is_torrent(&row.url) && firewall_may_ask() => {
                words("Finding peers… Windows may be asking whether EDM may use the network: allow it in that window").into()
            }
            None if edm_core::is_torrent(&row.url) => words("Finding peers…").into(),
            None => words("Starting…").into(),
        },
        _ => String::new(),
    }
}

/// A paused download in words: what holds it, or how far it got; empty for one that is not
/// paused.
fn paused_in(row: &Entry, words: fn(&'static str) -> &'static str) -> String {
    match &row.state {
        // Held for the computer's state, said first: it is what holds every row now, whatever
        // the schedule.
        State::Paused if row.paused_by_schedule && held_now().is_some() => {
            let why = held_now().map_or("", edm_core::Hold::said);
            crate::i18n::fill(words("Waiting: {}"), &[&words(why)])
        }
        // Held by the schedule or the download limit, not by a person: it
        // goes on by itself, which "Stopped" would not say.
        // Saying what for: "Waiting" alone read as stuck.
        // And until when.
        State::Paused if row.paused_by_schedule => {
            let (allowance, opens) = HOLD_TIMES.with(|h| h.borrow().clone());
            if LIMIT_HOLDS.with(std::cell::Cell::get) {
                match allowance {
                    Some(left) => crate::i18n::fill(
                        words("Waiting for the download limit · more in {}"),
                        &[&format::span(left)],
                    ),
                    None => words("Waiting for the download limit").into(),
                }
            } else {
                match opens {
                    Some(at) => {
                        crate::i18n::fill(words("Waiting for the schedule · starts {}"), &[&at])
                    }
                    None => words("Waiting for the schedule").into(),
                }
            }
        }
        // Added for later: it waits for its queue to be started, and does
        // not start by itself, which "Queued" did not say.
        // Stopped by itself for want of room or of its folder's drive.
        State::Paused if !row.stalled.is_empty() => {
            crate::i18n::fill(words("Paused: {}"), &[&stalled_said(row)])
        }
        State::Paused if waits_for_its_queue(row) => words("Waiting for Start queue").into(),
        // How far it got, so a stopped row is not mistaken for one that
        // never started.
        State::Paused => match row.progress.fraction() {
            Some(f) if f > 0.0 => format!("{} · {}%", words("Stopped"), whole_percent(f)),
            _ => words("Stopped").into(),
        },
        _ => String::new(),
    }
}

/// `disguise::program_in`'s words, as English keys the translations know.
fn disguise_words(kind: Option<&str>) -> &'static str {
    match kind {
        Some("a Windows program") => "a Windows program",
        Some("a Linux program") => "a Linux program",
        Some("a macOS program") => "a macOS program",
        Some("an Android app’s code") => "an Android app’s code",
        Some("a script") => "a script",
        _ => "a program",
    }
}

/// A finished download in words: its file missing, its time left, or its sharing; empty for
/// one that is not finished.
fn completed_in(row: &Entry, words: fn(&'static str) -> &'static str) -> String {
    match &row.state {
        // Its file moved or deleted since: said so in Properties and to the
        // control protocol too, as the list says it (Properties
        // said "Complete").
        State::Completed if gone(row) => words("File missing").into(),
        // A program named as a picture or a document: said before anything else
        // of a finished file, as it is what to know before opening it.
        State::Completed if row.disguised.is_some() => crate::i18n::fill(
            words("Complete · not what its name says: {}"),
            &[&words(disguise_words(row.disguised.as_deref()))],
        ),
        // "Delete file after": how long the file has left before it goes
        // to the Trash, the row with it.
        State::Completed if row.delete_after.is_some() => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            match row.delete_due_in(now) {
                Some(left) if left > 0 => crate::i18n::fill(
                    words("Complete · to the Trash in {}"),
                    &[&format::span(std::time::Duration::from_secs(left))],
                ),
                _ => words("Complete").into(),
            }
        }
        // A finished torrent kept shared says so, and how much it has sent.
        State::Completed
            if !row.path.is_empty()
                && edm_core::sharing(std::path::Path::new(&row.path)).is_some() =>
        {
            let sent = edm_core::sharing(std::path::Path::new(&row.path)).map_or(0, |s| s.sent);
            crate::i18n::fill(
                words("Complete · sharing, {} sent"),
                &[&format::bytes(sent)],
            )
        }
        State::Completed => words("Complete").into(),
        _ => String::new(),
    }
}

/// A failed download in two or three words, for the list's Status cell ("Link no longer
/// works", "Disk full"): [`status_of`]'s sentence is on hover and in Download details. `None`
/// for one that has not failed.
pub fn short_failure(row: &Entry) -> Option<String> {
    let State::Failed(reason) = &row.state else {
        return None;
    };
    let short = if needs_sign_in(row) && format::reason(reason).is_none() {
        "Sign-in needed"
    } else {
        format::short_reason(reason)
    };
    Some(t(short).to_string())
}

/// A failed download in words, plainly where EDM knows them, as a sentence ("This link no
/// longer works"); empty for one that has not failed. No "Error:" before it: the row's mark and
/// colour say it failed, and the word took a third of the cell.
fn failed_in(row: &Entry, words: fn(&'static str) -> &'static str) -> String {
    match &row.state {
        // A server that wants a sign-in says where to give one: the plain
        // sentences for 401 and 403 do (`format::REASONS`); anything else
        // with that status is said as the engine said it, with where. The
        // address and the server's own page were shown in the row.
        State::Failed(reason) if needs_sign_in(row) && format::reason(reason).is_none() => {
            format!(
                "{} — {}",
                sentence(reason),
                words("it needs a sign-in: Properties › User name")
            )
        }
        // In plain words where EDM knows them; the engine's own on hover.
        // A full disk says which folder's: "the disk is full" left a person
        // to guess which disk.
        State::Failed(reason)
            if format::reason(reason) == Some("the disk is full")
                && !going_into(row).is_empty() =>
        {
            crate::i18n::fill(words("The disk is full in {}"), &[&going_into(row)])
        }
        // A video page that failed, with nothing more specific known: the
        // reader's own words follow the sentence.
        State::Failed(reason)
            if format::reason(reason) == Some(format::VIDEO_NOT_GOT)
                && format::video_said(reason).is_some() =>
        {
            let said = format::video_said(reason).unwrap_or_default();
            sentence(&format!("{} ({said})", words(format::VIDEO_NOT_GOT)))
        }
        State::Failed(reason) => sentence(format::reason(reason).map_or(reason.as_str(), words)),
        _ => String::new(),
    }
}

/// `words` as a sentence begins: its first letter a capital, where its script has capitals.
pub fn sentence(words: &str) -> String {
    let mut letters = words.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// The folder a row's file was going into: the one chosen for it, else the
/// download folder it began in; empty where neither is known yet.
pub fn going_into(row: &Entry) -> String {
    row.save_dir
        .clone()
        .filter(|d| !d.trim().is_empty())
        .unwrap_or_else(|| row.began_in.clone())
}

/// Whether `row` failed as a server refusing without a sign-in does (401, 403): by the kind
/// of its failure, not its words.
pub fn needs_sign_in(row: &Entry) -> bool {
    matches!(
        row.failed_as(),
        Some(edm_core::FailKind::Refused(401 | 403))
    )
}

/// What the Size column says.
pub fn size_of(entry: &Entry) -> String {
    let size = shown_size(entry).map(format::bytes).unwrap_or_default();
    // A stream's size from its pieces so far, not a server's word.
    if entry.progress.estimated && entry.state != State::Completed && !size.is_empty() {
        format!("≈ {size}")
    } else {
        size
    }
}

/// The size the Size column shows: the file's, or what has arrived of one
/// whose length the server did not say. The column sorts by it.
pub fn shown_size(entry: &Entry) -> Option<u64> {
    entry
        .progress
        .total
        .or(Some(entry.progress.downloaded).filter(|n| *n > 0))
}

/// A finished row whose file is no longer where EDM saved it.
pub fn gone(entry: &Entry) -> bool {
    SUPERSEDED.with(|s| {
        let superseded = s.borrow();
        LOOKED.with(|looked| match &*looked.borrow() {
            // As last looked for, off the window's thread.
            Some(missing) => {
                !entry.path.is_empty()
                    && (superseded.contains(&entry.id)
                        || missing.get(&entry.id).is_some_and(|p| *p == entry.path))
            }
            None => edm_shell::app::rules::file_gone(entry, &superseded),
        })
    })
}

thread_local! {
    /// The finished files found missing where a window looks for them off
    /// its own thread (`look_for`, `set_looked`), by row, with the path
    /// looked at; `None` where nothing looks so, and
    /// `gone` then asks the disk as each row is drawn. Two `stat` calls for
    /// each finished row on screen, at every frame, were the GPUI window's.
    static LOOKED: std::cell::RefCell<Option<HashMap<Id, String>>> =
        const { std::cell::RefCell::new(None) };
}

/// Each of `files` (a row and its file's path) whose file is no longer
/// there: the disk asked, so call it off the window's thread.
#[must_use]
pub fn look_for(files: Vec<(Id, String)>) -> Vec<(Id, String, bool)> {
    files
        .into_iter()
        .map(|(id, path)| {
            let there = std::path::Path::new(&path).exists();
            (id, path, there)
        })
        .collect()
}

/// What a look (`look_for`) found, kept for `gone`; true where a row's
/// word changes by it.
pub fn set_looked(found: Vec<(Id, String, bool)>) -> bool {
    LOOKED.with(|looked| {
        let mut looked = looked.borrow_mut();
        let missing = looked.get_or_insert_with(HashMap::new);
        let mut changed = false;
        for (id, path, there) in found {
            if there {
                changed |= missing.remove(&id).is_some();
            } else if missing.get(&id) != Some(&path) {
                missing.insert(id, path);
                changed = true;
            }
        }
        changed
    })
}

/// How a row stands for the commands' rules (`commands::applies`), as
/// every presentation and the headless EDM see it: waiting to try again
/// after a failure, its file gone, or something a player can show.
pub struct Looks;

impl edm_shell::app::commands::Looks for Looks {
    fn retrying(&self, id: Id) -> bool {
        retrying(id).is_some()
    }

    fn gone(&self, row: &Entry) -> bool {
        gone(row)
    }

    fn plays(&self, row: &Entry) -> bool {
        matches!(
            kind_of(row),
            Some(edm_core::Category::Videos | edm_core::Category::Audio)
        )
            // A torrent's row is named after it, not its files: its largest file is
            // previewed while it downloads, in order.
            || edm_core::is_torrent(&row.url)
    }
}

thread_local! {
    /// Finished rows whose path a row finished since also wrote: the
    /// file there is that one's. A row whose file was deleted turned
    /// "Complete" again when the same address was downloaded anew under
    /// its old name.
    static SUPERSEDED: std::cell::RefCell<std::collections::HashSet<edm_core::Id>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

/// Which finished rows another, later one has taken the file of, as the
/// rows now stand.
pub fn set_superseded<R: std::borrow::Borrow<edm_core::Entry>>(rows: &[R]) {
    let superseded = edm_shell::app::rules::superseded(rows);
    SUPERSEDED.with(|s| *s.borrow_mut() = superseded);
}

/// Resume's words for the rows chosen, in English, as every window says
/// them on its menus: Retry where each one failed, Start now where the
/// schedule or the download limit holds each one, else Resume's own.
#[must_use]
pub fn resume_word(chosen: &[&Entry]) -> &'static str {
    if chosen.is_empty() {
        return edm_shell::app::commands::Command::DownloadNow.label();
    }
    if chosen.iter().all(|r| matches!(r.state, State::Failed(_))) {
        return "Retry";
    }
    if chosen
        .iter()
        .all(|r| r.state == State::Paused && r.paused_by_schedule)
    {
        return "Start now";
    }
    edm_shell::app::commands::Command::DownloadNow.label()
}

/// What the list says where it shows no row, in the language in force: a
/// heading, the line under it, and whether the next step is offered (the
/// Add URL button and where links may be dropped), which it is
/// only while nothing at all is listed. `listed_any` is whether the list
/// holds any row; `filtered` whether words are typed in the search box.
#[must_use]
pub fn empty_words(listed_any: bool, filtered: bool) -> (&'static str, &'static str, bool) {
    if !listed_any {
        (
            t("No downloads yet"),
            t("Add URL, paste a link, or send one from your browser."),
            true,
        )
    } else if filtered {
        (
            t("Nothing here"),
            t("No download here matches the filter."),
            false,
        )
    } else {
        // Done and In progress are places, not categories.
        (t("Nothing here"), t("Nothing here yet."), false)
    }
}

#[cfg(test)]
mod tests;
