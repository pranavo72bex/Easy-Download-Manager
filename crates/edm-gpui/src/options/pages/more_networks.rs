// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Browser page, and on Windows who opens magnet links and
//! `.torrent` files.

use super::*;

/// A fourth network and any more (gaps row K3d): one line for each chosen, and one to add
/// another once the third is. `networks` is the pop-up's choices, "None" first.
pub(super) fn more_networks(o: &mut Options, p: &mut Page, networks: Vec<SharedString>) {
    let (theme, screen) = (p.theme, p.screen.clone());
    if !o.draft.third_path.is_empty() {
        let chosen = o.draft.more_paths.clone();
        for at in 0..=chosen.len() {
            let name = chosen.get(at).cloned().unwrap_or_default();
            let place = if name.is_empty() {
                Some(0)
            } else {
                o.networks
                    .iter()
                    .position(|n| n.name == name)
                    .map(|i| i + 1)
            };
            let words = if at == 0 {
                t("Fourth network")
            } else {
                t("Another network")
            };
            p.setting(
                words,
                o.draft.advanced.only_through.is_empty(),
                popup::button_of(
                    "more-network",
                    at,
                    if name.is_empty() {
                        t("None").to_string()
                    } else {
                        name
                    }
                    .into(),
                    networks.clone(),
                    place,
                    theme,
                    &screen,
                ),
            );
        }
    }
}
