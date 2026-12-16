// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The video's card over its qualities (contract row B101).

use super::*;

/// The card's picture, in points: 16 by 9 beside the title (the design of 2026-12-14).
const PREVIEW_PICTURE: (f32, f32) = (160.0, 90.0);

/// A file's thumbnail, in points: square, its kind's picture in it.
const FILE_PICTURE: f32 = 56.0;

impl Details {
    /// One file's card at the head of the dialog: its kind's picture as its thumbnail, its name
    /// over its address.
    pub(super) fn file_card(&self, look: &Look, name: &str, address: gpui::Div) -> gpui::Div {
        let (theme, screen) = (look.theme, &look.screen);
        let kind = (!name.is_empty()).then(|| edm_core::classify(name, None));
        let (path, colour) = crate::window::list::rowline::kind_picture(kind, theme);
        div()
            .flex()
            .map(crate::window::mirror::row)
            .gap(px(space::L))
            .items_center()
            .child(
                div()
                    .flex_none()
                    .size(px(FILE_PICTURE))
                    .rounded(px(space::CORNER_L))
                    .bg(theme.control)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        gpui::svg()
                            .path(path)
                            .size(px(FILE_PICTURE / 2.0))
                            .text_color(colour),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(px(space::XS))
                    .when(!name.is_empty(), |d| {
                        d.child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text)
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .overflow_hidden()
                                .child(screen.label(name.to_string())),
                        )
                    })
                    .child(address),
            )
    }

    /// The video's card over its qualities, once its page is read (the design of 2026-12-14):
    /// its picture with its length on it, its title, the site and length, a "Video" tag.
    pub(super) fn preview_card(&self, look: &Look) -> Option<gpui::Div> {
        let preview = self.preview.as_ref()?;
        let (theme, screen) = (look.theme, &look.screen);
        let length = preview.seconds.map(file_info::clock);
        let source = match &length {
            Some(at) => format!("{} · {at}", preview.site),
            None => preview.site.clone(),
        };
        let picture = div()
            .relative()
            .flex_none()
            .w(px(PREVIEW_PICTURE.0))
            .h(px(PREVIEW_PICTURE.1))
            .rounded(px(space::CORNER_L))
            .overflow_hidden()
            .bg(gpui::rgb(0x18181b))
            .when_some(self.picture.clone(), |d, image| {
                d.child(
                    gpui::img(image)
                        .size_full()
                        .object_fit(gpui::ObjectFit::Cover),
                )
            })
            .when_some(length, |d, at| {
                d.child(
                    div()
                        .absolute()
                        .bottom(px(space::S))
                        .right(px(space::S))
                        .px(px(space::XS))
                        .rounded(px(space::CORNER_S))
                        .bg(gpui::rgba(0x000000b3))
                        .text_color(gpui::white())
                        .text_size(px(native::SMALL_TEXT))
                        .child(screen.label(at)),
                )
            });
        Some(
            div()
                .flex()
                .map(crate::window::mirror::row)
                .gap(px(space::L))
                .items_start()
                .child(picture)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(px(space::XS))
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme.text)
                                .line_clamp(2)
                                .child(screen.label(preview.title.clone())),
                        )
                        .child(div().text_color(theme.muted).child(screen.label(source)))
                        .child(
                            div().flex().child(
                                div()
                                    .px(px(space::S))
                                    .rounded(px(space::CORNER_S))
                                    .border_1()
                                    .border_color(theme.separator)
                                    .text_size(px(native::SMALL_TEXT))
                                    .text_color(theme.muted)
                                    .child(screen.label(t("Video"))),
                            ),
                        ),
                ),
        )
    }
}
