// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! View › Statistics: how many downloads finished and their bytes; by day over
//! the last 30 days, by site (the 10 largest) and by category, each as bars; and the average
//! and best speed since EDM opened. Worked out as it opens from the list EDM already keeps
//! (`edm_desktop_base::statistics`); nothing new is written.

use edm_desktop_base::format;
use edm_desktop_base::i18n::{t, tf};
use edm_desktop_base::statistics::{day_words, fraction, Share, Statistics};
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

/// View › Statistics.
#[derive(Clone, PartialEq, Default, Action)]
#[action(namespace = edm, no_json)]
pub struct ShowStatistics;

/// The labels of the figures' column.
const LABELS: [&str; 4] = [
    "Files finished",
    "Downloaded in all",
    "Average speed",
    "Best speed",
];

/// The Statistics window's view: the figures as they were when it opened.
pub struct StatisticsWindow {
    figures: Statistics,
    focus: gpui::FocusHandle,
    screen: Screen,
    /// Where its figures are scrolled to, for the bar that says there are more below.
    scroll: gpui::ScrollHandle,
}

impl StatisticsWindow {
    /// A figure, as every window reports a fact (`native::fact`).
    fn figure(&self, label: &'static str, words: String, theme: Theme) -> gpui::Div {
        let width = native::label_width(&LABELS.map(t));
        native::fact(
            t(label),
            width,
            theme,
            &self.screen,
            self.screen.label(words),
        )
    }

    /// The last 30 days as bars, the oldest at the left, with the first and the last day
    /// under them and the busiest said.
    fn by_day(&self, theme: Theme) -> gpui::Div {
        let screen = &self.screen;
        let days = &self.figures.days;
        let top = self.figures.busiest_day();
        let busiest = days.iter().rev().find(|d| d.bytes == top && top > 0);
        div()
            .flex()
            .flex_col()
            .gap(px(space::XS))
            .child(
                div()
                    .h(px(72.0))
                    .flex()
                    .items_end()
                    .gap(px(space::XXS))
                    .p(px(space::XS))
                    .rounded(px(space::CORNER_S))
                    .bg(theme.stripe)
                    .children(days.iter().map(|day| {
                        div()
                            .flex_1()
                            .h(gpui::relative(fraction(day.bytes, top)))
                            .bg(theme.accent_text)
                    })),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(px(native::SMALL_TEXT))
                    .text_color(theme.muted)
                    .children(
                        [days.first(), days.last()]
                            .into_iter()
                            .flatten()
                            .map(|d| screen.label(day_words(d.date))),
                    ),
            )
            .when_some(busiest, |d, day| {
                d.child(native::note(
                    tf(
                        "Busiest day: {}, {}",
                        &[&day_words(day.date), &format::bytes(day.bytes)],
                    ),
                    theme.muted,
                    screen,
                ))
            })
    }

    /// Each share as a line: its name, a bar against the largest, its bytes.
    fn shares(&self, shares: &[Share], theme: Theme) -> gpui::Div {
        let screen = &self.screen;
        let top = shares.first().map_or(0, |s| s.bytes);
        div()
            .flex()
            .flex_col()
            .gap(px(space::XS))
            .children(shares.iter().map(|share| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(space::M))
                    .child(
                        div()
                            .w(px(150.0))
                            .flex_none()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(screen.label(share.name.clone())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h(px(8.0))
                            .rounded_full()
                            .bg(theme.stripe)
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(theme.accent_text)
                                    .w(gpui::relative(fraction(share.bytes, top))),
                            ),
                    )
                    .child(
                        div()
                            .w(px(80.0))
                            .flex_none()
                            .flex()
                            .justify_end()
                            .text_color(theme.muted)
                            .child(screen.label(format::bytes(share.bytes))),
                    )
            }))
    }

    /// A section's heading.
    fn heading(&self, words: &'static str, theme: Theme) -> gpui::Div {
        native::heading(t(words), theme, &self.screen)
    }
}

impl Render for StatisticsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance(), crate::window::theme::Look::System);
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let f = &self.figures;
        let unmeasured = || t("not measured yet").to_string();
        // Figures of one width each, so they do not jitter as they change.
        let body = native::body(theme)
            .font_features(native::figures())
            .child(self.figure("Files finished", f.files.to_string(), theme))
            .child(self.figure("Downloaded in all", format::bytes(f.bytes), theme))
            .when(f.files == 0, |d| {
                d.child(native::note(
                    t("Nothing has finished yet."),
                    theme.muted,
                    &screen,
                ))
            })
            .child(self.heading("By day, the last 30 days", theme))
            .child(self.by_day(theme))
            .child(self.heading("By site, the 10 largest", theme))
            .child(self.shares(&f.sites, theme))
            .child(self.heading("By category", theme))
            .child(self.shares(&f.categories, theme))
            .child(self.heading("Speed", theme))
            .child(self.figure(
                "Average speed",
                f.average_speed.map(format::rate).unwrap_or_else(unmeasured),
                theme,
            ))
            .child(self.figure(
                "Best speed",
                f.best_speed.map(format::rate).unwrap_or_else(unmeasured),
                theme,
            ))
            .child(native::note(
                t("Speeds are measured while EDM is open, and forgotten when it closes."),
                theme.muted,
                &screen,
            ))
            .child(native::note(
                t("Worked out from the finished downloads in the list; nothing new is kept."),
                theme.muted,
                &screen,
            ));
        // Close in a band of its own under the figures, always in sight: at the figures' foot
        // it lay past the window's edge with nothing to say so.
        let footer = div()
            .px(px(native::MARGIN))
            .pb(px(native::MARGIN))
            .when(!crate::platform::ON_A_PHONE, |bar| {
                bar.pt(px(space::L))
                    .border_t_1()
                    .border_color(theme.separator)
            })
            .child(native::buttons(
                // Its page of the guide, as every dialog's foot has.
                vec![native::help_button("statistics", theme, &screen).into_any_element()],
                vec![
                    native::button("close", t("Close").into(), false, theme, &screen)
                        .on_click(|_, window, _| window.remove_window())
                        .into_any_element(),
                ],
            ));
        // The bar shown while there is more below, on every system (macOS shows its own only
        // as it scrolls), as the list's and the side panel's are.
        let more_below = self.scroll.max_offset().y > gpui::px(0.0);
        let root = div()
            .id("statistics")
            .map(crate::window::mirror::text)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, window, _| {
                if matches!(event.keystroke.key.as_str(), "escape" | "enter") {
                    window.remove_window();
                }
            }))
            .size_full()
            .bg(theme.window);
        let root = native::phone_framed(root, t("Statistics"), theme)
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("statistics-body")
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

/// Opens Statistics with `figures`, centred, at its size in the table.
fn open(
    figures: Statistics,
    cx: &mut App,
    then: impl FnOnce(gpui::AnyWindowHandle, &mut App) + 'static,
) {
    if Screens::opening(t("Statistics"), cx) {
        return;
    }
    let (width, height) = native::WindowSize::Statistics.here();
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(t("Statistics").into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let screen = Screen::default();
            Screens::register(window.window_handle(), screen.clone(), true, cx);
            Screens::named(window.window_handle(), "Statistics", cx);
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let view = cx.new(|_| StatisticsWindow {
                figures,
                focus,
                screen,
                scroll: gpui::ScrollHandle::new(),
            });
            cx.new(|cx| gpui_component::Root::new(view, window, cx))
        },
        move |opened, cx| match opened {
            Ok(handle) => then(handle, cx),
            Err(e) => {
                edm_core::note!(error, "edm-gpui: Statistics could not be opened: {e}");
            }
        },
    );
}

impl Downloads {
    /// View › Statistics: the figures of the list as it is now, and of the speeds seen since
    /// EDM opened; brought forward where it is open.
    pub(crate) fn open_statistics(&mut self, cx: &mut Context<Self>) {
        let open_now = cx.windows();
        if let Some(shown) = self
            .windows
            .statistics_window
            .filter(|w| open_now.contains(w))
        {
            let _ = shown.update(cx, |_, window, _| window.activate_window());
            return;
        }
        let figures = Statistics::now(self.rows.iter().map(|r| &**r), &self.status.speeds);
        let me = cx.entity().downgrade();
        cx.defer(move |cx| {
            open(figures, cx, move |handle, cx| {
                let _ = me.update(cx, |me, _| me.windows.statistics_window = Some(handle));
            });
        });
    }
}
