// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A row's right-click menu: which items apply, by the shared rules (`commands::applies`), and
//! what each does. The Blood window draws what it is told here and holds no rule of its own.

use std::collections::{HashSet, VecDeque};
use std::path::Path;
use std::sync::Mutex;

use edm_core::{Entry, Id, State};
use edm_desktop_base::i18n::{self, t, tf, tn};
use edm_desktop_base::{asks, file_info, format, held, programs, row_edits, rows};
use edm_shell::app::backend::Backend;
use edm_shell::app::commands::{self, Command, Ran};

use crate::properties::{details, text_of};
use crate::{hand_over, plain, services};

/// The menu's groups, as the Rust window's (`reach::ROW`). Open with… is not here: it needs the
/// system's own panel to choose the app in, which the Blood window has no way to open.
const GROUPS: [&[Command]; 4] = [
    &[
        Command::OpenFile,
        Command::Preview,
        Command::OpenFolder,
        Command::MoveRename,
        Command::Redownload,
    ],
    &[
        Command::DownloadNow,
        Command::StopDownload,
        Command::UpdateLink,
        Command::CopyLink,
        Command::CopyMagnet,
        Command::AnnounceAgain,
        Command::AddTrackers,
        Command::CopyDetails,
        Command::Remove,
        Command::DeleteFile,
    ],
    &[
        Command::MoveToQueue,
        Command::RemoveFromQueue,
        Command::MoveUp,
        Command::MoveDown,
    ],
    &[Command::Properties],
];

/// What `edm_window_row_run` calls "Delete file after", which is no [`Command`].
const DELETE_AFTER: &str = "delete-after";

/// How the items chosen went, until the window asks (`edm_window_row_answer`).
static ANSWERS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// Programs a person agreed to open: each is asked about once while EDM runs.
static OPENED: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// How a chosen item went.
enum Went {
    /// Done, with the words for the status bar (or none).
    Done(String),
    /// To be asked first: the question's lines.
    Ask(Vec<String>),
    /// Not done, and why: its question stays open.
    Refused(String),
}

/// What the window sends with an item: a name, a tab and a value on each line.
struct Given<'a>(&'a str);

impl Given<'_> {
    fn get(&self, name: &str) -> &str {
        self.0
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .find(|(given, _)| *given == name)
            .map_or("", |(_, value)| value)
    }

    /// The rows named by `rows`, or `id` alone; those no longer in the list are left out.
    fn rows(&self, backend: &Backend, id: Id) -> Vec<Entry> {
        match self.get("rows") {
            "" => backend.row(id).into_iter().collect(),
            ids => rows_named(backend, ids),
        }
    }

    fn is(&self, name: &str) -> bool {
        self.get(name) == "1"
    }
}

/// The rows of "1 2 3" still in the list, each once.
fn rows_named(backend: &Backend, ids: &str) -> Vec<Entry> {
    let mut seen = HashSet::new();
    ids.split(' ')
        .filter_map(|id| id.parse::<Id>().ok())
        .filter(|id| seen.insert(*id))
        .filter_map(|id| backend.row(id))
        .collect()
}

/// The line that names a question's rows, which the window sends back with its answer.
fn asked_of(rows: impl IntoIterator<Item = Id>) -> String {
    let ids: Vec<String> = rows.into_iter().map(|id| id.to_string()).collect();
    format!("rows\t{}", ids.join(" "))
}

/// An item's words, as the Rust window's row menu says them (`rowmenu.rs`).
fn words(command: Command, rows: &[&Entry]) -> &'static str {
    match command {
        Command::DownloadNow => t(rows::resume_word(rows)),
        Command::StopDownload => t("Stop download"),
        Command::UpdateLink => t("Update download link"),
        Command::CopyLink => t("Copy link"),
        Command::CopyMagnet => t("Copy magnet link"),
        Command::AnnounceAgain => t("Announce again"),
        Command::AddTrackers => t("Add trackers…"),
        Command::CopyDetails => t("Copy details"),
        Command::Remove => t("Delete"),
        Command::MoveToQueue => t("Move to queue"),
        Command::Properties => t("Properties"),
        _ => t(command.label()),
    }
}

fn applies(backend: &Backend, command: Command, chosen: &[Entry]) -> bool {
    let all = backend.snapshot().rows;
    let chosen: Vec<&Entry> = chosen.iter().collect();
    commands::applies(command, &chosen, &all, false, &rows::Looks)
}

/// Whether the row has, or will have, a file to delete later.
fn has_file(row: &Entry) -> bool {
    !matches!(row.state, State::Failed(_) | State::Cancelled)
}

/// The menu's lines for the rows `chosen`.
fn menu(backend: &Backend, chosen: &[Entry]) -> Vec<String> {
    let chosen: Vec<&Entry> = chosen.iter().collect();
    let all = backend.snapshot().rows;
    let mut lines = Vec::new();
    for group in GROUPS {
        let items: Vec<(Command, bool)> = group
            .iter()
            .map(|&c| {
                let on = commands::applies(c, &chosen, &all, false, &rows::Looks);
                (c, on)
            })
            .collect();
        if !items.iter().any(|(_, on)| *on) {
            continue;
        }
        if !lines.is_empty() {
            lines.push("line".to_string());
        }
        for (command, on) in items {
            let (id, words) = (command.id(), words(command, &chosen));
            lines.push(format!("item\t{id}\t{words}\t{}", u8::from(on)));
        }
    }
    if chosen.iter().any(|row| has_file(row)) {
        // Ticked only where every row has the same time.
        let shared = chosen
            .first()
            .map(|row| row.delete_after)
            .filter(|first| chosen.iter().all(|row| row.delete_after == *first));
        lines.push(format!("after\t{}", t("Delete file after")));
        for (ix, (words, seconds)) in file_info::delete_after_times().iter().enumerate() {
            let now = u8::from(shared == Some(*seconds));
            lines.push(format!("time\t{ix}\t{words}\t{now}"));
        }
    }
    lines
}

/// The lines of a question: its title, what it says, and its two buttons.
fn question(title: &str, texts: &[&str], keep: &str, go: &str) -> Vec<String> {
    let mut lines = vec![format!("title\t{}", plain(title))];
    lines.extend(texts.iter().map(|text| format!("text\t{}", plain(text))));
    lines.push(format!("keep\t{keep}"));
    lines.push(format!("go\t{go}"));
    lines
}

fn field(name: &str, label: &str, placeholder: &str, value: &str) -> String {
    format!("field\t{name}\t{label}\t{placeholder}\t{}", plain(value))
}

fn open(backend: &Backend, path: &str) {
    backend.platform.open_later(path, Box::new(report));
}

/// Says why the system could not open or show a file: it answers after the item was run.
fn report(why: String) {
    edm_core::lock(&ANSWERS).push_back(format!("0\t\tdone\t{}", plain(&why)));
}

fn open_file(backend: &Backend, row: &Entry, given: &Given) -> Went {
    let named = Path::new(&row.path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| row.filename.clone());
    let program = programs::runs(&named) || row.disguised.is_some();
    if program {
        let mut opened = edm_core::lock(&OPENED);
        let opened = opened.get_or_insert_with(HashSet::new);
        if given.is("go") {
            opened.insert(row.path.clone());
        } else if !opened.contains(&row.path) {
            let (title, sentence) = programs::open_question(&named);
            let mut lines = question(title, &[&sentence], t("Cancel"), t("Open"));
            lines.push("careful\t1".to_string());
            return Went::Ask(lines);
        }
    }
    open(backend, &row.path);
    Went::Done(String::new())
}

/// Delete and Delete file: finished rows only leave the list; anything else is asked about.
fn remove(backend: &Backend, chosen: &[Entry], deleting_files: bool, given: &Given) -> Went {
    let ids: Vec<Id> = chosen.iter().map(|row| row.id).collect();
    if !deleting_files && chosen.iter().all(|row| row.state == State::Completed) {
        backend.remove_many(&ids);
        return Went::Done(tn(
            "Removed {} download from the list.||Removed {} downloads from the list.",
            ids.len() as u64,
            &[&ids.len()],
        ));
    }
    let files: Vec<&str> = chosen
        .iter()
        .filter(|row| row.state == State::Completed && Path::new(&row.path).is_file())
        .map(|row| row.path.as_str())
        .collect();
    // Delete file starts with its files ticked to go too.
    let ticked = match given.get("tick") {
        "" => deleting_files && !files.is_empty(),
        tick => tick == "1",
    };
    if !given.is("go") {
        let named = match chosen {
            [only] => Some(edm_shell::app::names::name_of(only)),
            _ => None,
        };
        let refs: Vec<&Entry> = chosen.iter().collect();
        let ask = asks::remove(&refs, files.len(), ticked, deleting_files, named);
        let texts: Vec<&str> = [ask.named.as_str(), ask.sentence]
            .into_iter()
            .chain(ask.files_sentence)
            .collect();
        let mut lines = question(ask.title, &texts, ask.keep, ask.go);
        if let Some(words) = ask.toggle {
            lines.push(format!("tick\t{words}\t{}", u8::from(ticked)));
        }
        lines.push("careful\t1".to_string());
        lines.push(asked_of(ids));
        return Went::Ask(lines);
    }
    let mut failed = Vec::new();
    if ticked {
        for path in files {
            // A finished torrent still shared lets go of its files first.
            edm_core::stop_sharing(Path::new(path));
            if let Err(e) = backend.platform.trash(path) {
                failed.push(format!("{path}: {e}"));
            }
        }
    }
    backend.remove_many(&ids);
    Went::Done(if failed.is_empty() {
        String::new()
    } else {
        tf("Couldn’t delete {}", &[&failed.join("; ")])
    })
}

fn update_link(backend: &Backend, row: &Entry, given: &Given) -> Went {
    if given.is("go") {
        return match row_edits::update_link(backend, row.id, given.get("address").trim()) {
            Ok(()) => Went::Done(String::new()),
            Err(why) => Went::Refused(why),
        };
    }
    let texts = [
        &rows::name_of(row),
        &format::shown_url(&row.url),
        t("The download’s link has expired? Paste a fresh one:"),
    ];
    let title = t("Update download link");
    let mut lines = question(title, &texts, t("Cancel"), t("Update link"));
    lines.push(field("address", "", "https://", ""));
    Went::Ask(lines)
}

fn add_trackers(backend: &Backend, row: &Entry, given: &Given) -> Went {
    if given.is("go") {
        return match backend.add_trackers(row.id, given.get("trackers")) {
            Ok(_) => Went::Done(String::new()),
            Err(why) => Went::Refused(why),
        };
    }
    let mut lines = question(t("Add trackers"), &[], t("Cancel"), t("Add"));
    lines.push(field("trackers", "", "udp://", ""));
    Went::Ask(lines)
}

fn move_to_queue(backend: &Backend, chosen: &[Entry], given: &Given) -> Went {
    if given.is("go") {
        if let Some(queue) = row_edits::queue_chosen(given.get("queue"), given.get("new")) {
            for row in chosen {
                backend.set_queue(row.id, &queue);
            }
        }
        return Went::Done(String::new());
    }
    let mut lines = question(t("Move to queue"), &[], t("Cancel"), t("Move"));
    let all = backend.snapshot().rows;
    for queue in edm_core::queue_names(all.iter().map(|r| &**r)) {
        let now = u8::from(queue == edm_core::MAIN_QUEUE);
        lines.push(format!(
            "choice\tqueue\t{}\t{now}",
            plain(&i18n::name(&queue))
        ));
    }
    lines.push(field("new", t("Or a new queue"), "", ""));
    lines.push(asked_of(chosen.iter().map(|row| row.id)));
    Went::Ask(lines)
}

fn move_rename(backend: &Backend, chosen: &[Entry], given: &Given) -> Went {
    let mut wanted = row_edits::MoveRename::of(chosen);
    let n = chosen.len();
    if given.is("go") {
        // Asked about several, there was no name to give, even where only one is left.
        if !given.get("rows").contains(' ') {
            wanted.name = given.get("name").to_string();
        }
        wanted.pattern = given.get("pattern").to_string();
        wanted.folder = given.get("folder").to_string();
        let said = wanted.carry(backend).map(|said| said.shown());
        return Went::Done(said.unwrap_or_default());
    }
    let title = t("Move/Rename");
    let mut lines;
    if n == 1 {
        lines = question(title, &[], t("Cancel"), t("Move"));
        lines.push(field("name", t("New name"), "", &wanted.name));
    } else {
        let moves = tn(
            "Moves {} finished file.||Moves {} finished files.",
            n as u64,
            &[&n],
        );
        lines = question(title, &[&moves], t("Cancel"), t("Move"));
        let empty = t("Empty keeps the names. {n} counts from 1, {name} is the old name");
        lines.push(field("pattern", t("Name pattern"), empty, ""));
    }
    lines.push(field("folder", t("Folder"), "", &wanted.folder));
    lines.push(asked_of(wanted.ids));
    Went::Ask(lines)
}

/// Resume, or Start now where the schedule, the limit, the connection or the battery holds it.
fn download_now(backend: &Backend, chosen: &[Entry], given: &Given) -> Went {
    if given.is("go") {
        for row in chosen {
            backend.start_outside_schedule(row.id);
        }
        return Went::Done(String::new());
    }
    let held = match commands::verb(Command::DownloadNow, backend, chosen, "") {
        Some(Ran::WentOn { held }) if !held.is_empty() => held,
        _ => return Went::Done(String::new()),
    };
    let names: Vec<String> = chosen
        .iter()
        .filter(|row| held.contains(&row.id))
        .map(rows::name_of)
        .collect();
    let why = match backend.held_by() {
        Some(hold) => Some(tf("Waiting: {}", &[&t(hold.said())])),
        None => held::held_because(&backend.settings(), backend.allowance_spent()),
    };
    let ask = asks::outside(&names, why);
    let texts: Vec<&str> = std::iter::once(ask.sentence.as_str())
        .chain(ask.why.as_deref())
        .chain(std::iter::once(ask.question))
        .collect();
    let mut lines = question(ask.title, &texts, ask.wait, ask.start);
    // Only those held: the others went on.
    lines.push(asked_of(held));
    Went::Ask(lines)
}

fn copied(text: &str, said: String) -> Went {
    if services::copy(text) {
        Went::Done(said)
    } else {
        Went::Done(t("Couldn’t copy it.").to_string())
    }
}

fn run(backend: &Backend, command: Command, chosen: &[Entry], given: &Given) -> Went {
    let Some(row) = chosen.first() else {
        return Went::Done(String::new());
    };
    let n = chosen.len();
    match command {
        Command::OpenFile => open_file(backend, row, given),
        Command::Preview => match backend.preview(row.id) {
            Ok(path) => {
                open(backend, &path.to_string_lossy());
                Went::Done(String::new())
            }
            Err(e) if e.starts_with("nothing") => {
                Went::Done(t("Nothing of it is on disk to preview yet.").to_string())
            }
            Err(e) => Went::Done(e),
        },
        Command::OpenFolder => {
            let platform = &backend.platform;
            platform.reveal_later(&row.path, Box::new(report));
            Went::Done(String::new())
        }
        Command::MoveRename => move_rename(backend, chosen, given),
        Command::DownloadNow => download_now(backend, chosen, given),
        Command::UpdateLink => update_link(backend, row, given),
        Command::CopyLink => {
            let links: Vec<String> = chosen
                .iter()
                .map(|row| format::copyable_url(&row.url))
                .collect();
            copied(
                &links.join("\n"),
                tn("Copied {} link.||Copied {} links.", n as u64, &[&n]),
            )
        }
        Command::CopyMagnet => {
            let magnets: Vec<&str> = chosen
                .iter()
                .filter_map(|row| row.magnet.as_deref())
                .collect();
            copied(
                &magnets.join("\n"),
                tn(
                    "Copied {} magnet link.||Copied {} magnet links.",
                    n as u64,
                    &[&n],
                ),
            )
        }
        Command::CopyDetails => match details(backend, chosen) {
            Some((text, told)) => copied(
                &text,
                tn(
                    "Copied the details of {} download.||Copied the details of {} downloads.",
                    told as u64,
                    &[&told],
                ),
            ),
            None => Went::Done(String::new()),
        },
        Command::AddTrackers => add_trackers(backend, row, given),
        Command::Remove | Command::DeleteFile => {
            remove(backend, chosen, command == Command::DeleteFile, given)
        }
        Command::MoveToQueue => move_to_queue(backend, chosen, given),
        _ => {
            commands::verb(command, backend, chosen, "");
            Went::Done(String::new())
        }
    }
}

/// Writes the right-click menu of the downloads `ids` ("1 2 3", length `len`) into `out` (up to `room` bytes), a line each,
/// and returns the number of bytes needed; 0 once they are gone. A line is
/// `item<TAB>command<TAB>words<TAB>1 where it applies`, `line` between groups,
/// `after<TAB>words` for "Delete file after", then `time<TAB>place<TAB>words<TAB>1 for now`.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_row_menu(
    ids: *const u8,
    len: usize,
    out: *mut u8,
    room: usize,
) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let (Some(backend), Some(ids)) = (crate::backend(), text_of(ids, len)) else {
            return 0;
        };
        let chosen = rows_named(&backend, ids);
        if chosen.is_empty() {
            return 0;
        }
        hand_over(&menu(&backend, &chosen).join("\n"), out, room)
    });
    result.unwrap_or(0)
}

/// Runs an item of download `id`'s menu. `text` (length `len`) has a line for each thing given,
/// its name, a tab and its value: `rows` ("1 2 3") where it is for several, `command`, then what its question was answered with (`go` 1 for
/// its button, `tick`, and its fields and choice by name), or for `delete-after` the `time`'s
/// place. Returns 0 once under way, 1 for refused; `edm_window_row_answer` says how it went.
#[no_mangle]
pub extern "C" fn edm_window_row_run(id: u64, text: *const u8, len: usize) -> i32 {
    let result = std::panic::catch_unwind(|| {
        let (Some(backend), Some(text)) = (crate::backend(), text_of(text, len)) else {
            return 1;
        };
        let given = Given(text);
        let chosen = given.rows(&backend, id);
        if chosen.is_empty() {
            return 1;
        }
        if given.get("command") == DELETE_AFTER {
            let times = file_info::delete_after_times();
            let time = given.get("time").parse().ok();
            let Some((_, seconds)) = time.and_then(|ix: usize| times.get(ix)) else {
                return 1;
            };
            let mut set = 1;
            for row in chosen.iter().filter(|row| has_file(row)) {
                backend.set_delete_after(row.id, *seconds);
                set = 0;
            }
            return set;
        }
        // Checked here: the rules read what this thread last heard of the rows.
        let Some(command) = Command::from_id(given.get("command"))
            .filter(|c| GROUPS.iter().any(|group| group.contains(c)))
            .filter(|c| *c != Command::Properties && applies(&backend, *c, &chosen))
        else {
            return 1;
        };
        let text = text.to_string();
        // Off the window's thread: a move or the Trash can take a while.
        std::thread::spawn(move || {
            let went = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run(&backend, command, &chosen, &Given(&text))
            }))
            .unwrap_or_else(|_| Went::Refused("EDM could not do this.".to_string()));
            let went = match went {
                Went::Done(words) => format!("done\t{}", plain(&words)),
                Went::Refused(why) => format!("refused\t{}", plain(&why)),
                Went::Ask(lines) => format!("ask\n{}", lines.join("\n")),
            };
            let answer = format!("{id}\t{}\t{went}", command.id());
            edm_core::lock(&ANSWERS).push_back(answer);
        });
        0
    });
    result.unwrap_or(1)
}

/// Writes how the oldest item run went into `out` (up to `room` bytes) and returns the number of
/// bytes needed; 0 where there is nothing to say. Said once: an answer that fits is gone. Its
/// first line has the download, the command and `done` (with words for the status bar),
/// `refused` (with why) or `ask`, whose lines follow: `title`, `text`, `field` (name, label,
/// placeholder, value), `choice` (name, value, 1 for now), `tick` (words, 1 for on), `keep` and
/// `go` (the buttons), `careful` where `keep` is the default, and `rows`, sent back as they are.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_row_answer(out: *mut u8, room: usize) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let mut answers = edm_core::lock(&ANSWERS);
        let Some(answer) = answers.front() else {
            return 0;
        };
        let needed = hand_over(answer, out, room);
        if !out.is_null() && needed <= room as i64 {
            answers.pop_front();
        }
        needed
    });
    result.unwrap_or(0)
}
