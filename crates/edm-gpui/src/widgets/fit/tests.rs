// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

/// On a 768-point screen a dialog is cut down to what the screen has under its top, and
/// never to less than [`LEAST`].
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
        let theme = crate::window::theme::Theme::of(window.appearance(), crate::window::theme::Look::System);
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
            vec![
                crate::widgets::native::button("save", "Save".into(), true, theme, &self.screen)
                    .into_any_element(),
            ],
        );
        div()
            .size_full()
            .bg(theme.window)
            .child(fitted_with_foot(body, foot, theme))
    }
}

/// On a 768-point screen a dialog is cut down to what the screen has under its top, and
/// its foot's button stays in sight above the bottom edge.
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
                .update(cx, |_, window, _| (window.bounds(), window.viewport_size()))
                .unwrap()
        });
        cx.simulate_window_resize(handle, requested.1);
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
