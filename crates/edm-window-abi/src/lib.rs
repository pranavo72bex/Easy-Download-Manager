// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! C ABI bridge for the Blood window.

#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

use std::panic;
use std::sync::Mutex;

use edm_core::Entry;
use edm_desktop_base::boot::{self, Claimed, Wake};
use edm_desktop_base::columns::{self, Column};
use edm_desktop_base::desktop::Desktop;
use edm_desktop_base::wakes::{self, Wakes};
use edm_desktop_base::{format, i18n, rows};
use edm_shell::app::backend::Platform;
use edm_shell::app::commands::{limited, Command};
use edm_shell::app::places;

mod frame;
mod hours;
mod properties;
mod rowmenu;
mod services;
mod words;
pub use frame::{edm_window_frame_read, edm_window_frame_stands};
pub use hours::{edm_window_hours_read, edm_window_hours_write};
pub use properties::{edm_window_keep_properties, edm_window_properties};
pub use rowmenu::{edm_window_row_answer, edm_window_row_menu, edm_window_row_run};
use services::Services;
#[doc(hidden)]
pub use services::NOTES_KEPT;
pub use words::edm_window_words;

struct State {
    _lock: std::fs::File,
    /// Kept while EDM runs: dropped, it ends every download.
    runtime: tokio::runtime::Runtime,
    backend: edm_shell::app::backend::Backend,
    wakes: Wakes,
    thread: Option<std::thread::JoinHandle<()>>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Opens EDM's window (headless loop) and returns 0 on success.
#[no_mangle]
pub extern "C" fn edm_window_open() -> i32 {
    let result = panic::catch_unwind(|| {
        let mut guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return 2,
        };
        if guard.is_some() {
            return 0;
        }
        let handed = edm_shell::shell::orders(&[]);
        let claimed = boot::claim(&handed);
        match claimed {
            Claimed::Running(lock) => {
                // Left set by an earlier close.
                edm_desktop_base::signals::SIGNALLED
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                let (wakes, woken) = wakes::pair();
                let wakes_for_wake = wakes.clone();
                let wake: std::sync::Arc<dyn Fn(Wake) + Send + Sync> =
                    std::sync::Arc::new(move |w: Wake| wakes_for_wake.send(w));
                let platform: std::sync::Arc<dyn Platform> =
                    std::sync::Arc::new(Desktop { window: Services });
                let booted = match boot::start(&[], &handed, platform, wake.clone()) {
                    Ok(b) => b,
                    Err(_) => return 2,
                };
                i18n::set(i18n::chosen(&booted.backend.settings().general.language));
                edm_desktop_base::mica::use_it(booted.backend.settings().general.mica);
                edm_desktop_base::signals::on_session_end(&booted.backend, {
                    let wake = std::sync::Arc::clone(&wake);
                    move || wake(Wake::Now)
                });
                let backend = booted.backend.clone();
                let woken_for_thread = woken;
                let thread = std::thread::spawn(move || {
                    edm_desktop_base::headless::run(backend, None, &woken_for_thread);
                });
                *guard = Some(State {
                    _lock: lock,
                    runtime: booted.runtime,
                    backend: booted.backend.clone(),
                    wakes,
                    thread: Some(thread),
                });
                0
            }
            Claimed::HandedOff => 1,
            Claimed::Refused(_) => 2,
        }
    });
    result.unwrap_or(2)
}

/// The engine, while the window is open.
fn backend() -> Option<edm_shell::app::backend::Backend> {
    STATE.lock().ok()?.as_ref().map(|st| st.backend.clone())
}

/// A row's kind where no built-in category knows it and a person's own takes it.
const IN_OWN_ONLY: u8 = 7;

/// `text` on one line and in one part: a tab or line break in it would split the row.
fn plain(text: &str) -> String {
    text.replace(char::is_control, " ")
}

/// The Status cell's words, as the Rust window's (`table/cells.rs`): a failure in two or
/// three words, and a running row's speed after its percent.
fn status_said(row: &Entry) -> String {
    let full = rows::status_of(row);
    match rows::short_failure(row) {
        Some(short) => short,
        None if row.state == edm_core::State::Running
            && row.progress.speed > 1.0
            && full.ends_with('%') =>
        {
            format!("{full} · {}", format::rate(row.progress.speed))
        }
        None => full,
    }
}

/// The Time left cell's words, as the Rust window's (`window/table.rs`).
fn time_said(row: &Entry) -> String {
    match row.progress.eta {
        _ if row.state != edm_core::State::Running => String::new(),
        Some(eta) => format::span(eta),
        None if row.progress.total.is_some() => i18n::t("Calculating…").to_string(),
        None => String::new(),
    }
}

/// How far each range of a running download is, of 1000, in the file's order: "1000,250,0".
fn slices_said(mut ranges: Vec<edm_core::Connection>) -> String {
    ranges.sort_by_key(|c| c.start);
    let share = |c: &edm_core::Connection| {
        let span = c.end.saturating_sub(c.start).saturating_add(1);
        (c.done as f64 * 1000.0 / span as f64).min(1000.0) as u32
    };
    let shares: Vec<String> = ranges.iter().map(|c| share(c).to_string()).collect();
    shares.join(",")
}

/// Copies `text` into `out` where its `room` holds it; the bytes it needs either way.
fn hand_over(text: &str, out: *mut u8, room: usize) -> i64 {
    if room >= text.len() && !out.is_null() {
        // SAFETY: the caller provides a writable buffer of at least `room` bytes.
        unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), out, text.len()) };
    }
    text.len() as i64
}

/// Writes one line per download into `out` (up to `room` bytes), in the order the list shows
/// them, and returns the number of bytes needed; -1 once EDM was asked to end. A line's parts,
/// between tabs: id, state (0 queued, 1 running, 2 paused, 3 complete, 4 failed, 5 cancelled),
/// name, size, status, time left, done of 1000, kind (`Category`'s order; 7 where only a
/// person's own category knows it), its ranges' shares, its queue, the person's own category
/// it is in (empty for none), whether it is a torrent (1).
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_rows(out: *mut u8, room: usize) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return 0,
        };
        let st = match guard.as_ref() {
            Some(s) => s,
            None => return 0,
        };
        if edm_desktop_base::signals::SIGNALLED.load(std::sync::atomic::Ordering::SeqCst)
            || st.thread.as_ref().is_none_or(|t| t.is_finished())
        {
            return -1;
        }
        let backend = st.backend.clone();
        let runtime = st.runtime.handle().clone();
        drop(guard);

        let snap = backend.snapshot();
        rows::set_retrying(snap.retrying.clone());
        rows::set_swarms(snap.swarms.clone());
        rows::set_limit_holds(snap.allowance_spent);
        rows::set_hold_times(backend.allowance_spent(), &backend.settings().schedule);
        rows::set_held_by(backend.held_by());

        let settings = backend.settings();
        let categories = settings.categories();
        let mut shown: Vec<&Entry> = snap.rows.iter().map(|row| &**row).collect();
        match columns::kept_sort(&settings) {
            Some((column, up)) => shown.sort_by(|a, b| {
                let order = columns::compare(column, a, b);
                if up {
                    order
                } else {
                    order.reverse()
                }
            }),
            // Unsorted, the newest download is on top.
            None => shown.reverse(),
        }
        let mut lines: Vec<String> = Vec::new();
        for row in shown {
            let state_num = match row.state {
                edm_core::State::Queued => 0,
                edm_core::State::Running => 1,
                edm_core::State::Paused => 2,
                edm_core::State::Completed => 3,
                edm_core::State::Failed(_) => 4,
                edm_core::State::Cancelled => 5,
            };
            let name = rows::name_of(row);
            let size = match rows::size_of(row) {
                size if size.is_empty() => "—".to_string(),
                size => size,
            };
            let done = row
                .progress
                .fraction()
                .map_or(0, |f| (f * 1000.0).min(1000.0) as u32);
            let own = places::custom_of(row, &categories).unwrap_or_default();
            let kind = match edm_core::by_name(&name).or(row.category) {
                Some(kind) => kind as u8,
                None if own.is_empty() => edm_core::Category::Other as u8,
                None => IN_OWN_ONLY,
            };
            let slices = if row.state == edm_core::State::Running {
                slices_said(runtime.block_on(backend.queue.connections(row.id)))
            } else {
                String::new()
            };
            lines.push(format!(
                "{}\t{state_num}\t{}\t{size}\t{}\t{}\t{done}\t{kind}\t{slices}\t{}\t{}\t{}",
                row.id,
                plain(&name),
                plain(&status_said(row)),
                time_said(row),
                plain(&row.queue),
                plain(own.trim()),
                u8::from(edm_core::is_torrent(&row.url)),
            ));
        }
        hand_over(&lines.join("\n"), out, room)
    });
    result.unwrap_or(0)
}

/// Writes the side panel's places that are a person's own into `out` (up to `room` bytes), a
/// line each, and returns the number of bytes needed: `category` or `queue`, a tab, its name.
/// The main and the recheck queue are always there and are not said.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_places(out: *mut u8, room: usize) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let Some(backend) = backend() else {
            return 0;
        };
        let settings = backend.settings();
        let categories = settings
            .custom_categories
            .iter()
            .map(|own| own.name.trim())
            .filter(|name| !name.is_empty())
            .map(|name| format!("category\t{}", plain(name)));
        let queues = own_queues(&backend)
            .into_iter()
            .map(|name| format!("queue\t{}", plain(&name)));
        let lines: Vec<String> = categories.chain(queues).collect();
        hand_over(&lines.join("\n"), out, room)
    });
    result.unwrap_or(0)
}

/// Writes the link on the clipboard into `out` (`room` bytes) and returns the number of bytes
/// needed: 0 where the clipboard does not start with one. What else it holds is not handed over.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_clipboard_link(out: *mut u8, room: usize) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let text = backend().and_then(|backend| backend.platform.clipboard());
        match text.and_then(|text| edm_shell::app::links::looks_downloadable(&text)) {
            Some(link) => hand_over(&plain(&link), out, room),
            None => 0,
        }
    });
    result.unwrap_or(0)
}

/// The queues a person made, in the order the list first names them.
fn own_queues(backend: &edm_shell::app::backend::Backend) -> Vec<String> {
    let snap = backend.snapshot();
    let mut names = edm_core::queue_names(snap.rows.iter().map(|row| &**row));
    names.retain(|name| name != edm_core::MAIN_QUEUE && name != edm_core::RECHECK_QUEUE);
    names
}

/// Starts (`start` 1) or stops (0) a person's own queue by its name, `text` (length `len`), as
/// `edm_window_places` wrote it. Returns 0 for done, 1 where no such queue is there.
#[no_mangle]
pub extern "C" fn edm_window_queue_run(text: *const u8, len: usize, start: u32) -> i32 {
    let result = panic::catch_unwind(|| {
        let (Some(backend), Some(given)) = (backend(), properties::text_of(text, len)) else {
            return 1;
        };
        let Some(queue) = own_queues(&backend)
            .into_iter()
            .find(|name| plain(name) == given)
        else {
            return 1;
        };
        if start == 1 {
            backend.start_queue(&queue);
        } else {
            backend.stop_queue(&queue);
        }
        0
    });
    result.unwrap_or(1)
}

/// Writes the status bar's words into `out` (up to `room` bytes) and returns the number of
/// bytes needed, between tabs: how the downloads go, the free space, connections, theme,
/// whether the side panel is open (1), its width, the speed limit in KB/s, whether the
/// connections are chosen by themselves (1), the panel's shut groups, a bit each, what a
/// double click on a finished download does (`open`, `folder` or `properties`), the column the
/// list is sorted by (its place in `Column::ALL`, empty for none) and whether it goes up (1),
/// whether the system is dark (1), and the code of the language in force.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_status(out: *mut u8, room: usize) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let backend = match STATE.lock() {
            Ok(guard) => match guard.as_ref() {
                Some(st) => st.backend.clone(),
                None => return 0,
            },
            Err(_) => return 0,
        };
        let settings = backend.settings();
        let free = edm_core::free_space(&settings.folders.download_dir)
            .map(format::bytes)
            .unwrap_or_default();
        let shut = GROUPS
            .iter()
            .enumerate()
            .filter(|(_, group)| is_shut(&settings.shut_groups, group))
            .fold(0, |bits, (i, _)| bits | 1 << i);
        let sort = columns::kept_sort(&settings);
        let sorted_by = sort
            .and_then(|(column, _)| Column::ALL.iter().position(|it| *it == column))
            .map(|at| at.to_string())
            .unwrap_or_default();
        let text = format!(
            "{}\t{free}\t{}\t{}\t{}\t{}\t{}\t{}\t{shut}\t{}\t{sorted_by}\t{}\t{}\t{}",
            going_said(&edm_shell::app::rules::tally(&backend.snapshot().rows)),
            settings.downloads.connections,
            plain(&settings.general.theme),
            u8::from(settings.show_categories),
            settings.sidebar_width.round(),
            settings.advanced.speed_limit,
            u8::from(settings.downloads.slices_auto),
            plain(&settings.general.double_click),
            u8::from(sort.is_some_and(|(_, up)| up)),
            u8::from(edm_desktop_base::system_theme::prefers_dark().unwrap_or(false)),
            i18n::code(),
        );
        hand_over(&text, out, room)
    });
    result.unwrap_or(0)
}

/// "1 downloading at 1.4 MB/s · 2 queued", as the Rust window's status bar.
fn going_said(tally: &edm_shell::app::rules::Tally) -> String {
    let finishing = tally.finishing as u64;
    let mut said = if tally.running > 0 {
        i18n::tn(
            "{} downloading at {}||{} downloading at {}",
            tally.running as u64,
            &[&tally.running, &format::rate(tally.rate)],
        )
    } else if finishing > 0 {
        i18n::tn("{} finishing||{} finishing", finishing, &[&finishing])
    } else {
        i18n::t("Nothing downloading").to_string()
    };
    if tally.running > 0 && finishing > 0 {
        said.push(' ');
        said += &i18n::tn("· {} finishing||· {} finishing", finishing, &[&finishing]);
    }
    if tally.later > 0 {
        said.push(' ');
        said += &i18n::tn(
            "· {} queued||· {} queued",
            tally.later as u64,
            &[&tally.later],
        );
    }
    said
}

/// Adds the downloads named by `text` (length `len`). Returns 0 for done,
/// 1 for refused.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_add(text: *const u8, len: usize) -> i32 {
    let result = std::panic::catch_unwind(|| {
        if text.is_null() {
            return 1;
        }
        // SAFETY: caller passes a readable buffer of `len` bytes.
        let bytes = unsafe { std::slice::from_raw_parts(text, len) };
        let Ok(s) = std::str::from_utf8(bytes) else {
            return 1;
        };
        let guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return 1,
        };
        let st = match guard.as_ref() {
            Some(s) => s,
            None => return 1,
        };
        let backend = st.backend.clone();
        drop(guard);
        match backend.add(s) {
            Ok(_) => 0,
            Err(_) => 1,
        }
    });
    result.unwrap_or(1)
}

/// Acts on download `id`: 1 pause, 2 resume, 3 retry, 4 start outside
/// schedule, 5 remove, 6 open the file, 7 its Properties open, 8 show it in its folder, 9 copy
/// its details. Returns 0 for done, 1 for refused.
#[no_mangle]
pub extern "C" fn edm_window_act(id: u64, what: u32) -> i32 {
    let result = std::panic::catch_unwind(|| {
        let guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return 1,
        };
        let st = match guard.as_ref() {
            Some(s) => s,
            None => return 1,
        };
        let backend = st.backend.clone();
        drop(guard);
        if backend.row(id).is_none() {
            return 1;
        }
        match what {
            1 => {
                backend.pause(id);
                0
            }
            2 => {
                backend.resume(id);
                0
            }
            3 => {
                backend.retry(id);
                0
            }
            4 => {
                if backend.start_outside_schedule(id) {
                    0
                } else {
                    1
                }
            }
            5 => {
                backend.remove(id);
                0
            }
            6 => match backend.row(id) {
                Some(row)
                    if !row.path.is_empty() && edm_shell::shell::open_file(&row.path).is_ok() =>
                {
                    0
                }
                _ => 1,
            },
            7 => {
                properties::opened(id);
                0
            }
            8 => match backend.row(id) {
                Some(row)
                    if !row.path.is_empty()
                        && edm_shell::shell::reveal_in_folder(&row.path).is_ok() =>
                {
                    0
                }
                _ => 1,
            },
            9 => match backend
                .row(id)
                .and_then(|row| properties::details(&backend, &[row]))
            {
                Some((text, _)) if services::copy(&text) => 0,
                _ => 1,
            },
            _ => 1,
        }
    });
    result.unwrap_or(1)
}

/// The side panel's groups that shut, each with the names it is kept under (the first is
/// written), as the Rust window's `sidebar/width.rs`.
const GROUPS: [&[&str]; 2] = [&["Categories", "All downloads"], &["Queues"]];

fn is_shut(shut: &[String], group: &[&str]) -> bool {
    shut.iter()
        .any(|kept| group.iter().any(|name| kept.eq_ignore_ascii_case(name)))
}

/// Reads the current settings as `name\tvalue` lines; each line has a setting name and its value.
/// Returns the number of bytes needed, 0 once EDM was asked to end.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_settings_read(out: *mut u8, room: usize) -> i64 {
    let result = std::panic::catch_unwind(|| {
        let backend = match crate::backend() {
            Some(b) => b,
            None => return 0,
        };
        let s = backend.settings();
        let on = |on: bool| if on { "1" } else { "0" };
        let text: String = [
            ("menu_bar", on(s.general.menu_bar)),
            ("start_on_login", on(s.general.start_on_login)),
            ("theme", &s.general.theme),
            ("double_click", &s.general.double_click),
            ("on_close", &s.general.on_close),
            ("duplicate", &s.duplicate_choice),
            ("click_n_load", on(s.browser.click_n_load)),
            ("from_phone", on(s.browser.from_phone)),
            ("catch_enabled", on(s.browser.catch.enabled)),
            ("video_panel", on(s.browser.catch.video_panel)),
            ("sign_in_everywhere", on(s.browser.catch.sign_in_everywhere)),
            ("categorize", on(s.folders.categorize)),
        ]
        .iter()
        .map(|(name, value)| format!("{name}\t{}\n", plain(value)))
        .collect();
        hand_over(&text, out, room)
    });
    result.unwrap_or(0)
}

/// Applies settings from `name\tvalue` lines. `text` (length `len`) has one line per setting.
/// Returns 0 for done, 1 for refused.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_settings_write(text: *const u8, len: usize) -> i32 {
    let result = std::panic::catch_unwind(|| {
        if text.is_null() {
            return 1;
        }
        // SAFETY: caller passes a readable buffer of `len` bytes.
        let bytes = unsafe { std::slice::from_raw_parts(text, len) };
        let Ok(s) = std::str::from_utf8(bytes) else {
            return 1;
        };
        let Some(backend) = crate::backend() else {
            return 1;
        };
        let mut wanted = backend.settings();
        // Parse lines: name\tvalue\n
        for line in s.lines() {
            if let Some((name, value)) = line.split_once('\t') {
                match name {
                    "menu_bar" => {
                        wanted.general.menu_bar = value == "1";
                    }
                    "start_on_login" => {
                        wanted.general.start_on_login = value == "1";
                    }
                    "theme" => {
                        wanted.general.theme = value.into();
                    }
                    "language" if i18n::LANGUAGES.iter().any(|(code, _)| *code == value) => {
                        wanted.general.language = value.into();
                    }
                    "double_click" => {
                        wanted.general.double_click = value.into();
                    }
                    "on_close" => {
                        wanted.general.on_close = value.into();
                    }
                    "duplicate" => {
                        wanted.duplicate_choice = value.into();
                    }
                    "click_n_load" => {
                        wanted.browser.click_n_load = value == "1";
                    }
                    "from_phone" => {
                        wanted.browser.from_phone = value == "1";
                        if !wanted.browser.from_phone {
                            wanted.browser.phone_key.clear();
                        } else if wanted.browser.phone_key.is_empty() {
                            wanted.browser.phone_key = edm_shell::from_phone::new_key();
                        }
                    }
                    "catch_enabled" => {
                        wanted.browser.catch.enabled = value == "1";
                    }
                    "video_panel" => {
                        wanted.browser.catch.video_panel = value == "1";
                    }
                    "sign_in_everywhere" => {
                        wanted.browser.catch.sign_in_everywhere = value == "1";
                    }
                    "categorize" => {
                        wanted.folders.categorize = value == "1";
                    }
                    _ => {}
                }
            }
        }
        let (result, _) = backend.set_settings_from(wanted, false);
        if result.is_ok() {
            i18n::set(i18n::chosen(&backend.settings().general.language));
            0
        } else {
            1
        }
    });
    result.unwrap_or(1)
}

/// Runs a command of the window's own: 1 stop all, 2 start and 3 stop a queue (`value` 1 is the
/// recheck queue, else the main one), 4 open the side panel (1) or shut it (0), 5 its width,
/// 6 shut or open its group `value`, 7 connections (0 is Auto), 8 the speed limiter (0 on or
/// off, 1 low, 2 medium, 3 high, 4 full speed), 9 a press on the header of the column `value`
/// (its place in `Column::ALL`). Returns 0 for done, 1 for refused.
#[no_mangle]
pub extern "C" fn edm_window_run(what: u32, value: u32) -> i32 {
    let result = panic::catch_unwind(|| {
        let backend = match STATE.lock() {
            Ok(guard) => match guard.as_ref() {
                Some(st) => st.backend.clone(),
                None => return 1,
            },
            Err(_) => return 1,
        };
        let queue = if value == 1 {
            edm_core::RECHECK_QUEUE
        } else {
            edm_core::MAIN_QUEUE
        };
        let mut settings = backend.settings();
        match what {
            1 => {
                backend.pause_all();
                return 0;
            }
            2 => {
                backend.start_queue(queue);
                return 0;
            }
            3 => {
                backend.stop_queue(queue);
                return 0;
            }
            4 => {
                backend.keep_look(|look| look.show_categories = value == 1);
                return 0;
            }
            5 => {
                let wide = edm_shell::settings::SIDEBAR_WIDTH.held(value as f32);
                backend.keep_look(|look| look.sidebar_width = wide);
                return 0;
            }
            6 => {
                let Some(group) = GROUPS.get(value as usize) else {
                    return 1;
                };
                backend.keep_look(|look| {
                    if is_shut(&look.shut_groups, group) {
                        look.shut_groups
                            .retain(|kept| !is_shut(std::slice::from_ref(kept), group));
                    } else {
                        look.shut_groups.push(group[0].to_string());
                    }
                });
                return 0;
            }
            7 => {
                settings.downloads.slices_auto = value == 0;
                if value > 0 {
                    settings.downloads.connections = value as usize;
                }
            }
            8 => {
                let command = match value {
                    0 => Command::SpeedLimiterToggle,
                    1 => Command::SpeedLow,
                    2 => Command::SpeedMedium,
                    3 => Command::SpeedHigh,
                    4 => Command::SpeedUnlimited,
                    _ => return 1,
                };
                let mut last = settings.last_speed_limit;
                match limited(command, &settings, &mut last) {
                    Some(wanted) => settings = wanted,
                    None => return 1,
                }
            }
            9 => {
                let Some(column) = Column::ALL.get(value as usize) else {
                    return 1;
                };
                backend.keep_look(|look| {
                    let next = columns::next_sort(columns::kept_sort(look), *column);
                    columns::keep_sort(look, next);
                });
                return 0;
            }
            _ => return 1,
        }
        i32::from(backend.set_settings(settings).is_err())
    });
    result.unwrap_or(1)
}

/// Closes EDM's window.
#[no_mangle]
pub extern "C" fn edm_window_close() {
    let _ = panic::catch_unwind(|| {
        let mut guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        if let Some(mut st) = guard.take() {
            frame::keep();
            edm_desktop_base::signals::SIGNALLED.store(true, std::sync::atomic::Ordering::SeqCst);
            st.wakes.send(Wake::Now);
            if let Some(h) = st.thread.take() {
                let _ = h.join();
            }
        }
    });
}
