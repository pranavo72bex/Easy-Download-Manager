// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The side panel's width, dragged and kept, and which of its groups are shut.

use super::*;

/// The panel's edge being dragged. Nothing is drawn under the pointer but the panel itself;
/// the left-right cursor stays on while it is, wherever the pointer goes.
#[derive(Clone, Copy)]
pub struct ResizingPanel;

impl Render for ResizingPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::canvas(
            |_, _, _| (),
            |_, _, window, _| window.set_window_cursor_style(gpui::CursorStyle::ResizeLeftRight),
        )
    }
}

impl Downloads {
    /// The side panel's width as drawn, in points at 100%: the one being dragged, else the one
    /// kept.
    pub(crate) fn panel_width(&self) -> f32 {
        if crate::platform::ON_A_PHONE {
            return PHONE_DRAWER;
        }
        SIDEBAR_WIDTH.held(
            self.layout
                .panel_resizing
                .unwrap_or(self.known.drawn.sidebar_width),
        )
    }

    /// The panel's edge dragged to `wide` points (at 100%): drawn at once, kept a few times a
    /// second meanwhile and when let go, as a column's edge is (`table.rs`).
    pub(crate) fn resize_panel(&mut self, wide: f32, cx: &mut Context<Self>) {
        let wide = SIDEBAR_WIDTH.held(wide);
        if self.layout.panel_resizing == Some(wide) {
            return;
        }
        self.layout.panel_resizing = Some(wide);
        let due = self
            .layout
            .resize_kept
            .is_none_or(|at| at.elapsed() >= crate::window::table::RESIZE_KEPT_EVERY);
        if due {
            self.layout.resize_kept = Some(std::time::Instant::now());
            self.keep_panel_width(wide);
        }
        cx.notify();
    }

    /// The drag let go: its last width kept, and drawn from the settings again.
    pub(crate) fn finish_panel_resize(&mut self, cx: &mut Context<Self>) {
        let Some(wide) = self.layout.panel_resizing.take() else {
            return;
        };
        self.keep_panel_width(wide);
        self.layout.resize_kept = None;
        self.read();
        cx.notify();
    }

    fn keep_panel_width(&self, wide: f32) {
        self.backend
            .keep_look(|settings| settings.sidebar_width = wide);
    }

    /// Whether the side panel's group under `heading` is shut.
    pub(crate) fn group_shut(&self, heading: &str) -> bool {
        // Shut under its old heading, "All downloads", it stays shut as "Categories".
        let old = (heading == CATEGORIES).then_some(OLD_CATEGORIES);
        // Kept by its heading's English, matched whatever its case: a group shut as "All
        // Downloads" stays shut now that its heading reads "All downloads".
        !heading.is_empty()
            && self
                .known
                .drawn
                .shut_groups
                .iter()
                .any(|g| g.eq_ignore_ascii_case(heading) || old.is_some_and(|o| g == o))
    }

    /// The group under `heading` shut, or opened again, and kept for the next launch.
    pub(crate) fn toggle_group(&mut self, heading: &str) {
        let shut = self.group_shut(heading);
        let heading = heading.to_string();
        self.backend.keep_look(move |settings| {
            if shut {
                settings.shut_groups.retain(|g| {
                    !g.eq_ignore_ascii_case(&heading)
                        && !(heading == CATEGORIES && g == OLD_CATEGORIES)
                });
            } else if !settings.shut_groups.contains(&heading) {
                settings.shut_groups.push(heading);
            }
        });
        self.read();
    }
}
