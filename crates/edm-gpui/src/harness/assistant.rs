// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The harness's own control port.

use super::*;

impl Harness {
    /// The control port opened on the loopback over this window with `token`, as `--control`
    /// opens it (`port::open`), and its number: what the window answers is answered as the
    /// harness steps it, the list and pause, resume and cancel by id on the port's own thread.
    pub(crate) fn open_port(&mut self, token: &str) -> u16 {
        let backend = self.view(|view| view.backend.clone());
        edm_desktop_base::control::listen_reading(
            0,
            token.into(),
            self.asks.clone(),
            || {},
            Some(crate::port::reads(backend)),
        )
        .unwrap()
    }

    /// Where the window's requests come in, for a real control port opened over it
    /// (`edm_desktop_base::control::listen`).
    pub(crate) fn requests(&self) -> mpsc::Sender<edm_desktop_base::control::Request> {
        self.asks.clone()
    }
}
