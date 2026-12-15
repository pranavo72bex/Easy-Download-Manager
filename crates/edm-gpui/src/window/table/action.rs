// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A row's one action at its end.

use super::*;

/// A row's one action at its end (gaps row D10): Stop, Resume or Stop sharing as a phone's card
/// has it (`quick_of`), Open for a finished file; a picture button, its words told.
pub(crate) fn row_action(
    row: &Entry,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> AnyElement {
    use crate::window::narrow::cards::{quick_of, Quick};
    use edm_shell::app::commands::Command;
    let quick = quick_of(row).or_else(|| {
        (row.state == State::Completed && !row.path.is_empty()).then(|| {
            (
                Quick::Run(Command::OpenFile),
                "icons/open.svg",
                edm_desktop_base::i18n::t("Open"),
            )
        })
    });
    let id = row.id;
    let slot = div()
        .w(px(super::ROW_ACTION))
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .justify_center();
    let Some((quick, picture, words)) = quick else {
        return slot.into_any_element();
    };
    slot.child(
        div()
            .id(("row-action", id as usize))
            .role(Role::Button)
            .aria_label(SharedString::from(words))
            .size(px(26.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(crate::widgets::space::CORNER_L))
            .cursor_pointer()
            .hover(move |b| b.bg(theme.pressed_soft()))
            .on_click(cx.listener(move |view, _, _, cx| {
                cx.stop_propagation();
                view.click_row(id, false, false);
                match &quick {
                    Quick::Run(command) => view.run(*command, cx),
                    Quick::StopSharing(path) => edm_core::stop_sharing(std::path::Path::new(path)),
                }
                cx.notify();
            }))
            .child(
                screen.mark(
                    words,
                    gpui::svg()
                        .path(picture)
                        .size(px(crate::widgets::native::ICON_SMALL))
                        .text_color(theme.muted),
                ),
            ),
    )
    .into_any_element()
}
