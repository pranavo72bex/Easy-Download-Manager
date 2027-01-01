// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Properties window's calls: what it shows of a download, and what it keeps, as the Rust
//! window's `dialogs/properties.rs`.

use std::sync::Mutex;

use edm_core::{Algorithm, Checksum, Entry, Id, State, TorrentPriority};
use edm_desktop_base::i18n::{name, t, tf};
use edm_desktop_base::{details, file_info, format, row_edits, rows};
use edm_shell::app::backend::Backend;
use edm_shell::app::files::{hash_later, sum_of, Sums};
use edm_shell::app::{names, places};
use edm_shell::settings::Settings;

use crate::{hand_over, plain};

/// How a Save went; told once.
#[derive(Default)]
enum Save {
    #[default]
    None,
    Working,
    Kept(String),
    Refused(String),
}

/// The download whose Properties are open.
#[derive(Default)]
struct Open {
    id: Option<Id>,
    sums: Sums,
    save: Save,
}

impl Open {
    fn of(id: Id) -> Self {
        Open {
            id: Some(id),
            ..Open::default()
        }
    }
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

const PRIORITIES: [TorrentPriority; 3] = [
    TorrentPriority::High,
    TorrentPriority::Normal,
    TorrentPriority::Low,
];

/// Begins afresh for `id`: a file hashed for an earlier opening may have changed since.
pub(crate) fn opened(id: Id) {
    *edm_core::lock(&OPEN) = Some(Open::of(id));
}

/// The kind a download is of, and where it is or will be saved.
fn placed(row: &Entry, settings: &Settings, named: &str) -> (String, String) {
    let mut categories = settings.categories();
    let kind = places::custom_of(row, &categories).unwrap_or_else(|| {
        name(&format::titled(&names::category_word(
            names::kind_of(row).unwrap_or(edm_core::Category::Other),
        )))
    });
    if !row.path.is_empty() {
        return (kind, row.path.clone());
    }
    let folder = row
        .save_dir
        .clone()
        .filter(|d| !d.trim().is_empty())
        .or_else(|| names::planned_folder(row, &settings.folders.download_dir, &mut categories));
    let to = folder
        .map(|f| std::path::Path::new(&f).join(named).display().to_string())
        .unwrap_or_default();
    (kind, to)
}

/// What Copy details copies, and of how many downloads.
pub(crate) fn details(backend: &Backend, rows: &[Entry]) -> Option<(String, usize)> {
    let settings = backend.settings();
    details::blocks_for(
        rows,
        settings.downloads.connections,
        &settings.folders.download_dir,
    )
}

fn editable(row: &Entry) -> bool {
    !matches!(row.state, State::Running | State::Completed) || rows::retrying(row.id).is_some()
}

/// The lines about a finished file's digest, and the one it is checked `against`.
fn digest(backend: &Backend, sums: &Sums, row: &Entry, against: &str, say: &mut Say) {
    hash_later(backend, sums, &row.path, Algorithm::Sha256);
    match sum_of(sums, Algorithm::Sha256) {
        None => say.toned("sha", "muted", t("Working it out…")),
        Some(Err(why)) => say.toned("sha", "warning", &why),
        Some(Ok(now)) => {
            say.toned("sha", "digest", &now);
            match row.kept_sha256.as_deref() {
                Some(kept) if now.eq_ignore_ascii_case(kept) => {
                    say.toned("since", "muted", t("Unchanged since it finished."));
                }
                Some(_) => say.toned(
                    "since",
                    "warning",
                    t("Changed since it finished: its SHA-256 then was another."),
                ),
                None => {}
            }
        }
    }
    let Some(given) = Checksum::parse(against) else {
        return;
    };
    hash_later(backend, sums, &row.path, given.algorithm);
    match sum_of(sums, given.algorithm) {
        None => say.toned("check", "muted", t("Working it out…")),
        Some(Ok(found)) if found.eq_ignore_ascii_case(&given.expected) => {
            say.toned("check", "good", t("It matches."));
        }
        Some(Ok(_)) => say.toned("check", "warning", t("It does not match.")),
        Some(Err(why)) => say.toned("check", "warning", &why),
    }
}

/// The lines said, each a name and its parts between tabs.
#[derive(Default)]
struct Say(String);

impl Say {
    fn line(&mut self, name: &str, value: &str) {
        self.0 += &format!("{name}\t{}\n", plain(value));
    }

    fn toned(&mut self, name: &str, tone: &str, value: &str) {
        self.0 += &format!("{name}\t{tone}\t{}\n", plain(value));
    }
}

/// Everything Properties shows of `row`.
fn told(backend: &Backend, row: &Entry, against: &str, sums: &Sums) -> Say {
    let settings = backend.settings();
    let mut say = Say::default();
    let named = names::name_it_will_get_after(
        &backend.snapshot().rows,
        row,
        &settings.folders.download_dir,
        &mut settings.categories(),
        None,
    );
    let (kind, to) = placed(row, &settings, &named);
    say.line("name", &named);
    say.line("status", &rows::status_of(row));
    if let Some(raw) = rows::failure_as_said(row) {
        say.line("raw", raw);
    }
    if let State::Failed(why) = &row.state {
        if let Some(step) = format::next_step(why) {
            say.line("next", t(step));
        }
        if let Some((_, count)) = details(backend, std::slice::from_ref(row)) {
            say.line(
                "copied",
                &edm_desktop_base::i18n::tn(
                    "Copied the details of {} download.||Copied the details of {} downloads.",
                    count as u64,
                    &[&count],
                ),
            );
        }
    }
    let size = rows::shown_size(row).map(format::bytes).unwrap_or_default();
    say.line("size", &size);
    say.line("kind", &kind);
    say.line(if row.path.is_empty() { "will" } else { "saved" }, &to);
    say.line("referrer", &row.referrer);

    let (address, login, password) = row_edits::split_login(&row.url);
    let (agent, headers) = row_edits::split_headers(&row.headers);
    for (name, value) in [
        ("address", &address),
        ("login", &login),
        ("password", &password),
        ("agent", &agent),
        ("headers", &headers),
        ("note", &row.description),
    ] {
        say.line(name, value);
    }
    if editable(row) {
        say.line("editable", "1");
    }
    if rows::needs_sign_in(row) {
        say.line("sign-in", "1");
    }
    if edm_core::is_plain_internet(&row.url) {
        say.line(
            "plain",
            t("Not encrypted: anyone on the way can read or change this download"),
        );
    }
    if !matches!(row.state, State::Failed(_) | State::Cancelled) {
        // None of the four times: shown as Never, as the Rust window's.
        let at = file_info::delete_after_times()
            .iter()
            .position(|(_, s)| *s == row.delete_after)
            .unwrap_or(0);
        say.line("delete", &at.to_string());
    }
    if !row.torrent_files.is_empty() {
        let can = !matches!(row.state, State::Running | State::Queued | State::Completed);
        let stop = matches!(row.state, State::Running | State::Queued);
        say.0 += &format!("files\t{}\t{}\n", u8::from(can), u8::from(stop));
    }
    for file in row.torrent_files.iter() {
        let priority = PRIORITIES
            .iter()
            .position(|p| *p == file.priority)
            .unwrap_or(1);
        say.0 += &format!(
            "file\t{}\t{priority}\t{} ({})\n",
            u8::from(file.wanted),
            plain(&file.name),
            format::bytes(file.size),
        );
    }
    if row.state == State::Completed && !rows::gone(row) {
        say.line("finished", "1");
        digest(backend, sums, row, against, &mut say);
    }
    say
}

pub(crate) fn text_of<'a>(text: *const u8, len: usize) -> Option<&'a str> {
    if text.is_null() || len == 0 {
        return Some("");
    }
    // SAFETY: the caller passes a readable buffer of `len` bytes, alive for the call.
    std::str::from_utf8(unsafe { std::slice::from_raw_parts(text, len) }).ok()
}

/// Writes what Properties shows of download `id` into `out` (up to `room` bytes), a line each,
/// and returns the number of bytes needed; 0 once the download is gone. `against` (length `len`)
/// is the digest typed to check the file with. How a Save went is said once: `kept` with the
/// words for the status bar, or `refused` with why.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_properties(
    id: u64,
    against: *const u8,
    len: usize,
    out: *mut u8,
    room: usize,
) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let Some(backend) = crate::backend() else {
            return 0;
        };
        let Some(row) = backend.row(id) else {
            return 0;
        };
        if edm_core::lock(&OPEN).as_ref().and_then(|o| o.id) != Some(id) {
            opened(id);
        }
        let sums = edm_core::lock(&OPEN)
            .as_ref()
            .map(|o| o.sums.clone())
            .unwrap_or_default();
        let mut say = told(&backend, &row, text_of(against, len).unwrap_or(""), &sums);
        let mut open = edm_core::lock(&OPEN);
        let save = open.as_mut().map(|o| &mut o.save);
        match save.as_deref() {
            Some(Save::Kept(words)) => say.line("kept", words),
            Some(Save::Refused(why)) => say.line("refused", why),
            _ => {}
        }
        if let Some(save) = save {
            if room >= say.0.len() && !matches!(save, Save::Working) {
                *save = Save::None;
            }
        }
        hand_over(&say.0, out, room)
    });
    result.unwrap_or(0)
}

/// Properties' Save for `row`: what `text` names is changed, a line each, the rest stays.
fn kept(backend: &Backend, row: &Entry, text: &str) -> Result<String, String> {
    let given = |name: &str| {
        text.lines()
            .find_map(|line| line.split_once('\t').filter(|(n, _)| *n == name))
            .map(|(_, value)| value)
    };
    let (address, login, password) = row_edits::split_login(&row.url);
    let (agent, headers) = row_edits::split_headers(&row.headers);
    let address = if ["address", "login", "password"]
        .iter()
        .all(|n| given(n).is_none())
    {
        row.url.clone()
    } else {
        row_edits::join_login(
            given("address").unwrap_or(&address),
            given("login").unwrap_or(&login),
            given("password").unwrap_or(&password),
        )
    };
    let files: Vec<bool> = given("wanted")
        .map(|v| v.split(',').map(|w| w == "1").collect())
        .unwrap_or_default();
    let priorities: Vec<TorrentPriority> = given("priorities")
        .map(|v| {
            v.split(',')
                .map(|p| {
                    let at = p.parse().unwrap_or(1);
                    PRIORITIES.get(at).copied().unwrap_or(PRIORITIES[1])
                })
                .collect()
        })
        .unwrap_or_default();
    if let Some((_, seconds)) = given("delete")
        .and_then(|v| v.parse::<usize>().ok())
        .and_then(|at| file_info::delete_after_times().get(at).copied())
    {
        backend.set_delete_after(row.id, seconds);
    }
    let retried = row_edits::keep_properties(
        backend,
        row,
        &row_edits::Edited {
            description: given("note").unwrap_or(&row.description),
            address: &address,
            files: &files,
            priorities: &priorities,
            agent: given("agent").unwrap_or(&agent),
            headers: given("headers").unwrap_or(&headers),
        },
    )?;
    Ok(if retried {
        tf("Trying {} again with the sign-in.", &[&names::name_of(row)])
    } else {
        String::new()
    })
}

/// Keeps what was changed in the Properties of download `id`: `text` (length `len`) has a line
/// for each changed answer, its name, a tab and its value (`address`, `login`, `password`,
/// `agent`, `headers`, `note`, `delete` as a place in the four times, a torrent's `wanted` and
/// `priorities` between commas). Returns 0 once under way, 1 for refused; `edm_window_properties`
/// says how it went, since a running download may first have to stop.
#[no_mangle]
pub extern "C" fn edm_window_keep_properties(id: u64, text: *const u8, len: usize) -> i32 {
    let result = std::panic::catch_unwind(|| {
        let (Some(backend), Some(text)) = (crate::backend(), text_of(text, len)) else {
            return 1;
        };
        let Some(row) = backend.row(id) else {
            return 1;
        };
        {
            let mut open = edm_core::lock(&OPEN);
            let open = open.get_or_insert_with(Open::default);
            if open.id != Some(id) {
                *open = Open::of(id);
            }
            if matches!(open.save, Save::Working) {
                return 1;
            }
            open.save = Save::Working;
        }
        let text = text.to_string();
        std::thread::spawn(move || {
            let went = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                kept(&backend, &row, &text)
            }));
            let went = match went {
                Ok(Ok(words)) => Save::Kept(words),
                Ok(Err(why)) => Save::Refused(why),
                Err(_) => Save::Refused("EDM could not save this.".to_string()),
            };
            if let Some(open) = edm_core::lock(&OPEN).as_mut().filter(|o| o.id == Some(id)) {
                open.save = went;
            }
        });
        0
    });
    result.unwrap_or(1)
}
