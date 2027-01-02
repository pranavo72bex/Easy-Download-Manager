// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The small progress window (issue 416): one download's name, how far it is, its slices and
//! its speed over the last minute, resizable, beside the list. Off unless Options turns it on.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use edm_core::{Id, State};
use edm_desktop_base::format;
use edm_desktop_base::i18n::{t, tf};
use edm_shell::app::rules::GoOn;
use gpui::{
    canvas, div, point, prelude::*, size, svg, App, Bounds, Context, FontWeight, WeakEntity,
    Window, WindowBounds, WindowOptions,
};

use crate::widgets::{native, space};
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::sizes;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// How long a speed is kept, one taken a second.
const KEPT: Duration = Duration::from_secs(60);

pub struct Compact {
    view: WeakEntity<Downloads>,
    /// The speeds of download `of`, the oldest first, each with when it was taken.
    speeds: VecDeque<(Instant, f64)>,
    of: Option<Id>,
    screen: Screen,
    focus: gpui::FocusHandle,
    /// The keys on the button to the next download.
    next: gpui::FocusHandle,
}

impl Compact {
    fn sample(&mut self, view: &Downloads) {
        let Some(row) = view.compact_row() else {
            return;
        };
        if self.of != Some(row.id) {
            self.of = Some(row.id);
            self.speeds.clear();
        }
        let speed = if row.state == State::Running {
            row.progress.speed
        } else {
            0.0
        };
        keep(&mut self.speeds, Instant::now(), speed);
    }

    /// Keeps the window above every other one, or no longer, and says so if it cannot.
    fn pin(&mut self, window: &Window, cx: &mut Context<Self>) {
        let _ = self.view.update(cx, |view, cx| {
            let above = !sizes::compact_on_top(cx);
            match crate::platform::syswindow::keep_above(window, above) {
                Ok(()) => sizes::set_compact_on_top(above, cx),
                Err(e) => view.say(e.to_string()),
            }
            cx.notify();
        });
    }

    /// Stop, or Resume: asked first where the schedule holds it.
    fn stop_or_resume(&mut self, cx: &mut Context<Self>) {
        let _ = self.view.update(cx, |view, cx| {
            let Some(row) = view.compact_row() else {
                return;
            };
            let id = row.id;
            if row.state != State::Paused {
                view.later_then_read(move |backend| backend.pause(id), cx);
            } else if matches!(
                edm_shell::app::rules::go_on(&row.state, row.paused_by_schedule),
                GoOn::Held
            ) {
                view.ask_outside(vec![id], cx);
            } else {
                view.later_then_read(move |backend| backend.resume(id), cx);
            }
            cx.notify();
        });
    }
}

/// `speed` kept as taken at `now`, one a second at most, and those too old let go: by age, not
/// by count, as none is taken while every download is stopped.
fn keep(speeds: &mut VecDeque<(Instant, f64)>, now: Instant, speed: f64) {
    let last = speeds.back().map(|(at, _)| now.duration_since(*at));
    if last.is_some_and(|age| age < Duration::from_secs(1)) {
        return;
    }
    speeds.retain(|(at, _)| now.duration_since(*at) < KEPT);
    speeds.push_back((now, speed));
}

/// The speeds as a filled line, the newest at the end, the tallest as high as the space.
fn graph(speeds: Vec<(Instant, f64)>, colour: gpui::Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let most = speeds.iter().map(|(_, s)| *s).fold(0.0, f64::max);
            let Some((newest, _)) = speeds.last().filter(|_| speeds.len() > 1 && most > 0.0) else {
                return;
            };
            let bottom = bounds.bottom();
            let points: Vec<_> = speeds
                .iter()
                .map(|(at, s)| {
                    let age = newest.duration_since(*at).as_secs_f32() / KEPT.as_secs_f32();
                    point(
                        bounds.right() - bounds.size.width * age,
                        bottom - bounds.size.height * (0.95 * s / most) as f32,
                    )
                })
                .collect();
            let mut line = gpui::PathBuilder::stroke(px(1.5));
            let mut area = gpui::PathBuilder::fill();
            area.move_to(point(points[0].x, bottom));
            for (i, p) in points.iter().enumerate() {
                area.line_to(*p);
                if i == 0 {
                    line.move_to(*p);
                } else {
                    line.line_to(*p);
                }
            }
            area.line_to(point(bounds.right(), bottom));
            area.close();
            if let Ok(area) = area.build() {
                window.paint_path(area, colour.opacity(0.18));
            }
            if let Ok(line) = line.build() {
                window.paint_path(line, colour);
            }
        },
    )
    .size_full()
}

/// How much of each of the download's parts is done.
fn parts(shares: Vec<f32>) -> impl IntoElement {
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
        }))
}

impl Compact {
    /// The button that keeps this window over other programs' (issue 416), lit while it does.
    fn pin_button(&self, on: bool, theme: Theme, cx: &Context<Self>) -> gpui::AnyElement {
        let words = t("Always on top");
        let (face, ink) = if on {
            (theme.accent, theme.on_accent)
        } else {
            (theme.control, theme.text)
        };
        div()
            .id("on-top")
            .tab_index(0)
            .focus_visible(move |s| s.border_2().border_color(theme.ring(on)))
            .flex_none()
            .size(px(24.0))
            .mx(px(space::S))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(face)
            .hover(move |b| b.bg(theme.answering(face, crate::window::theme::HOVERED)))
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(words).build(window, cx)
            })
            // Its own click: not the bar's, whose press moves the window.
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| this.pin(window, cx)))
            .child(self.screen.mark(
                words,
                svg().path("icons/pin.svg").size(px(16.0)).text_color(ink),
            ))
            .into_any_element()
    }
}

fn category_icon(row: &edm_core::Entry, theme: Theme) -> impl IntoElement {
    let kind = edm_shell::app::names::kind_of(row);
    let (path, colour) = crate::window::list::rowline::kind_picture(kind, theme);
    svg()
        .path(path)
        .size(px(22.0))
        .flex_none()
        .text_color(colour)
}

impl Compact {
    /// In EDM's title bar where it draws one, otherwise beside the name.
    fn pin_controls(
        &self,
        on: bool,
        theme: Theme,
        window: &Window,
        cx: &Context<Self>,
    ) -> (Option<gpui::AnyElement>, Option<gpui::AnyElement>) {
        let pin = crate::platform::syswindow::can_keep_above(window)
            .then(|| self.pin_button(on, theme, cx));
        if native::draws_bar(window) {
            (pin, None)
        } else {
            (None, pin)
        }
    }
}

impl Render for Compact {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::for_window(window, cx);
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let Some(view) = self.view.upgrade() else {
            return div().into_any_element();
        };
        let view = view.read(cx);
        let Some(row) = view.compact_row().cloned() else {
            return div().size_full().bg(theme.window).into_any_element();
        };
        let running = view.running_rows();
        let on = sizes::compact_on_top(cx);
        let at = running.iter().position(|r| r.id == row.id);
        let several = running.len() > usize::from(at.is_some());
        // The button goes with the second download: the window takes its keys back, for Escape.
        if !several && self.next.is_focused(window) {
            window.focus(&self.focus, cx);
        }
        let place = match at {
            Some(at) => format!("{} / {} ›", at + 1, running.len()),
            None => "›".into(),
        };

        let name = edm_shell::app::names::name_of(&row);
        let p = &row.progress;
        let percent = edm_desktop_base::progress::percent_text(p.downloaded, p.total);
        let going = row.state == State::Running;
        // The status as the list says it, up to what follows its first word or words: how far a
        // stopped one got stands below.
        let status = edm_desktop_base::rows::status_of(&row);
        let (word, more) = status.split_once(" · ").unwrap_or((&status, ""));
        let title = tf(
            "Download progress — {}",
            &[&if going { t("Downloading") } else { word }],
        );
        crate::window::screen::set_title(
            window,
            &match &percent {
                Some(n) => format!("{n} {title}"),
                None => title.clone(),
            },
            cx,
        );
        let now = if going {
            let mut words = vec![format::rate(p.speed)];
            words.extend(p.eta.map(|eta| tf("{} left", &[&format::span(eta)])));
            words.join(" · ")
        } else {
            beside_percent(more).to_string()
        };
        let fetched = match p.total {
            Some(total) => format!("{} / {}", format::bytes(p.downloaded), format::bytes(total)),
            None => format::bytes(p.downloaded),
        };
        let paused = row.state == State::Paused;
        let icon = category_icon(&row, theme);
        let (in_bar, beside) = self.pin_controls(on, theme, window, cx);

        let line = || {
            div()
                .flex()
                .map(crate::window::mirror::row)
                .items_center()
                .justify_between()
                .gap(px(space::M))
        };
        native::dialog_pinned("compact", title, in_bar, theme, cx, window)
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .child(
                native::body(theme)
                    .flex_1()
                    .min_h_0()
                    .child(
                        line()
                            .child(icon)
                            .child(
                                native::cut("name", name, true, &screen)
                                    .flex_1()
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .when(several, |d| {
                                d.child(
                                    native::button("next", place.into(), false, theme, &screen)
                                        .track_focus(&self.next)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let _ = this
                                                .view
                                                .update(cx, |view, cx| view.next_compact(cx));
                                        })),
                                )
                            })
                            .children(beside),
                    )
                    .child(
                        line()
                            .font_features(native::figures())
                            .children(percent.map(|n| {
                                div()
                                    .text_size(px(native::FIGURE_TEXT))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(screen.label(n))
                            }))
                            .child(screen.label(now)),
                    )
                    .child(parts(crate::window::table::shares(&row)))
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
    let least = size(px(300.0), px(220.0));
    let mut wanted =
        sizes::left(sizes::COMPACT, Some(least), cx).unwrap_or(size(px(width), px(height)));
    if let Some(display) = cx.primary_display() {
        wanted = wanted.min(&display.bounds().size);
    }
    let bounds = Bounds::centered(None, wanted, cx);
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
            window_min_size: Some(least),
            ..Default::default()
        },
        move |window, cx| {
            let screen = Screen::default();
            Screens::register(window.window_handle(), screen.clone(), true, cx);
            // Its title starts with how far the download is.
            Screens::named(window.window_handle(), "Download progress", cx);
            let compact = cx.new(|cx| {
                cx.observe(&downloads, |this: &mut Compact, downloads, cx| {
                    this.sample(downloads.read(cx));
                    cx.notify();
                })
                .detach();
                if sizes::compact_on_top(cx) {
                    // Once it is on the screen: a window manager ignores it before.
                    window.on_next_frame(|window, _| {
                        let _ = crate::platform::syswindow::keep_above(window, true);
                    });
                }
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
            sizes::watch(sizes::COMPACT, wanted, &compact, window, cx);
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

/// What of a status stands beside the percentage: nothing of "Stopped · 64%".
fn beside_percent(more: &str) -> &str {
    let percent = more
        .strip_suffix('%')
        .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
    if percent {
        ""
    } else {
        more
    }
}

impl native::CloseButton for Compact {
    fn close_button(&mut self, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_percentage_is_left_out_of_the_status() {
        assert_eq!(beside_percent("64%"), "");
        for kept in ["starts 23:00", "attempt 2 of 10", "disk 64%", ""] {
            assert_eq!(beside_percent(kept), kept);
        }
    }

    #[test]
    fn the_graph_keeps_a_minute_of_speeds_across_a_long_stop() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut speeds = VecDeque::new();
        for half in 0..180 {
            keep(&mut speeds, at(half * 500), 5.0);
        }
        assert_eq!(speeds.len(), 60, "one a second, for a minute");
        // Stopped at 89 s for 40 s: only what is still within the minute stays.
        keep(&mut speeds, at(129_000), 7.0);
        assert_eq!(speeds.front(), Some(&(at(70_000), 5.0)));
        // Stopped for five minutes: nothing from before is left.
        keep(&mut speeds, at(429_000), 9.0);
        assert_eq!(speeds, [(at(429_000), 9.0)]);
    }
}
