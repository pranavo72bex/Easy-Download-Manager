// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What the list shows where the place chosen has no row.

use super::*;

/// What stands under the headings where the place chosen shows no row: as
/// `rows::empty_words` says it, and while nothing at all
/// is listed, the next step as a button and where links may be dropped.
/// Without it a new window was an empty table that said nothing.
pub fn empty(
    view: &Downloads,
    narrow: bool,
    theme: Theme,
    cx: &mut Context<Downloads>,
) -> impl IntoElement {
    let screen = view.screen.clone();
    let filtered = !view.list.filter.read(cx).value().trim().is_empty();
    let (heading, line, next_step) =
        edm_desktop_base::rows::empty_words(!view.rows.is_empty(), filtered);
    // A phone has no browser extension and nothing is dropped on it: a link comes by Share.
    let line = if crate::platform::ON_A_PHONE && next_step {
        t(PHONE_EMPTY)
    } else {
        line
    };
    // A place with nothing in it yet says which, under its picture from the side panel:
    // "Nothing here" over "Nothing here yet." said nothing, twice.
    let empty_place = !next_step && !filtered;
    let heading: SharedString = empty_place
        .then(|| crate::window::sidebar::place_name(view))
        .flatten()
        .unwrap_or_else(|| heading.into());
    // The place's picture over every notice but a filter's, the first window's too: an empty
    // place had one and the empty list none, two designs of one notice.
    let picture = (!filtered).then(|| crate::window::sidebar::place_picture(view));
    div()
        .id("empty-list")
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(space::SECTION))
        .px(px(crate::widgets::native::MARGIN))
        .gap(px(space::XS))
        .children(picture.map(|path| {
            gpui::svg()
                .path(path)
                .size(px(EMPTY_PICTURE))
                .mb(px(space::S))
                .text_color(theme.muted)
        }))
        .child(
            div()
                .text_size(px(crate::widgets::native::SUBTITLE_TEXT))
                // A title's rank: larger and semibold; in regular
                // weight it stood barely apart from the line under it.
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(screen.label(heading)),
        )
        .child(
            div()
                .text_color(theme.muted)
                .child(screen.label(SharedString::from(line))),
        )
        .text_center()
        .when(next_step, |empty| {
            empty
                // The toolbar's Add URL is the one on a computer; a phone's toolbar has none.
                .when(narrow, |empty| {
                    empty.child(
                        div().pt(px(space::M)).child(
                            // Plain, and named as the toolbar's Add URL is, the command it runs: the
                            // window's one filled button is that one (rule 1).
                            crate::widgets::native::button(
                                "add-a-download",
                                t("Add URL").into(),
                                crate::platform::ON_A_PHONE,
                                theme,
                                &screen,
                            )
                            .on_click(cx.listener(
                                |view, _, window, cx| {
                                    // The keyboard back to the list: this button goes once a row is
                                    // listed, and the focus it took went with it, so the menus' and the
                                    // keys' commands reached nothing in the window.
                                    window.focus(&view.focus, cx);
                                    view.run(edm_shell::app::commands::Command::AddUrl, cx);
                                },
                            )),
                        ),
                    )
                })
                .when(!crate::platform::ON_A_PHONE, |empty| {
                    empty.child(
                        div()
                            .pt(px(space::M))
                            .text_size(px(crate::widgets::native::SMALL_TEXT))
                            .text_color(theme.muted)
                            .child(
                                screen.label(SharedString::from(t(
                                    crate::platform::drops::DROP_HINT,
                                ))),
                            ),
                    )
                })
        })
}

/// An empty place's picture over its notice, in points: the side panel's, large.
const EMPTY_PICTURE: f32 = 32.0;

/// What an empty list says of the next step on a phone.
pub(crate) const PHONE_EMPTY: &str = "Share a link to EDM from any app, or add one here.";
