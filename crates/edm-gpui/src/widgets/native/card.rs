// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A settings card: a rounded surface holding a bold title and the rows under it, a hairline
//! between rows. One helper for every Options page, on the phone and the computer (issue 366).

use gpui::{div, prelude::*, AnyElement, Div};

use super::RADIUS;
use crate::widgets::space;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// One row of a card; `attached` is a hint or note that explains the row above it and so has
/// no hairline between it and that row.
pub struct CardRow {
    pub element: AnyElement,
    pub attached: bool,
}

/// `title` (already drawn) and `rows` in a card.
pub fn card(title: Option<AnyElement>, rows: Vec<CardRow>, theme: Theme) -> Div {
    let last = rows.len().saturating_sub(1);
    let attached_after: Vec<bool> = (0..rows.len())
        .map(|i| i < last && rows[i + 1].attached)
        .collect();
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS + space::XXS))
        .border_1()
        .border_color(theme.separator)
        .bg(theme.stripe)
        .px(px(space::XL))
        .children(title.map(|t| div().pt(px(space::L)).pb(px(space::XS)).child(t)))
        .children(rows.into_iter().enumerate().map(|(i, row)| {
            let first = i == 0;
            let follows_hint = row.attached && !first;
            div()
                .when(!first && !follows_hint, |d| {
                    d.border_t_1().border_color(theme.separator)
                })
                .pt(px(if follows_hint { space::XS } else { space::M }))
                .pb(px(if attached_after[i] { 0.0 } else { space::M }))
                .child(row.element)
        }))
}
