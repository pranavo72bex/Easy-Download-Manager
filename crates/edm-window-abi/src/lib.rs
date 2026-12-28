// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! C ABI bridge for the Blood window.

#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

use std::panic;
use std::sync::Mutex;

use edm_desktop_base::boot::{self, Claimed, Wake};
use edm_desktop_base::desktop::Desktop;
use edm_desktop_base::wakes::{self, Wakes};
use edm_shell::app::backend::Platform;

mod services;
use services::Services;

struct State {
    _lock: std::fs::File,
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
                edm_desktop_base::i18n::set(edm_desktop_base::i18n::chosen(
                    &booted.backend.settings().general.language,
                ));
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

/// Writes one line per download into `out` (up to `room` bytes) and returns
/// the number of bytes needed.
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
        let backend = st.backend.clone();
        drop(guard);

        let snap = backend.snapshot();
        edm_desktop_base::rows::set_retrying(snap.retrying.clone());
        edm_desktop_base::rows::set_swarms(snap.swarms.clone());
        edm_desktop_base::rows::set_limit_holds(snap.allowance_spent);
        edm_desktop_base::rows::set_hold_times(
            backend.allowance_spent(),
            &backend.settings().schedule,
        );
        edm_desktop_base::rows::set_held_by(backend.held_by());

        let mut lines: Vec<String> = Vec::new();
        for row in &snap.rows {
            let state_num = match row.state {
                edm_core::State::Queued => 0,
                edm_core::State::Running => 1,
                edm_core::State::Paused => 2,
                edm_core::State::Completed => 3,
                edm_core::State::Failed(_) => 4,
                edm_core::State::Cancelled => 5,
            };
            let name_raw = edm_desktop_base::rows::name_of(row);
            let name: String = name_raw
                .chars()
                .map(|c| if c.is_control() { ' ' } else { c })
                .collect();
            let size = edm_desktop_base::rows::size_of(row);
            let going = edm_desktop_base::rows::going_into(row);
            let time_left = row
                .progress
                .eta
                .map(edm_desktop_base::format::span)
                .unwrap_or_default();
            let done = row
                .progress
                .fraction()
                .map(|f| (f * 1000.0).min(1000.0) as u32)
                .unwrap_or(0);
            lines.push(format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                row.id, state_num, name, size, going, time_left, done
            ));
        }
        let text = lines.join("\n");
        let bytes = text.as_bytes();
        let needed = bytes.len();
        if room >= needed && !out.is_null() {
            // SAFETY: caller provides writable buffer of at least `room` bytes.
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, needed) };
        }
        needed as i64
    });
    result.unwrap_or(0)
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
/// schedule, 5 remove, 6 open the file. Returns 0 for done, 1 for refused.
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
            _ => 1,
        }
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
            edm_desktop_base::signals::SIGNALLED.store(true, std::sync::atomic::Ordering::SeqCst);
            st.wakes.send(Wake::Now);
            if let Some(h) = st.thread.take() {
                let _ = h.join();
            }
        }
    });
}
