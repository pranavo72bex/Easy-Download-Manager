// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! When the small progress window opens, which download it shows, and when it goes.

use edm_core::{Entry, Id, State};
use gpui::Context;

use super::Downloads;

impl Downloads {
    /// The download the small progress window shows, while it is still to be fetched.
    pub(crate) fn compact_row(&self) -> Option<&Entry> {
        self.to_fetch(self.windows.compact_id?)
    }

    /// Download `id`, while it is still to be fetched.
    fn to_fetch(&self, id: Id) -> Option<&Entry> {
        // One between two tries is queued, and not among the busy rows.
        self.known
            .busy
            .get(&id)
            .or_else(|| self.rows.iter().find(|r| r.id == id))
            .map(|r| &**r)
            .filter(|r| !r.state.settled())
    }

    /// Where Options asks for it, the small progress window opened for a download that has just
    /// begun, moved on to another when its own is over, and closed after the last.
    pub(crate) fn follow_compact(&mut self, cx: &mut Context<Self>) {
        let open = cx.windows();
        self.windows.compact_window = self.windows.compact_window.filter(|w| open.contains(w));
        if crate::platform::ON_A_PHONE || !self.known.drawn.general.compact_progress {
            self.windows.compact_told.clear();
            self.close_compact(cx);
            return;
        }
        let running: Vec<Id> = self.running_rows().iter().map(|r| r.id).collect();
        // Forgotten once it is over, so the same one started again opens it again.
        let mut told = std::mem::take(&mut self.windows.compact_told);
        told.retain(|id| self.to_fetch(*id).is_some());
        let began = running.iter().copied().rfind(|id| !told.contains(id));
        told.extend(&running);
        self.windows.compact_told = told;
        if self.windows.compact_window.is_none() {
            if let Some(id) = began {
                self.show_compact(id, cx);
            }
        } else if self.compact_row().is_none()
            || (self.windows.compact_in_line && !running.is_empty())
        {
            // Between two downloads none runs for a moment: the one in line is next.
            self.windows.compact_in_line = running.is_empty();
            let shown = self.windows.compact_id.filter(|id| running.contains(id));
            self.windows.compact_id = shown.or(running.first().copied()).or_else(|| {
                let next = self.rows.iter().find(|r| r.state == State::Queued);
                next.map(|r| r.id)
            });
            if self.windows.compact_id.is_none() {
                self.close_compact(cx);
            }
        }
        // A stalled download changes nothing, and its speed line still has to fall.
        if self.windows.compact_window.is_some() && !running.is_empty() {
            cx.notify();
        }
    }

    /// The small progress window on download `id`, where Options has it on.
    pub(crate) fn show_compact(&mut self, id: Id, cx: &mut Context<Self>) {
        self.open_compact(id, false, cx);
    }

    /// Tray clicks may bring EDM forward; automatic progress windows may not.
    #[cfg(not(target_os = "android"))]
    pub(crate) fn raise_compact(&mut self, id: Id, cx: &mut Context<Self>) {
        self.open_compact(id, true, cx);
    }

    fn open_compact(&mut self, id: Id, activate: bool, cx: &mut Context<Self>) {
        if crate::platform::ON_A_PHONE || !self.known.drawn.general.compact_progress {
            return;
        }
        self.windows.compact_id = Some(id);
        self.windows.compact_in_line = false;
        cx.notify();
        let me = cx.entity().downgrade();
        let open = self.windows.compact_window;
        cx.defer(move |cx| {
            if activate {
                cx.activate(true);
            }
            let raised = open.is_some_and(|w| {
                w.update(cx, |_, window, _| window.activate_window())
                    .is_ok()
            });
            if !raised {
                crate::dialogs::compact::open(me.clone(), cx, move |handle, cx| {
                    let _ = me.update(cx, |view, _| view.windows.compact_window = Some(handle));
                    if activate {
                        let _ = handle.update(cx, |_, window, _| window.activate_window());
                    }
                });
            }
        });
    }

    /// The running download after the one shown, the first after the last.
    pub(crate) fn next_compact(&mut self, cx: &mut Context<Self>) {
        let running = self.running_rows();
        let next = running
            .iter()
            .find(|r| Some(r.id) > self.windows.compact_id)
            .or(running.first());
        if let Some(row) = next {
            self.windows.compact_id = Some(row.id);
            self.windows.compact_in_line = false;
            cx.notify();
        }
    }

    fn close_compact(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.windows.compact_window.take() {
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, _| window.remove_window());
            });
        }
    }
}
