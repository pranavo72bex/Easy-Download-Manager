// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The component gallery (gaps row V26): every control in the forms it has, in one window, so
//! a control is looked at and tested once and not once per dialog. `EDM --gallery` in a debug
//! build opens it alone, with no downloads and no settings; the window tests open it over a
//! window of their own.
//!
//! It shows what the table of sizes (`native::Metrics`) and the controls take as parameters: a
//! button bar wide and compact, a field with each of its parts and each of its kinds, a pop-up of
//! twelve choices (so its search shows), the formatter's full and short forms, both themes by a
//! switch. What only the build chooses (a finger's sizes on a phone) is seen by building it so:
//! the phone's layout on a computer is `--features phone-layout`.

use edm_desktop_base::format::{self, Form};
use edm_desktop_base::i18n::t;
use gpui::{
    div, prelude::*, size, App, Bounds, Context, Entity, SharedString, Window, WindowAppearance,
    WindowBounds, WindowOptions,
};
use gpui_component::input::InputState;

use crate::widgets::native::{self, kind::Kind, Parts};
use crate::widgets::popup;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The words the gallery's pop-up offers: twelve, so it is searchable.
const CHOICES: [&str; 12] = [
    "Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliet",
    "Kilo", "Lima",
];

/// The gallery's view.
pub struct Gallery {
    /// Both themes by a switch.
    dark: bool,
    /// Text, with a hint.
    text: Entity<InputState>,
    /// An address, empty: it offers Paste.
    address: Entity<InputState>,
    /// An address that holds one: it offers Clear.
    filled: Entity<InputState>,
    /// A number whose last try was refused.
    number: Entity<InputState>,
    /// A password.
    secret: Entity<InputState>,
    /// The pop-up's choice.
    chosen: usize,
    focus: gpui::FocusHandle,
    screen: Screen,
}

impl native::CloseButton for Gallery {
    fn close_button(&mut self, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
    }
}

impl Gallery {
    /// Whether the dark theme is on.
    #[cfg(test)]
    pub(crate) fn dark_now(&self) -> bool {
        self.dark
    }

    /// The theme the switch says.
    fn theme(&self) -> Theme {
        Theme::of(if self.dark {
            WindowAppearance::Dark
        } else {
            WindowAppearance::Light
        })
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme();
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let heading = |words: &'static str| native::heading(words, theme, &screen);
        let button = |id: &'static str, words: &'static str, default: bool| {
            native::button(id, t(words).into(), default, theme, &screen).into_any_element()
        };

        let parts = |label: &'static str,
                     kind: Kind,
                     hint: Option<&'static str>,
                     error: Option<&'static str>| Parts {
            kind,
            label: Some(label.into()),
            label_width: 120.0,
            hint: hint.map(Into::into),
            error: error.map(Into::into),
        };
        let field = |input: &Entity<InputState>, name, parts: Parts| {
            native::labelled_field(input, name, &parts, true, theme, &screen, cx)
        };

        let times = [3, 4 * 60 + 5, 5 * 3600 + 120, 2 * 86_400 + 3600]
            .map(std::time::Duration::from_secs)
            .map(|time| {
                format!(
                    "{}  |  {}",
                    format::span_in(time, Form::Full),
                    format::span_in(time, Form::Short)
                )
            })
            .join("   ");

        let root = native::dialog("gallery", "Gallery", theme, cx, window)
            .track_focus(&self.focus)
            .child(
                div()
                    .id("gallery-body")
                    .size_full()
                    .overflow_y_scroll()
                    .child(
                        native::body(theme)
                            .child(
                                native::switch_inline(
                                    "gallery-dark",
                                    "Dark".into(),
                                    self.dark,
                                    theme,
                                    &screen,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.dark = !this.dark;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(heading("Button bar, wide"))
                            .child(div().w(px(520.0)).child(native::buttons_in(
                                false,
                                vec![button("wide-later", "Add for later", false)],
                                vec![
                                    button("wide-cancel", "Cancel", false),
                                    button("wide-ok", "OK", true),
                                ],
                            )))
                            .child(heading("Button bar, compact"))
                            .child(div().w(px(320.0)).child(native::buttons_in(
                                true,
                                vec![button("compact-later", "Later", false)],
                                vec![
                                    button("compact-back", "Back", false),
                                    button("compact-next", "Next", true),
                                ],
                            )))
                            .child(heading("Destructive"))
                            .child(div().child(native::destructive(
                                "gallery-delete",
                                t("Delete").into(),
                                theme,
                                &screen,
                            )))
                            .child(heading("Fields"))
                            .child(field(
                                &self.text,
                                "Note",
                                parts("Text", Kind::Text, Some("Said under the field."), None),
                            ))
                            .child(field(
                                &self.address,
                                "Address",
                                parts("Empty address", Kind::Address, None, None),
                            ))
                            .child(field(
                                &self.filled,
                                "Address",
                                parts("Address", Kind::Address, None, None),
                            ))
                            .child(field(
                                &self.number,
                                "Number",
                                parts("Number", Kind::Number, None, Some("Digits only, please.")),
                            ))
                            .child(field(
                                &self.secret,
                                "Password",
                                parts("Password", Kind::Password, None, None),
                            ))
                            .child(heading("Pop-up"))
                            .child(div().child(popup::button(
                                "gallery-choice",
                                CHOICES[self.chosen].into(),
                                CHOICES.map(SharedString::from).to_vec(),
                                Some(self.chosen),
                                theme,
                                &screen,
                            )))
                            .child(heading("Width class"))
                            .child(screen.label(format!(
                                "{:?}",
                                native::Width::of(f32::from(window.viewport_size().width))
                            )))
                            .child(heading("Times, full and short"))
                            .child(screen.label(times))
                            .child(screen.label(format!(
                                "Yesterday: {}",
                                format::when_in(Some(yesterday()), Form::Short)
                            ))),
                    ),
            )
            .on_action(cx.listener(|this, pick: &popup::Pick, _, cx| {
                if pick.field == "gallery-choice" {
                    this.chosen = pick.index.min(CHOICES.len() - 1);
                    cx.notify();
                }
            }));
        crate::window::safe::kept_clear(root, window)
    }
}

/// A moment on the day before today.
fn yesterday() -> u64 {
    u64::try_from(edm_core::clock::unix_now())
        .unwrap_or(0)
        .saturating_sub(30 * 3600)
}

/// Opens the gallery, centred.
pub(crate) fn open(cx: &mut App) -> Option<gpui::AnyWindowHandle> {
    let bounds = Bounds::centered(None, size(px(720.0), px(900.0)), cx);
    let opened = crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Gallery".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let screen = Screen::default();
            Screens::register(window.window_handle(), screen.clone(), true, cx);
            Screens::named(window.window_handle(), "Gallery", cx);
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let input = |value: &str, cx: &mut App, window: &mut Window| {
                let value = value.to_string();
                cx.new(|cx| {
                    let mut input = InputState::new(window, cx);
                    input.set_value(value, window, cx);
                    input
                })
            };
            let view = cx.new(|cx| Gallery {
                dark: false,
                text: input("Some words", cx, window),
                address: input("", cx, window),
                filled: input("https://example.com/file.zip", cx, window),
                number: input("12x", cx, window),
                secret: cx.new(|cx| InputState::new(window, cx).masked(true)),
                chosen: 0,
                focus,
                screen,
            });
            native::close_is_cancel(&view, window, cx);
            cx.new(|cx| gpui_component::Root::new(view, window, cx))
        },
    );
    match opened {
        Ok(handle) => Some(handle.into()),
        Err(e) => {
            edm_core::note!(error, "edm-gpui: the gallery could not be opened: {e}");
            None
        }
    }
}

/// `EDM --gallery`: the gallery alone, in a debug build, with no queue and no settings read.
#[cfg(debug_assertions)]
pub(crate) fn run(application: impl FnOnce() -> gpui::Application) {
    application()
        .with_assets(crate::assets::Assets)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            native::measure_with(cx);
            if open(cx).is_none() {
                cx.quit();
            }
        });
}
