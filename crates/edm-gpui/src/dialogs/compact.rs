// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The small progress window for one download: its speed graph, the percent
//! line, the resume/stop button, beside the list. Off unless Options turns
//! it on.

use edm_core::{Id, State};
use edm_core::Entry;
use edm_desktop_base::format;
use edm_desktop_base::i18n::{t, tf};
use gpui::{
    div, font::FontWeight, font_features, prelude::*, size, App, Bounds, FontWeight as _,
    SharedString, Window, WindowBounds, WindowOptions,
};

use crate::widgets::native;
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// How long a speed is kept, one taken a second.
const KEPT: std::time::Duration = std::time::Duration::from_secs(60);

/// The speeds of download `of`, the oldest first, each with when it was taken.
struct Speeds {
    /// What this dialog is showing for.
    of: Option<Id>,
    /// One a second at most.
    speeds: std::collections::VecDeque<(std::time::Instant, f64)>,
}

impl Speeds {
    fn sample(&mut self, of: Option<Id>, row: &Entry) {
        if Some(row.id) != self.of {
            self.of = Some(row.id);
            self.speeds.clear();
        }
        let speed = if row.state == State::Running {
            row.progress.speed
        } else {
            0.0
        };
        keep(&mut self.speeds, std::time::Instant::now(), speed);
    }
}

/// `speed` kept as taken at `now`, one a second at most, and those too old let go: by age, not
/// by count.
fn keep(speeds: &mut std::collections::VecDeque<(std::time::Instant, f64)>, now: std::time::Instant, speed: f64) {
    let last = speeds.back().map(|(at, _)| now.duration_since(*at));
    if last.is_some_and(|d| d <= std::time::Duration::from_secs(1)) {
        return;
    }
    speeds.retain(|(at, _)| now.duration_since(*at) < KEPT);
    speeds.push_back((now, speed));
}

/// The speeds as a filled line, the newest at the end, the tallest as high as the space.
fn graph(speeds: Vec<(std::time::Instant, f64)>, colour: gpui::Rgba) -> impl IntoElement {
    use gpui::{canvas, px, paint, repaint_when};
    let most = speeds.iter().map(|(_, s)| *s).fold(0.0, f64::max);
    let Some((_, _)) = speeds.last().filter(|_| speeds.len() > 1 && most > 0.0) else {
        return div().into_any_element();
    };
    let points: Vec<_> = speeds
        .iter()
        .map(|(at, s)| {
            let x = (at.duration_since(speeds.front().unwrap().0).as_secs_f64()
                / KEPT.as_secs_f64())
                .min(1.0);
            let y = (*s / most).min(1.0);
            (x, y)
        })
        .collect();
    let paint = |bounds: gpui::Bounds<gpui::Pixels>, _device: &mut gpui::Display, _theme: &gpui::Theme| {
        let mut g = gpui::Graphics::new(_device).unchecked();
        let w = bounds.size.width as f64;
        let h = bounds.size.height as f64;
        let zero = gpui::point(gpui::px(0.0), gpui::px(h));
        let top = gpui::point(gpui::px(w), gpui::px(0.0));
        paint(&mut g, bounds.rect(), colour, repaint_when::Never)?;
        let path = gpui::Path::new(_device, &[(zero, top)]);
        let mut stroke = gpui::Stroke::new(gpui::px(2.0));
        stroke.line_cap(gpui::LineCap::Round);
        stroke.line_join(gpui::LineJoin::Round);
        _device.stroke_path(&path, &stroke, colour.into());
        for window in points.windows(2) {
            let a = gpui::point(gpui::px(window[0].0 as f32 * w), gpui::px(window[0].1 as f32 * h));
            let b = gpui::point(gpui::px(window[1].0 as f32 * w), gpui::px(window[1].1 as f32 * h));
            let seg = gpui::Path::new(_device, &[a, b]);
            _device.stroke_path(&seg, &stroke, colour.into());
        }
        Ok(())
    };
    canvas(paint, |_, _, _, _| {})
        .flex_grow(1.0)
        .min_h_0()
        .w_full()
}

/// Opens the small progress window, without taking the keys from what the person is typing in.
pub fn open(
    view: WeakEntity<Downloads>,
    cx: &mut App,
    then: impl FnOnce(gpui::AnyWindowHandle, &mut App) + 'static,
) {
    let Some(downloads) = view.upgrade() else {
        return;
    };
    // The same whichever download it is for, so two begun together open one window; its first
    // frame puts the name in.
    let title = tf("Download progress — {}", &[&""]);
    let title = title.trim_matches([' ', '—']).to_string();
    if Screens::opening(&title, cx) {
        return;
    }
    let (width, height) = native::WindowSize::Compact.here();
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(title.into()),
                ..Default::default()
            }),
            focus: false,
            is_resizable: true,
            window_min_size: Some(size(px(300.0), px(220.0))),
            ..Default::default()
        },
        move |window, cx| {
            let screen = Screen::default();
            Screens::register(window.window_handle(), screen.clone(), true, cx);
            // Its title starts with how far the download is.
            Screens::named(window.window_handle(), "Download progress", cx);
            let compact = cx.new(|cx| {
                cx.observe(&downloads, |this: &mut Compact, downloads, cx| {
                    let row = match downloads.compact_row() {
                        Some(row) => row,
                        None => return,
                    };
                    if Some(row.id) != this.of {
                        this.of = Some(row.id);
                        this.speeds.clear();
                    }
                    let speed = if row.state == State::Running {
                        row.progress.speed
                    } else {
                        0.0
                    };
                    keep(&mut this.speeds, std::time::Instant::now(), speed);
                    cx.notify();
                })
                .detach();
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                Compact {
                    view,
                    speeds: VecDeque::new(),
                    of: None,
                    screen,
                    focus,
                    next: cx.focus_handle().tab_index(0).tab_stop(true),
                }
            });
            native::close_is_cancel(&compact, window, cx);
            cx.new(|cx| gpui_component::Root::new(compact, window, cx))
        },
        |opened, cx| match opened {
            Ok(handle) => then(handle, cx),
            Err(e) => {
                edm_core::note!(
                    error,
                    "edm-gpui: the progress window could not be opened: {e}"
                )
            }
        },
    );
}

struct Compact {
    view: WeakEntity<Downloads>,
    speeds: std::collections::VecDeque<(std::time::Instant, f64)>,
    of: Option<Id>,
    screen: Screen,
    focus: gpui::FocusHandle,
    next: gpui::FocusHandle,
}

impl native::CloseButton for Compact {
    fn close_button(&mut self, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
    }
}

impl Render for Compact {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = window.appearance().into();
        let theme = Theme::of(window.appearance(), look);
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let Some(view) = self.view.upgrade() else {
            return div().into_any_element();
        };
        let view = view.read(cx);
        let Some(row) = view.compact_row().cloned() else {
            return div().size_full().bg(theme.window).into_any_element();
        };
        let name = edm_shell::app::names::name_of(&row);
        let p = &row.progress;
        let percent = edm_desktop_base::progress::percent_of(p.downloaded, p.total);
        let title = tf("Download progress — {}", &[&name]);
        crate::window::screen::set_title(
            window,
            &match percent {
                Some(n) => format!("{n}% {title}"),
                None => title.clone(),
            },
            cx,
        );
        let running = view.running_rows();
        let going = row.state == State::Running;
        let now = if going {
            let mut words = vec![format::rate(p.speed)];
            words.extend(p.eta.map(|eta| tf("{} left", &[&format::span(eta)])));
            words.join(" · ")
        } else {
            edm_desktop_base::rows::status_of(&row)
        };
        let fetched = match p.total {
            Some(total) => format!("{} / {}", format::bytes(p.downloaded), format::bytes(total)),
            None => format::bytes(p.downloaded),
        };
        let shares = crate::window::table::shares(&row);
        let paused = row.state == State::Paused;
        let icon = if let Some(kind) = row.category {
            let (path, colour) = crate::window::list::rowline::kind_picture(Some(kind), theme);
            div()
                .flex_none()
                .w_px(px(22.0))
                .h_px(px(22.0))
                .child(gpui::image(path.into(), colour).into_any_element())
        } else {
            div()
        };

        let line = || {
            div()
                .flex()
                .map(crate::window::mirror::row)
                .items_center()
                .justify_between()
                .gap(px(space::M))
        };
        native::dialog("compact", title, theme, cx, window)
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .child(
                native::body(theme)
                    .flex_1()
                    .min_h_0()
                    .child(
                        line()
                            .child(
                                icon
                                    .when(row.category.is_some(), |d| d)
                                    .flex_1(),
                            )
                            .child(
                                native::cut("name", name, true, &screen)
                                    .flex_1()
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .when(running.len() > 1, |d| {
                                d.child(
                                    native::button(
                                        "next",
                                        format!("{} / {} ›", 1 + running.len(), running.len()).into(),
                                        false,
                                        theme,
                                        &screen,
                                    )
                                    .track_focus(&self.next)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let _ = this
                                            .view
                                            .update(cx, |view, cx| view.next_compact(cx));
                                    })),
                                )
                            }),
                    )
                    .child(
                        line()
                            .font_features(native::figures())
                            .children(percent.map(|n| {
                                div()
                                    .text_size(px(native::FIGURE_TEXT))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(screen.label(format!("{n}%")))
                            }))
                            .child(screen.label(now)),
                    )
                    .child(
                        div()
                            .flex()
                            .map(crate::window::mirror::row)
                            .gap(px(space::XXS))
                            .children(shares.into_iter().map(|share| {
                                div()
                                    .flex_1()
                                    .h(px(16.0))
                                    .rounded(px(3.0))
                                    .bg(crate::window::table::block_colour(share))
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .border_b_1()
                            .border_color(theme.separator)
                            .child(graph(
                                self.speeds.iter().copied().collect(),
                                crate::window::table::block_colour(1.0),
                            )),
                    )
                    .child(
                        line()
                            .child(
                                div()
                                    .text_size(px(native::SMALL_TEXT))
                                    .text_color(theme.muted)
                                    .font_features(native::figures())
                                    .child(screen.label(fetched)),
                            )
                            .child(
                                native::button(
                                    "stop",
                                    t(if paused { "Resume" } else { "Stop" }).into(),
                                    false,
                                    theme,
                                    &screen,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.stop_or_resume(cx))),
                            ),
                    ),
            )
            .into_any_element()
    }
}

impl Compact {
    fn stop_or_resume(&mut self, cx: &mut Context<Self>) {
        let _ = self.view.update(cx, |view, cx| {
            view.compact_stop_or_resume(cx);
        });
    }
}
