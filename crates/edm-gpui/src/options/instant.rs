// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! On a phone, Options in force as it changes; and the guide's page for each of
//! Options' pages.

use edm_desktop_base::options::{self, Tab};
use gpui::Context;

use super::Options;

impl Options {
    /// On a phone, what the draft says put in force now, where it passes OK's checks and
    /// differs from what was last put in force; a change that does not pass yet (a number half
    /// typed, a proxy with no address) waits, and Done says why.
    pub(crate) fn apply_now(&mut self, cx: &mut Context<Self>) {
        if !self.instant || self.done {
            return;
        }
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let now = view.read(cx).backend.settings();
        let Ok(wanted) = options::ok(&self.opened, &self.draft, &self.typed, &now) else {
            return;
        };
        let text = serde_json::to_string(&wanted).ok();
        // The first look is of the settings as Options opened, in force already: kept as
        // what is in force, nothing put in force again.
        let first = self.applied.is_none();
        if text == self.applied {
            self.told_from(&now);
            return;
        }
        self.applied = text;
        if first {
            return;
        }
        match view.update(cx, |view, cx| view.apply_settings(wanted, cx)) {
            Ok(()) => {
                self.says = None;
                let kept = view.read(cx).backend.settings();
                self.told_from(&kept);
            }
            Err(e) => self.says = Some(e.into()),
        }
    }

    /// The draft as what the next change is told from, `kept` being in force: one turned back is
    /// a change too. Not where some were refused (a script driving the window): OK asks for
    /// those again.
    fn told_from(&mut self, kept: &edm_shell::Settings) {
        if serde_json::to_string(kept).ok() == self.applied {
            self.opened = options::as_typed(&self.draft, &self.typed);
        }
    }
}

/// The guide's page for Options' page `tab`.
pub(crate) fn help_page(tab: Tab) -> &'static str {
    match tab {
        Tab::General => "options-general",
        Tab::FileTypes => "options-browser",
        Tab::SaveTo => "options-folders",
        Tab::Downloads => "options-downloads",
        Tab::Advanced => "options-advanced",
        _ => "options",
    }
}
