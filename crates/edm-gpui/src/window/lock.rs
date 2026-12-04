// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! "Lock EDM" in the window (gaps row H19): with Options' switch on, a phone's EDM opens behind
//! the phone's own screen lock. The decision is `edm_desktop_base::phone::lock`; this carries it
//! out on each wake: the cover over the whole window (the downloads are not drawn under it),
//! the window kept out of the recent-apps picture, and the phone asked for its fingerprint,
//! face or PIN. A computer has no phone handed in, so nothing here ever closes on it.

use std::time::Instant;

use edm_desktop_base::i18n::t;
use edm_desktop_base::phone::lock::{self, Gate};
use gpui::{div, prelude::*, Context, Window};

use crate::widgets::native;
use crate::window::list::Downloads;
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

#[cfg(test)]
thread_local! {
    /// A test's phone: whether the window takes itself for one, and how often the phone was asked
    /// for its screen lock (which a computer cannot be).
    pub(crate) static TEST_PHONE: std::cell::Cell<(bool, u32)> =
        const { std::cell::Cell::new((false, 0)) };
}

/// Whether a phone is handed in.
fn on_a_phone() -> bool {
    #[cfg(test)]
    if TEST_PHONE.get().0 {
        return true;
    }
    edm_desktop_base::phone::is_phone()
}

/// The phone asked for its screen lock, or why it cannot be.
fn ask_the_phone() -> Result<(), String> {
    #[cfg(test)]
    if TEST_PHONE.get().0 {
        TEST_PHONE.set((true, TEST_PHONE.get().1 + 1));
        return Ok(());
    }
    edm_desktop_base::phone::ask_unlock()
}

impl Downloads {
    /// One wake of Lock EDM, on the window's thread: the setting, whether EDM is in front and
    /// the phone's answer (if it gave one) taken, and what the decision asks carried out.
    pub(crate) fn lock_tick(&mut self, cx: &mut Context<Self>) {
        let on = on_a_phone() && self.backend.settings().general.lock_edm;
        let front = edm_desktop_base::phone::in_front();
        self.lock_step(on, front, Instant::now(), cx);
    }

    /// [`Self::lock_tick`] with what it reads given.
    pub(crate) fn lock_step(
        &mut self,
        on: bool,
        front: bool,
        now: Instant,
        cx: &mut Context<Self>,
    ) {
        if let Some(ok) = lock::take_answer() {
            self.layout.lock.answer(ok);
            cx.notify();
        }
        let before = self.layout.lock.locked();
        let Gate {
            locked,
            secure,
            ask,
        } = self.layout.lock.step(on, front, now);
        if let Some(secure) = secure {
            edm_desktop_base::phone::secure(secure);
        }
        if ask {
            // A phone with no screen lock, or none to ask, leaves the list shown: there is
            // nothing to hold it behind.
            if let Err(why) = ask_the_phone() {
                edm_core::note!(warn, "EDM is not locked: {why}");
                self.layout.lock.unavailable();
            }
        }
        if before != locked || ask {
            cx.notify();
        }
    }

    /// Whether the cover is over the window now.
    pub(crate) fn locked(&self) -> bool {
        self.layout.lock.locked()
    }
}

/// The cover: the whole window, nothing under it read or clicked, "EDM is locked" and Unlock,
/// which asks the phone again where it was refused or cancelled.
pub(crate) fn cover(
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id("locked")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .bg(theme.background)
        .text_color(theme.text)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(native::ROW_GAP))
        .child(screen.label(t("EDM is locked")))
        .child(
            native::button("unlock", t("Unlock").into(), true, theme, screen).on_click(
                cx.listener(|view, _, _: &mut Window, cx| {
                    view.layout.lock.retry();
                    view.lock_tick(cx);
                }),
            ),
        )
}
