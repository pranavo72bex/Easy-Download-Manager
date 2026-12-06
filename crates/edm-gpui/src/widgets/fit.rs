// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A dialog's window as tall as what it holds, as the system's own dialogs
//! are: a line that appears (a warning, a sign-in's fields) grows the
//! window rather than pushing its buttons past the bottom edge.

use gpui::{canvas, div, prelude::*, px, size};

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
/// under its top bar instead, so its foot and buttons stay in reach (gaps row N31).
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
    // (gaps row Q10).
    div()
        .id("fitted")
        .size_full()
        .overflow_y_scroll()
        .child(measured(content, |height, window, cx| {
            grow_to(height, Some(room(window, cx)), window)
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

/// The window made `want` tall on the next frame, or `room` where that is less.
fn grow_to(want: gpui::Pixels, room: Option<gpui::Pixels>, window: &mut gpui::Window) {
    let want = room.map_or(want, |room| want.min(room));
    let have = window.viewport_size();
    if (want - have.height).abs() > px(1.0) {
        let width = have.width;
        window.on_next_frame(move |window, _| window.resize(size(width, want)));
    }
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
    div()
        .size_full()
        .flex()
        .flex_col()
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
                grow_to(tall.get() + height, Some(room), window)
            },
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a 768-point screen a dialog is cut down to what the screen has under its top, and
    /// never to less than [`LEAST`] (gaps row Q10).
    #[test]
    fn a_dialog_is_never_taller_than_the_screen_has_room_for() {
        let screen = px(768.0);
        // Where the system puts a window near the top: the frame comes off the whole.
        assert!(room_on(px(0.0), screen, px(0.0)) <= px(768.0 - 48.0));
        assert!(room_on(px(0.0), screen, px(20.0)) <= screen - px(20.0));
        // Low on the screen: only what is left under its top, less the panel's gap.
        assert_eq!(
            room_on(px(0.0), screen, px(400.0)),
            px(768.0 - 400.0 - BELOW)
        );
        // So little left that it is not cut to nothing.
        assert_eq!(room_on(px(0.0), screen, px(760.0)), px(LEAST));
    }

    struct TallBody {
        screen: crate::window::screen::Screen,
    }

    impl gpui::Render for TallBody {
        fn render(
            &mut self,
            window: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let theme = crate::window::theme::Theme::of(window.appearance());
            self.screen.begin_in(window);
            crate::window::screen::Screens::register(
                window.window_handle(),
                self.screen.clone(),
                true,
                cx,
            );
            let body = crate::widgets::native::body(theme)
                .children((0..80).map(|index| self.screen.label(format!("Body row {index}"))));
            let foot = crate::widgets::native::buttons(
                Vec::new(),
                vec![crate::widgets::native::button(
                    "save",
                    "Save".into(),
                    true,
                    theme,
                    &self.screen,
                )
                .into_any_element()],
            );
            div()
                .size_full()
                .bg(theme.window)
                .child(fitted_with_foot(body, foot, theme))
        }
    }

    /// On a 768-point screen a dialog is cut down to what the screen has under its top, and
    /// its foot's button stays in sight above the bottom edge (gaps row Q10).
    #[test]
    fn a_tall_body_scrolls_above_a_visible_foot_on_a_768_point_display() {
        let _display = test_display_height(768.0);
        let screen = crate::window::screen::Screen::default();
        let mut cx = gpui::TestAppContext::single();
        cx.update(gpui_component::init);
        cx.update(|cx| crate::widgets::native::measure_with(cx));
        crate::window::screen::record();
        let view = cx.open_window(gpui::size(px(520.0), px(768.0)), |_, _| TallBody {
            screen: screen.clone(),
        });
        let handle: gpui::AnyWindowHandle = view.into();

        for _ in 0..3 {
            cx.run_until_parked();
            cx.update(|cx| {
                handle
                    .update(cx, |_, window, cx| window.simulate_next_frame(cx))
                    .unwrap();
            });
            cx.run_until_parked();
            let requested = cx.update(|cx| {
                handle
                    .update(cx, |_, window, _| window.bounds().size)
                    .unwrap()
            });
            cx.simulate_window_resize(handle, requested);
            cx.update(|cx| cx.refresh_windows());
        }

        let (bounds, viewport) = cx.update(|cx| {
            handle
                .update(cx, |_, window, _| (window.bounds(), window.viewport_size()))
                .unwrap()
        });
        let drawn = screen.drawn();
        let save = drawn
            .iter()
            .find(|words| words.text.as_ref() == "Save")
            .expect("the fixed-foot button is drawn");
        assert!(
            save.laid.bottom() <= viewport.height,
            "{save:?} in {viewport:?}"
        );
        assert!(bounds.bottom() <= px(768.0), "{bounds:?}");
        assert!(drawn
            .iter()
            .any(|words| words.text.as_ref() == "Body row 0"));
        assert!(!drawn
            .iter()
            .any(|words| words.text.as_ref() == "Body row 79"));
    }
}
