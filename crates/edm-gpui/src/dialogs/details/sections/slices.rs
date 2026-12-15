// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Download details' Slices (gaps row D22).

use super::*;

impl Details {
    /// Slices for this download alone (gaps row D22): Options' choice, or 2, 8, 16 or 32.
    pub(in crate::dialogs::details) fn slices_row(&self, look: &Look) -> gpui::Div {
        let words = |n: u64| -> SharedString {
            match n {
                0 => t("Auto").into(),
                n => n.to_string().into(),
            }
        };
        let choices = crate::dialogs::details::SLICES
            .iter()
            .map(|&n| words(n))
            .collect();
        let at = crate::dialogs::details::SLICES
            .iter()
            .position(|&n| n == self.slices);
        look.row(
            "Slices",
            popup::button(
                "slices",
                words(self.slices),
                choices,
                at,
                look.theme,
                &look.screen,
            )
            .into_any_element(),
        )
    }
}
