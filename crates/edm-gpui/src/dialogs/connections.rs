// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! View › What EDM connected to…: the web servers EDM asked since it opened and
//! how many times each, so a person can see for themselves that it asked nobody but the sites
//! they downloaded from. Read from memory as it opens (`edm_core::contacted`); nothing is
//! written, and the list is forgotten when EDM closes.

use edm_core::contacted::Contact;
use edm_desktop_base::i18n::t;
use gpui::{
    div, prelude::*, size, Action, App, Bounds, Context, KeyDownEvent, Window, WindowBounds,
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

/// View › What EDM connected to….
#[derive(Clone, PartialEq, Default, Action)]
#[action(namespace = edm, no_json)]
pub struct ShowConnections;

/// The window's view: the servers as they were when it opened.
pub struct ConnectionsWindow {
    hosts: Vec<Contact>,
    focus: gpui::FocusHandle,
    screen: Screen,
    scroll: gpui::ScrollHandle,
}

impl Render for ConnectionsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance(), crate::window::theme::Look::System);
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let mut body = native::body(theme)
            .font_features(native::figures())
            .child(native::note(
                t("The web servers EDM asked since it opened, and how many times each."),
                theme.muted,
                &screen,
            ));
        if self.hosts.is_empty() {
            body = body.child(native::note(t("None yet."), theme.muted, &screen));
        }
        let body = body
            .children(self.hosts.iter().map(|contact| {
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
                            .child(screen.label(contact.host.clone())),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_color(theme.muted)
                            .child(screen.label(contact.requests.to_string())),
                    )
            }))
            .child(native::note(
                t("Kept in memory only, and forgotten when EDM closes. Torrent peers and trackers are not listed."),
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
                vec![native::help_button("connections", theme, &screen).into_any_element()],
                vec![
                    native::button("close", t("Close").into(), false, theme, &screen)
                        .on_click(|_, window, _| window.remove_window())
                        .into_any_element(),
                ],
            ));
        let more_below = self.scroll.max_offset().y > gpui::px(0.0);
        let root = div()
            .id("connections")
            .map(crate::window::mirror::text)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, window, _| {
                if matches!(event.keystroke.key.as_str(), "escape" | "enter") {
                    window.remove_window();
                }
            }))
            .size_full()
            .bg(theme.window);
        let root = native::phone_framed(root, t("What EDM connected to"), theme)
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("connections-body")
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

/// Opens the window with `hosts`, centred, at its size in the table.
fn open(
    hosts: Vec<Contact>,
    cx: &mut App,
    then: impl FnOnce(gpui::AnyWindowHandle, &mut App) + 'static,
) {
    if Screens::opening(t("What EDM connected to"), cx) {
        return;
    }
    // The same on every system: a list of names and numbers.
    let (width, height) = (WIDTH, HEIGHT);
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(t("What EDM connected to").into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let screen = Screen::default();
            Screens::register(window.window_handle(), screen.clone(), true, cx);
            Screens::named(window.window_handle(), "What EDM connected to", cx);
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let view = cx.new(|_| ConnectionsWindow {
                hosts,
                focus,
                screen,
                scroll: gpui::ScrollHandle::new(),
            });
            cx.new(|cx| gpui_component::Root::new(view, window, cx))
        },
        move |opened, cx| match opened {
            Ok(handle) => then(handle, cx),
            Err(e) => {
                edm_core::note!(
                    error,
                    "edm-gpui: What EDM connected to could not be opened: {e}"
                );
            }
        },
    );
}

impl Downloads {
    /// View › What EDM connected to…: the servers asked so far; brought forward where open.
    pub(crate) fn open_connections(&mut self, cx: &mut Context<Self>) {
        self.open_connections_with(edm_core::contacted::recent(), cx);
    }

    /// The window over `hosts`: what the window shows, and what a scene of it is drawn from.
    pub(crate) fn open_connections_with(&mut self, hosts: Vec<Contact>, cx: &mut Context<Self>) {
        let open_now = cx.windows();
        if let Some(shown) = self
            .windows
            .connections_window
            .filter(|w| open_now.contains(w))
        {
            let _ = shown.update(cx, |_, window, _| window.activate_window());
            return;
        }
        let me = cx.entity().downgrade();
        cx.defer(move |cx| {
            open(hosts, cx, move |handle, cx| {
                let _ = me.update(cx, |me, _| me.windows.connections_window = Some(handle));
            });
        });
    }
}
