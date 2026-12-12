// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The control port: the same server (`edm_desktop_base::control`), its
//! requests handed to the window's thread through the window's own wake-up,
//! and answered there (`list::Downloads`); `queue.list` and
//! `downloads.pause`, `.resume` and `.cancel` by id, which need only the
//! queue, answered on the port's own thread.

use std::sync::{mpsc, Arc, Mutex};

use edm_desktop_base::boot::Wake;
use edm_desktop_base::control::{Reads, Request};
use edm_shell::app::backend::Backend;

use crate::error::Error;

/// How many times the main window has been drawn (`Downloads::render`).
pub static FRAMES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Opens the port (`0`: one the system picks) and writes where it is for
/// clients; the requests, or why it could not open. `wake` is called as
/// each request arrives that the window is to answer.
pub fn open(
    port: u16,
    wake: std::sync::Arc<dyn Fn(Wake) + Send + Sync>,
    backend: Backend,
) -> Result<mpsc::Receiver<Request>, Error> {
    let home = edm_shell::settings::home();
    let token = edm_desktop_base::control::fresh_token(&home).map_err(|e| e.to_string())?;
    let (to_window, requests) = mpsc::channel();
    let port = edm_desktop_base::control::listen_reading(
        port,
        token,
        to_window,
        move || wake(Wake::Now),
        Some(reads(backend)),
    )
    .map_err(|e| e.to_string())?;
    edm_desktop_base::control::write_port(&home, port).map_err(|e| e.to_string())?;
    Ok(requests)
}

/// `queue.list` answered from the queue as it stands, on the port's own
/// thread: a script asking ten times a second for the list woke the window
/// for each and drew it, and waited behind whatever it was drawing (gaps row
/// 176). Answered as the window answers it: each finished row by its file's size on
/// disk (`SavedSizes`, as the window's read gives it).
pub(crate) fn reads(backend: Backend) -> Reads {
    let saved = Mutex::new(edm_shell::app::snapshot::SavedSizes::default());
    Arc::new(move |method, params| {
        // How many times the main window has been drawn: what a test of
        // "a wake that changed nothing draws nothing" counts, asked here so
        // the asking draws nothing either.
        // In a debug build, what those draws waited for, copied and asked
        // of the disk (`costs`, gaps row 180); a release build counts none.
        if method == "ui.frames" {
            return Some(Ok(serde_json::json!({
                "frames": FRAMES.load(std::sync::atomic::Ordering::Relaxed),
                "drawing": edm_shell::app::costs::so_far(),
            })));
        }
        // The next panel answered with a path (`services::choose_ahead`),
        // here so that a panel already being opened is not waited for.
        if method == "ui.choose" {
            return Some(
                match params.get("path").and_then(serde_json::Value::as_str) {
                    Some(path) if !path.is_empty() => {
                        crate::platform::services::choose_ahead(path.into());
                        Ok(serde_json::json!({ "chosen": path }))
                    }
                    _ => Err("give `path`: what the next panel is answered with".into()),
                },
            );
        }
        // The list, and pausing, resuming or cancelling downloads by id: from the queue alone
        // (`control_api::answer`), with no wake of the window, which reads what changed in the
        // queue as it does for any change.
        if !matches!(
            method,
            "queue.list" | "downloads.pause" | "downloads.resume" | "downloads.cancel"
        ) {
            return None;
        }
        let mut rows = backend.list_shared();
        edm_core::lock(&saved).apply(&mut rows);
        edm_shell::app::control_api::answer(&backend, &rows, method, params)
    })
}
