// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Add numbered series, a window of its own: an address with a * where the
//! number or letter changes, the range and how many digits each number has;
//! every address the series makes listed before anything is fetched; Start
//! now and Add for later. The series is EDM's (`edm_shell::lists::series`),
//! the reasons it cannot be made too
//! (`edm_desktop_base::project::series_error`).

use edm_core::{AddOptions, MAIN_QUEUE};
use edm_desktop_base::i18n::{t, tn};
use gpui::{
    div, prelude::*, size, uniform_list, App, Bounds, Context, Entity, SharedString, WeakEntity,
    Window, WindowBounds, WindowOptions,
};
use gpui_component::input::{InputEvent, InputState};

use crate::widgets::native;
use crate::widgets::popup::{self, Pick};
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// How many of the series' addresses show at once; the rest scroll.
const SHOWN: usize = 6;
/// One listed address's height.
const LINE: f32 = 16.0;

/// The window's view.
pub struct Series {
    view: WeakEntity<Downloads>,
    template: Entity<InputState>,
    from: Entity<InputState>,
    to: Entity<InputState>,
    /// How many digits each number is padded to; 0 leaves it as it is.
    digits: usize,
    /// What a press of Start now or Add for later said; it stands only
    /// until the address or the range is changed.
    says: Option<SharedString>,
    done: bool,
    screen: Screen,
}

impl Series {
    /// The series as typed: its addresses, or why there are none.
    fn made(&self, cx: &App) -> Result<Vec<String>, edm_shell::lists::SeriesError> {
        edm_shell::lists::series(
            &self.template.read(cx).value(),
            &self.from.read(cx).value(),
            &self.to.read(cx).value(),
            self.digits,
        )
    }

    /// Start now, or Add for later (`later`): the series added.
    fn add(&mut self, later: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.done || self.template.read(cx).value().trim().is_empty() {
            return;
        }
        let urls = match self.made(cx) {
            Ok(urls) => urls,
            Err(e) => {
                self.says = Some(edm_desktop_base::project::series_error(e).into());
                cx.notify();
                return;
            }
        };
        let with = AddOptions {
            later,
            queue: if later {
                MAIN_QUEUE.into()
            } else {
                String::new()
            },
            ..AddOptions::default()
        };
        let Some(view) = self.view.upgrade() else {
            window.remove_window();
            return;
        };
        match view.update(cx, |view, cx| view.add(urls, with, cx)) {
            Ok(n) => {
                self.done = true;
                window.remove_window();
                view.update(cx, |view, cx| {
                    view.say(tn(
                        "Added {} download.||Added {} downloads.",
                        n as u64,
                        &[&n],
                    ));
                    cx.notify();
                });
            }
            Err(e) => {
                self.says = Some(e.into());
                cx.notify();
            }
        }
    }

    fn cancel(&mut self, window: &mut Window) {
        self.done = true;
        window.remove_window();
    }

    /// Digits picked.
    fn pick(&mut self, pick: &Pick, cx: &mut Context<Self>) {
        if pick.field == "digits" {
            self.digits = pick.index;
            self.says = None;
            cx.notify();
        }
    }
}

impl Render for Series {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance(), crate::window::theme::Look::System);
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let template = self.template.read(cx).value().to_string();
        let typed = !template.trim().is_empty()
            && !self.from.read(cx).value().trim().is_empty()
            && !self.to.read(cx).value().trim().is_empty();
        // One line, its room kept whether or not it says anything, so the
        // window does not jump as it starts to; nothing said of the range
        // until both its ends are typed.
        let made = self.made(cx);
        let (line, warning): (String, bool) = match (&self.says, &made) {
            (Some(says), _) => (says.to_string(), true),
            (None, Ok(urls)) => match urls.first() {
                Some(first) => (
                    tn(
                        "{} address: {}||{} addresses, the first {}",
                        urls.len() as u64,
                        &[&urls.len(), first],
                    ),
                    false,
                ),
                None => (String::new(), false),
            },
            (None, Err(e)) if typed => (edm_desktop_base::project::series_error(*e).into(), true),
            (None, Err(_)) => (String::new(), false),
        };
        let listed = made.unwrap_or_default();
        let addressed = !template.trim().is_empty();
        let labels = [t("Address with *"), t("From")];
        let width = native::label_width(&labels);
        let digits: Vec<SharedString> = (0..=9).map(|d| d.to_string().into()).collect();
        let root = crate::widgets::native::dialog("series", t("Add numbered series"), theme, cx, window)
            .on_action(cx.listener(|this, pick: &Pick, _, cx| this.pick(pick, cx)))
            .child(crate::widgets::fit::fitted_with_foot(
                native::body(theme)
                    .child(screen.label(t(
                        "Put * where the number or letter changes, as in example.com/photo*.jpg",
                    )))
                    .child(native::row(
                        Some(labels[0]),
                        width,
                        &screen,
                        native::field_kind(&self.template, "Address with *", true, native::kind::Kind::Address, theme),
                    ))
                    .child(native::row(
                        Some(labels[1]),
                        width,
                        &screen,
                        div()
                            .flex()
                            .items_center()
                            .gap(px(native::LABEL_GAP))
                            .child(div().w(px(crate::widgets::native::NUMBER_FIELD)).child(native::field(&self.from, "From", theme)))
                            .child(screen.label(t("To")))
                            .child(div().w(px(crate::widgets::native::NUMBER_FIELD)).child(native::field(&self.to, "To", theme)))
                            .child(
                                div()
                                    .id("digits-label")
                                    .child(screen.label(t("Digits")))
                                    .tooltip(|window, cx| {
                                        gpui_component::tooltip::Tooltip::new(SharedString::from(t(
                                            "How many digits each number has: 3 makes 7 into 007; 0 leaves it as it is",
                                        )))
                                        .build(window, cx)
                                    }),
                            )
                            .child(popup::button(
                                "digits",
                                self.digits.to_string().into(),
                                digits,
                                Some(self.digits),
                                theme,
                                &screen,
                            )),
                    ))
                    // Every address the series makes, so a wrong padding or
                    // end is seen before anything is fetched; its room kept
                    // whether or not there is a list yet, only the rows in
                    // view drawn.
                    .child(addresses(listed, theme, &screen))
                    // How many it makes, or what is wrong with the range, under the list it
                    // speaks of, its room kept so the buttons do not move: between the fields
                    // and the list it stood as an empty band until a series was typed.
                    .child(
                        div()
                            .mt(px(-native::HINT_PULL))
                            .h(px(native::SMALL_TEXT + 6.0))
                            .child(native::note(
                                line,
                                if warning { theme.warning } else { theme.muted },
                                &screen,
                            )),
                    ),
                // Greyed until there is an address to make a series of;
                // with one, a press says what is wrong with the range.
                native::buttons(
                    // Its page of the guide first, as every dialog's foot has.
                    vec![
                        native::help_button("numbered-series", theme, &screen)
                            .into_any_element(),
                        native::enabled(
                            addressed,
                            native::button(
                                "later",
                                t("Add for later").into(),
                                false,
                                theme,
                                &screen,
                            )
                            .on_click(cx.listener(|this, _, window, cx| this.add(true, window, cx))),
                        )
                        .into_any_element()],
                    vec![
                        native::button("cancel", t("Cancel").into(), false, theme, &screen)
                            .on_click(cx.listener(|this, _, window, _| this.cancel(window)))
                            .into_any_element(),
                        native::enabled(
                            addressed,
                            native::button("start", t("Start now").into(), true, theme, &screen)
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.add(false, window, cx)),
                                ),
                            )
                            .into_any_element(),
                    ],
                ),
                theme,
            ));
        crate::window::safe::kept_clear(root, window)
    }
}

/// Every address the series makes (`listed`), so a wrong padding or end is seen before anything is
/// fetched; its room kept whether or not there is a list yet, only the rows in view drawn.
fn addresses(listed: Vec<String>, theme: Theme, screen: &Screen) -> impl IntoElement {
    let count = listed.len();
    div()
        .h(px(LINE * SHOWN as f32 + 8.0))
        .rounded(px(native::RADIUS))
        .border_1()
        .border_color(theme.separator)
        .bg(theme.background)
        .p(px(space::XS))
        .when(listed.is_empty(), |d| {
            d.child(native::note(
                t("Each address the series makes is listed here."),
                theme.muted,
                screen,
            ))
        })
        .when(!listed.is_empty(), |d| {
            let screen = screen.clone();
            d.child(
                uniform_list("series-addresses", count, move |range, _, cx| {
                    let mono = crate::widgets::native::mono(cx);
                    range
                        .map(|i| {
                            div()
                                .h(px(LINE))
                                .w_full()
                                .font_family(mono.clone())
                                .text_size(px(native::SMALL_TEXT))
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(screen.label(listed[i].clone()))
                        })
                        .collect()
                })
                .size_full(),
            )
        })
}

/// Opens Add numbered series.
pub fn open(view: WeakEntity<Downloads>, cx: &mut App) {
    cx.defer(move |cx| {
        // Asked for again while open: the one open, as it stands.
        if crate::window::screen::bring_named(t("Add numbered series"), cx) {
            return;
        }
        let (width, height) = crate::widgets::native::WindowSize::Series.here();
        let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
        crate::window::screen::open_window(
            cx,
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(t("Add numbered series").into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let screen = Screen::default();
                Screens::register(window.window_handle(), screen.clone(), true, cx);
                let template = cx.new(|cx| InputState::new(window, cx).placeholder("https://"));
                let from = cx.new(|cx| InputState::new(window, cx));
                let to = cx.new(|cx| InputState::new(window, cx));
                template.update(cx, |t, cx| t.focus(window, cx));
                let series = cx.new(|cx| {
                    // Return is Start now; a change takes back what a press
                    // said, and the count and list follow what is typed.
                    for input in [&template, &from, &to] {
                        cx.subscribe_in(
                            input,
                            window,
                            |this: &mut Series, _, event, window, cx| match event {
                                InputEvent::PressEnter { .. } => this.add(false, window, cx),
                                InputEvent::Change => {
                                    this.says = None;
                                    cx.notify();
                                }
                                _ => {}
                            },
                        )
                        .detach();
                    }
                    Series {
                        view,
                        template,
                        from,
                        to,
                        digits: 0,
                        says: None,
                        done: false,
                        screen,
                    }
                });
                crate::widgets::native::close_is_cancel(&series, window, cx);
                cx.new(|cx| gpui_component::Root::new(series, window, cx))
            },
            move |opened, _| {
                if let Err(e) = opened {
                    edm_core::note!(
                        error,
                        "edm-gpui: Add numbered series could not be opened: {e}"
                    );
                }
            },
        );
    });
}

impl crate::widgets::native::CloseButton for Series {
    fn close_button(&mut self, window: &mut Window, _: &mut Context<Self>) {
        self.cancel(window);
    }
}
