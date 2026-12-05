// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! View › Activity from scripts… (gaps row H28): what scripts and assistants asked of EDM
//! through its control port, the newest last, so a person can see what drove their downloads.
//! Read from memory as it opens (`edm_desktop_base::control::activity`); only the name of what
//! was asked is kept, never its parameters, and the list is forgotten when EDM closes.

use edm_desktop_base::control::activity::Call;
use edm_desktop_base::i18n::t;
use gpui::{
    div, prelude::*, size, Action, App, Bounds, Context, KeyDownEvent, Role, Window, WindowBounds,
    WindowOptions,
};

use crate::widgets::native;
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The window's size in points.
const WIDTH: f32 = 480.0;
const HEIGHT: f32 = 420.0;

/// View › Activity from scripts….
#[derive(Clone, PartialEq, Default, Action)]
#[action(namespace = edm, no_json)]
pub struct ShowActivity;

/// The window's view: the requests as they were when it opened.
pub struct ActivityWindow {
    calls: Vec<Call>,
    focus: gpui::FocusHandle,
    screen: Screen,
    scroll: gpui::ScrollHandle,
}

impl Render for ActivityWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance());
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let mut body = native::body(theme)
            .font_features(native::figures())
            .child(native::note(
                t("What scripts and assistants asked of EDM through its control port, the newest last."),
                theme.muted,
                &screen,
            ));
        if self.calls.is_empty() {
            body = body.child(native::note(t("None yet."), theme.muted, &screen));
        }
        let body = body
            .children(self.calls.iter().map(|call| {
                let who = if call.assistant {
                    t("Assistant")
                } else {
                    t("Script")
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(space::M))
                    .child(
                        div()
                            .flex_1()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(screen.label(call.method.clone())),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_color(theme.muted)
                            .child(screen.label(who)),
                    )
                    .child(
                        div().flex_none().text_color(theme.muted).child(
                            screen.label(edm_desktop_base::format::when(Some(call.at))),
                        ),
                    )
            }))
            .child(native::note(
                t("Kept in memory only, and forgotten when EDM closes. Only the name of what was asked is kept, never what it was asked about."),
                theme.muted,
                &screen,
            ));
        let footer = div()
            .px(px(native::MARGIN))
            .pb(px(native::MARGIN))
            .when(!crate::platform::ON_A_PHONE, |bar| {
                bar.pt(px(space::L))
                    .border_t_1()
                    .border_color(theme.separator)
            })
            .child(native::buttons(
                vec![native::help_button("activity", theme, &screen).into_any_element()],
                vec![
                    native::button("close", t("Close").into(), false, theme, &screen)
                        .on_click(|_, window, _| window.remove_window())
                        .into_any_element(),
                ],
            ));
        let more_below = self.scroll.max_offset().y > gpui::px(0.0);
        let root = div()
            .id("activity")
            .role(Role::Dialog)
            .map(crate::window::mirror::text)
            .aria_label(t("Activity from scripts"))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, window, _| {
                if matches!(event.keystroke.key.as_str(), "escape" | "enter") {
                    window.remove_window();
                }
            }))
            .size_full()
            .bg(theme.window);
        let root = native::phone_framed(root, t("Activity from scripts"), theme)
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("activity-body")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(body),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .map(|bar| {
                                if crate::window::mirror::rtl() {
                                    bar.left_0()
                                } else {
                                    bar.right_0()
                                }
                            })
                            .w(gpui_base::Scrollbar::width())
                            .child(
                                gpui_base::Scrollbar::vertical(&self.scroll)
                                    .viewport_from_layout()
                                    .mode(if more_below {
                                        gpui_base::ScrollbarMode::Always
                                    } else {
                                        crate::window::list::scrollbar_mode()
                                    }),
                            ),
                    ),
            )
            .child(footer);
        crate::window::safe::kept_clear(root, window)
    }
}

/// Opens the window with `calls`, centred, at its size in the table.
fn open(calls: Vec<Call>, cx: &mut App) -> Option<gpui::AnyWindowHandle> {
    let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
    let opened = crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(t("Activity from scripts").into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let screen = Screen::default();
            Screens::register(window.window_handle(), screen.clone(), true, cx);
            Screens::named(window.window_handle(), "Activity from scripts", cx);
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let view = cx.new(|_| ActivityWindow {
                calls,
                focus,
                screen,
                scroll: gpui::ScrollHandle::new(),
            });
            cx.new(|cx| gpui_component::Root::new(view, window, cx))
        },
    );
    match opened {
        Ok(handle) => Some(handle.into()),
        Err(e) => {
            edm_core::note!(
                error,
                "edm-gpui: Activity from scripts could not be opened: {e}"
            );
            None
        }
    }
}

impl Downloads {
    /// View › Activity from scripts…: the requests so far; brought forward where open.
    pub(crate) fn open_activity(&mut self, cx: &mut Context<Self>) {
        self.open_activity_with(edm_desktop_base::control::activity::calls(), cx);
    }

    /// The window over `calls`: what the window shows, and what a scene of it is drawn from.
    pub(crate) fn open_activity_with(&mut self, calls: Vec<Call>, cx: &mut Context<Self>) {
        let open_now = cx.windows();
        if let Some(shown) = self
            .windows
            .activity_window
            .filter(|w| open_now.contains(w))
        {
            let _ = shown.update(cx, |_, window, _| window.activate_window());
            return;
        }
        let me = cx.entity().downgrade();
        cx.defer(move |cx| {
            let handle = open(calls, cx);
            let _ = me.update(cx, |me, _| me.windows.activity_window = handle);
        });
    }
}
