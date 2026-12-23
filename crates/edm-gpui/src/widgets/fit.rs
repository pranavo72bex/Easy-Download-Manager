// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A dialog's window as tall as what it holds, as the system's own dialogs
//! are: a line that appears (a warning, a sign-in's fields) grows the
//! window rather than pushing its buttons past the bottom edge.

use std::collections::HashMap;

use gpui::{canvas, div, prelude::*, px, size, App, Global, Pixels, Size, Window, WindowId};

#[cfg(test)]
thread_local! {
    static TEST_DISPLAY_HEIGHT: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// Guard that overrides the display height seen by [`fit`] and dialog placement in tests.
#[cfg(test)]
pub(crate) struct TestDisplayHeight(Option<f32>);

#[cfg(test)]
impl Drop for TestDisplayHeight {
    fn drop(&mut self) {
        TEST_DISPLAY_HEIGHT.with(|height| height.set(self.0));
    }
}

/// Sets the display height seen by [`fit`] and dialog placement until the guard drops.
#[cfg(test)]
pub(crate) fn test_display_height(height: f32) -> TestDisplayHeight {
    let previous = TEST_DISPLAY_HEIGHT.with(|current| current.replace(Some(height)));
    TestDisplayHeight(previous)
}

/// `content` at its own height, the window made that tall once it is laid
/// out (on the next frame, where it differs by more than a point).
/// On a phone, whose dialog fills the screen and cannot grow, `content` scrolls in the room
/// under its top bar instead, so its foot and buttons stay in reach.
pub fn fitted(content: impl IntoElement) -> gpui::AnyElement {
    if crate::platform::ON_A_PHONE {
        return div()
            .id("fitted")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .child(content)
            .into_any_element();
    }
    // The window grows to the content, but not past the screen: past that the content scrolls
    // in the window, and a screen of 768 points does not put a dialog's buttons below its edge
    //.
    div()
        .id("fitted")
        .size_full()
        .overflow_y_scroll()
        .child(measured(content, |height, window, cx| {
            let room = room(window, cx);
            grow_to(height, Some(room), window, cx)
        }))
        .into_any_element()
}

/// `content` at its own height, and `told` that height once it is laid out.
fn measured(
    content: impl IntoElement,
    told: impl FnOnce(gpui::Pixels, &mut gpui::Window, &mut gpui::App) + 'static,
) -> gpui::Div {
    div().relative().w_full().flex_none().child(content).child(
        canvas(
            move |bounds, window, cx| told(bounds.size.height, window, cx),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// The most a desktop is taken to add to a width it was asked for, in points: the frame's
/// margin on both sides.
const ADDED: f32 = 48.0;

/// What a window was last asked to be.
#[derive(Clone, Copy)]
struct Ask {
    /// The size it had when it was asked.
    had: Size<Pixels>,
    /// The size asked for.
    size: Size<Pixels>,
}

/// Each window's last [`Ask`].
#[derive(Default)]
struct Asked(HashMap<WindowId, Ask>);

impl Global for Asked {}

/// The size to ask of a window `have` large that wants to be `want` tall, or `None` where it is
/// not to be asked.
///
/// A desktop may answer with more than was asked: COSMIC under XWayland adds the frame's margin
/// (`_GTK_FRAME_EXTENTS`) to both sides. Asked again from that answer, the height never matched
/// and the width grew on every frame, the Grabber past 4,000 points on a 1,261-point screen
/// (2026-12-23). So one height is asked for once, and what the desktop added to the width is not
/// asked for again.
fn next_ask(last: Option<Ask>, have: Size<Pixels>, want: Pixels) -> Option<Ask> {
    let same = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.0);
    if same(want, have.height) {
        return None;
    }
    let mut width = have.width;
    if let Some(last) = last {
        // Answered already. A window still as it was has not been answered: asked again.
        let unmoved = same(have.width, last.had.width) && same(have.height, last.had.height);
        if same(want, last.size.height) && !unmoved {
            return None;
        }
        // Wider by no more than a desktop adds: its doing, not the person's.
        let added = f32::from(have.width - last.size.width);
        if (0.0..=ADDED).contains(&added) {
            width = last.size.width;
        }
    }
    Some(Ask {
        had: have,
        size: size(width, want),
    })
}

/// The window made `want` tall on the next frame, or `room` where that is less.
fn grow_to(want: Pixels, room: Option<Pixels>, window: &mut Window, cx: &mut App) {
    let want = room.map_or(want, |room| want.min(room));
    let id = window.window_handle().window_id();
    let asked = &mut cx.default_global::<Asked>().0;
    let Some(ask) = next_ask(asked.get(&id).copied(), window.viewport_size(), want) else {
        return;
    };
    asked.insert(id, ask);
    window.on_next_frame(move |window, _| window.resize(ask.size));
}

/// What the system's frame around a window and a desktop's panel take of the screen's height,
/// where the screen's usable area is not known: Linux gives the whole screen as usable.
const FRAME: f32 = if cfg!(target_os = "linux") {
    96.0
} else {
    48.0
};

/// What is left under a dialog grown to the screen's bottom, for a panel there.
const BELOW: f32 = 8.0;

/// The fewest points a dialog is cut down to, however little the screen has.
const LEAST: f32 = 240.0;

/// How tall a dialog's content may grow: the screen's usable height, less its frame, and no
/// further than the screen's bottom from where the window stands (where the system says).
fn room(window: &gpui::Window, cx: &gpui::App) -> gpui::Pixels {
    #[cfg(test)]
    if let Some(height) = TEST_DISPLAY_HEIGHT.with(std::cell::Cell::get) {
        return room_on(px(0.0), px(height), window.bounds().origin.y);
    }
    let Some(display) = window.display(cx) else {
        return px(f32::MAX);
    };
    room_on(
        display.visible_bounds().origin.y,
        display.visible_bounds().size.height,
        window.bounds().origin.y,
    )
}

/// [`room`] on a screen whose usable area starts `screen_top` down and is `screen_height` tall,
/// for a window whose top edge is `top` down.
fn room_on(
    screen_top: gpui::Pixels,
    screen_height: gpui::Pixels,
    top: gpui::Pixels,
) -> gpui::Pixels {
    let mut room = screen_height - px(FRAME);
    if top > screen_top {
        room = room.min(screen_top + screen_height - top - px(BELOW));
    }
    room.max(px(LEAST))
}

/// `body` and, under it, `foot` (a dialog's buttons), [`fitted`]. On a phone the foot stays at the
/// screen's foot above a hairline, as Options' does, and the body scrolls over it: in Download
/// details and File properties the buttons were the last of what scrolled, and a phone showed
/// only their tops at the screen's edge (unslop review on the emulator, 2026-11-27).
pub fn fitted_with_foot(
    body: gpui::Div,
    foot: impl IntoElement,
    theme: crate::window::theme::Theme,
) -> gpui::AnyElement {
    if !crate::platform::ON_A_PHONE {
        return beside_foot(body, foot, theme);
    }
    div()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .child(fitted(body))
        .child(
            div()
                .flex_none()
                .w_full()
                .px(px(crate::widgets::native::MARGIN))
                .py(px(crate::widgets::space::M))
                .border_t_1()
                .border_color(theme.separator)
                .child(foot),
        )
        .into_any_element()
}

/// The desktop's [`fitted_with_foot`]: the window as tall as `body` and `foot` together, as
/// when `foot` was `body`'s last row, and where the screen has no room for that, `body`
/// scrolls above `foot`, which stays in sight (a video's Download details on a 768-point
/// laptop screen showed no Start now, 2026-11-30). `body` is [`native::body`]'s: its bottom
/// margin goes to `foot`, with its rows' gap above it, so a dialog that fits looks as before.
fn beside_foot(
    body: gpui::Div,
    foot: impl IntoElement,
    theme: crate::window::theme::Theme,
) -> gpui::AnyElement {
    use crate::widgets::native;
    use std::{cell::Cell, rc::Rc};
    let tall = Rc::new(Cell::new(px(0.0)));
    let body_tall = tall.clone();
    // What the window holds above this (a drawn title bar) counts in its height too.
    let above = Rc::new(Cell::new(px(0.0)));
    let above_seen = above.clone();
    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(
            canvas(
                move |bounds, _, _| above_seen.set(bounds.origin.y),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_0(),
        )
        .child(
            div()
                .id("fitted")
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scroll()
                .child(measured(body.pb(px(0.0)), move |height, _, _| {
                    body_tall.set(height)
                })),
        )
        .child(measured(
            div()
                .w_full()
                .px(px(native::MARGIN))
                .pt(px(native::ROW_GAP))
                .pb(px(native::MARGIN))
                .text_size(px(native::TEXT))
                .text_color(theme.text)
                .child(foot),
            move |height, window, cx| {
                let room = room(window, cx);
                grow_to(above.get() + tall.get() + height, Some(room), window, cx)
            },
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests;
