// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Add URL, a window of its own (B42: work, not a question): the address (a
//! link on the clipboard put in), a sign-in where it needs one, OK and
//! Cancel. What OK does is EDM's (`edm_desktop_base::add_url::decide`, B01
//! and B02); where it sends the address is the main window's
//! (`Downloads::after_add_url`).

use edm_desktop_base::add_url::{decide, Next};
use edm_desktop_base::i18n::t;
use gpui::{
    div, prelude::*, size, App, Bounds, Context, Entity, KeyDownEvent, SharedString, WeakEntity,
    Window, WindowBounds, WindowOptions,
};
use gpui_component::input::{InputEvent, InputState};

use crate::widgets::native;
use crate::widgets::popup::{self, Pick};
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The card's header and footer heights and its sides' padding, drawn over EDM's window (the
/// design spec: 48, 56 and 20).
const CARD_HEAD: f32 = 48.0;
const CARD_FOOT: f32 = 56.0;
const CARD_PAD: f32 = 20.0;

/// The height kept for Add URL's warning, one line of it.
const WARNING_LINE: f32 = 18.0;

/// The Add URL window's view.
pub struct AddUrl {
    view: WeakEntity<Downloads>,
    address: Entity<InputState>,
    login: Entity<InputState>,
    password: Entity<InputState>,
    authorize: bool,
    says: Option<SharedString>,
    /// Addresses added here before, to pick again.
    recent: Vec<String>,
    /// What Clear history forgot, for Undo.
    forgotten: Vec<String>,
    /// Answered: a second Return in the same moment adds nothing.
    done: bool,
    screen: Screen,
    /// Drawn over EDM's window (`window::overlay`), not a window of its own: the desktop's.
    in_window: bool,
}

impl AddUrl {
    /// OK: the address decided on, sent on, or the reason it stays said.
    fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.done {
            return;
        }
        let typed = self.address.read(cx).value().to_string();
        let login = self.login.read(cx).value().to_string();
        let password = self.password.read(cx).value().to_string();
        let Some(view) = self.view.upgrade() else {
            self.close(window, cx);
            return;
        };
        let (settings, rows) = {
            let view = view.read(cx);
            (view.backend.settings(), view.rows.clone())
        };
        let decided = decide(&typed, self.authorize, &login, &password, &settings, &rows);
        if let Next::Says(words) = decided.next {
            self.says = Some(words.into());
            // The address keeps the keyboard, to be put right, chosen: what is typed next
            // replaces it.
            self.address.update(cx, |a, cx| {
                a.focus(window, cx);
                a.select_all(window, cx);
            });
            cx.notify();
            return;
        }
        self.done = true;
        self.close(window, cx);
        let _ = self
            .view
            .update(cx, |view, cx| view.after_add_url(decided, cx));
    }

    /// Cancel, Escape or the close button: nothing added.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.done = true;
        self.close(window, cx);
    }

    /// Add URL gone: its card from over EDM's window, or its own window.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.in_window {
            let _ = self
                .view
                .update(cx, |view, cx| view.close_overlay(window, cx));
        } else {
            window.remove_window();
        }
    }

    /// An address picked from Recent.
    fn pick(&mut self, pick: &Pick, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(url) = self.recent.get(pick.index).cloned() {
            self.address
                .update(cx, |a, cx| a.set_value(url, window, cx));
            self.says = None;
            cx.notify();
        }
    }

    /// Clear history: the Recent list forgotten.
    fn forget(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        match view.read(cx).backend.remember_urls(Vec::new()) {
            Ok(_) => self.forgotten = std::mem::take(&mut self.recent),
            Err(e) => self.says = Some(e.into()),
        }
        cx.notify();
    }

    /// Undo after Clear history: the addresses remembered again.
    fn unforget(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let back = std::mem::take(&mut self.forgotten);
        match view.read(cx).backend.remember_urls(back.clone()) {
            Ok(_) => self.recent = back,
            Err(e) => self.says = Some(e.into()),
        }
        cx.notify();
    }
}

impl AddUrl {
    /// Add URL as a card over EDM's window: its title and ✕ over the form, the buttons in a
    /// quiet footer under a hairline; Escape cancels and Return is Next, as in its window.
    fn card(
        &mut self,
        body: gpui::Div,
        foot: gpui::Div,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let screen = self.screen.clone();
        div()
            .id("add-url")
            .role(gpui::Role::Dialog)
            .aria_label(t("Add URL"))
            .map(crate::window::mirror::text)
            .flex()
            .flex_col()
            .w_full()
            .text_color(theme.text)
            .on_action(cx.listener(|this, pick: &Pick, window, cx| this.pick(pick, window, cx)))
            // Escape and Return are the main window's actions there (Dismiss, Confirm), which
            // pass through the card first on their way from the field that has the keys.
            .on_action(
                cx.listener(|this, _: &crate::window::menus::Dismiss, window, cx| {
                    if !crate::widgets::popup::close_picking_in(window, cx) {
                        this.cancel(window, cx);
                    }
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::window::menus::Confirm, window, cx| {
                    // Return on a control of its own (a switch, Clear history) is that control's.
                    if crate::widgets::native::return_is_default(window, None, cx) {
                        this.ok(window, cx)
                    }
                }),
            )
            .child(
                div()
                    .h(px(CARD_HEAD))
                    .px(px(CARD_PAD))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.separator)
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(screen.label(t("Add URL"))),
                    )
                    .child(
                        div()
                            .id("add-url-close")
                            .role(gpui::Role::Button)
                            .aria_label(t("Close"))
                            .p(px(crate::widgets::space::XS))
                            .rounded(px(crate::widgets::space::CORNER_S))
                            .hover(move |s| s.bg(theme.control))
                            .child(
                                gpui::svg()
                                    .path("icons/close.svg")
                                    .size(px(native::ICON))
                                    .text_color(theme.muted),
                            )
                            .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx))),
                    ),
            )
            .child(div().p(px(CARD_PAD)).child(body))
            .child(
                div()
                    .h(px(CARD_FOOT))
                    .px(px(CARD_PAD))
                    .flex()
                    .items_center()
                    .bg(theme.sidebar)
                    .border_t_1()
                    .border_color(theme.separator)
                    .child(div().w_full().child(foot)),
            )
    }
}

impl AddUrl {
    /// The Recent row (addresses added before, and Clear history) and the Undo line after
    /// Clear history, where there is one of each.
    fn recent_rows(
        &self,
        width: f32,
        theme: Theme,
        screen: &Screen,
        cx: &mut Context<Self>,
    ) -> (Option<gpui::Div>, Option<gpui::Div>) {
        let screen = screen.clone();
        let recent = (!self.recent.is_empty()).then(|| {
            let shown: Vec<SharedString> = self
                .recent
                .iter()
                .map(|u| edm_desktop_base::format::shown_url(u).into())
                .collect();
            // Addresses added here before, to pick again, and a way to
            // forget them.
            native::row(
                Some(t("Recent")),
                width,
                &screen,
                div()
                    .flex()
                    .items_center()
                    .gap(px(native::BUTTON_GAP))
                    // "Choose…" on its face until one is picked: it stood an empty box with an
                    // arrow, saying nothing of what it holds (unslop review on the emulator).
                    .child(popup::button(
                        "recent",
                        t("Choose…").into(),
                        shown,
                        None,
                        theme,
                        &screen,
                    ))
                    .child(
                        native::destructive("forget", t("Clear history").into(), theme, &screen)
                            .on_click(cx.listener(|this, _, _, cx| this.forget(cx))),
                    ),
            )
        });
        // What Clear history forgot, and Undo (it was for good at once).
        let unforget = (!self.forgotten.is_empty()).then(|| {
            native::undo_line(
                "unforget",
                t("History cleared.").to_string(),
                theme,
                &screen,
                cx.listener(|this, _, _, cx| this.unforget(cx)),
            )
        });
        (recent, unforget)
    }
}

impl Render for AddUrl {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance());
        if self.in_window {
            self.screen
                .begin_at(crate::window::overlay::CARD_WIDTH - 2.0 * CARD_PAD);
        } else {
            self.screen.begin_in(window);
        }
        let screen = self.screen.clone();
        let authorize = self.authorize;
        // A form as macOS lays one out: the labels right-aligned in a
        // column of their own, every control in a second.
        let labels = [t("Address"), t("Recent"), t("User name"), t("Password")];
        let width = native::label_width(&labels);
        let (recent, unforget) = self.recent_rows(width, theme, &screen, cx);
        let body = native::body(theme)
            .child(native::row(
                Some(t("Address")),
                width,
                &screen,
                native::field_kind(
                    &self.address,
                    "Address",
                    true,
                    native::kind::Kind::Address,
                    theme,
                ),
            ))
            .children(recent)
            .children(unforget)
            .child(native::row(
                None,
                width,
                &screen,
                native::switch_inline(
                    "authorize",
                    t("Needs a sign-in").into(),
                    authorize,
                    theme,
                    &screen,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.authorize = !this.authorize;
                    cx.notify();
                })),
            ))
            .when(authorize, |d| {
                d.child(native::row(
                    Some(t("User name")),
                    width,
                    &screen,
                    native::field(&self.login, "User name", theme),
                ))
                .child(native::row(
                    Some(t("Password")),
                    width,
                    &screen,
                    native::secret_field(&self.password, "Password", theme),
                ))
            })
            // The warning's line kept whether or not it says anything, so OK stays under
            // the pointer as a warning appears: it moved down a line.
            .child(native::row(
                None,
                width,
                &screen,
                // Its line exactly the room kept: the font's own line was 1.5 points
                // taller on Windows, and OK still moved by that.
                div()
                    .min_h(px(WARNING_LINE))
                    .line_height(px(WARNING_LINE))
                    .child(native::says(
                        "addurl-says",
                        self.says
                            .clone()
                            // A host that copies another in another alphabet's
                            // letters, said as it is typed.
                            .or_else(|| {
                                lookalike_said(&self.address.read(cx).value()).map(Into::into)
                            }),
                        theme,
                        &screen,
                    )),
            ));
        // The default rightmost, Cancel beside it, as on a Mac.
        let foot = native::buttons(
            // Its page of the guide (gaps row E11).
            vec![native::help_button("add-url", theme, &screen).into_any_element()],
            vec![
                native::button("cancel", t("Cancel").into(), false, theme, &screen)
                    .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)))
                    .into_any_element(),
                native::button("ok", t("Next").into(), true, theme, &screen)
                    .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx)))
                    .into_any_element(),
            ],
        );
        if self.in_window {
            return self.card(body, foot, theme, cx).into_any_element();
        }
        let root = crate::widgets::native::dialog("add-url", t("Add URL"), theme, cx, window)
            .on_action(cx.listener(|this, pick: &Pick, window, cx| this.pick(pick, window, cx)))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter"
                    && crate::widgets::native::return_is_default(window, None, cx)
                {
                    this.ok(window, cx);
                }
            }))
            .child(crate::widgets::fit::fitted_with_foot(body, foot, theme));
        crate::window::safe::kept_clear(root, window).into_any_element()
    }
}

/// What is said of an address whose host copies another in letters of another alphabet: its
/// real, `xn--` name. `None` for any other.
pub(crate) fn lookalike_said(url: &str) -> Option<String> {
    edm_core::lookalike::lookalike_host(url.trim()).map(|(_, ascii)| {
        edm_desktop_base::i18n::tf(
            "Look-alike letters from another alphabet: the real name is {}",
            &[&ascii],
        )
    })
}

/// Says an `http://` address to a host on the internet is not encrypted.
pub(crate) fn unencrypted_said(url: &str) -> Option<String> {
    edm_core::is_plain_internet(url).then(|| {
        edm_desktop_base::i18n::t(
            "Not encrypted: anyone on the way can read or change this download",
        )
        .to_string()
    })
}

/// Opens Add URL over the middle of the screen, a link on the clipboard
/// put in its address.
pub fn open(view: WeakEntity<Downloads>, cx: &mut App) {
    // After the update that asked: the main window's view is read.
    cx.defer(move |cx| open_now(view, cx));
}

fn open_now(view: WeakEntity<Downloads>, cx: &mut App) {
    // Asked for again while open: the one open, as it stands.
    if crate::window::screen::bring_named(t("Add URL"), cx) {
        return;
    }
    let Some(downloads) = view.upgrade() else {
        return;
    };
    let recent = edm_desktop_base::add_url::recent(&downloads.read(cx).backend.settings());
    let clipboard = downloads.read(cx).backend.platform.clipboard();
    let clipboard = clipboard
        .and_then(|text| edm_shell::app::links::looks_downloadable(&text))
        .unwrap_or_default();
    // On a computer, a card over EDM's window (the design spec, gaps row D6).
    if !crate::platform::ON_A_PHONE {
        let main = downloads.read(cx).main_window();
        let _ = main.update(cx, |_, window, cx| {
            let opener = window.focused(cx);
            let add = build(view.clone(), recent, clipboard, true, window, cx);
            let screen = add.read(cx).screen.clone();
            let _ = view.update(cx, |downloads, cx| {
                downloads.open_overlay(
                    crate::window::overlay::Overlay {
                        view: add.into(),
                        title: t("Add URL").into(),
                        screen,
                        opener,
                    },
                    window,
                    cx,
                )
            });
        });
        return;
    }
    let (width, height) = crate::widgets::native::WindowSize::AddUrl.here();
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let opened = crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(t("Add URL").into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let add = build(view, recent, clipboard, false, window, cx);
            crate::widgets::native::close_is_cancel(&add, window, cx);
            cx.new(|cx| gpui_component::Root::new(add, window, cx))
        },
    );
    if let Err(e) = opened {
        edm_core::note!(error, "edm-gpui: Add URL could not be opened: {e}");
    }
}

/// Add URL's view and its fields, the clipboard's link put in and chosen, the address field
/// given the keys; `in_window` drawn over EDM's window rather than in a window of its own,
/// whose words it then records as its own window's.
fn build(
    view: WeakEntity<Downloads>,
    recent: Vec<String>,
    clipboard: String,
    in_window: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<AddUrl> {
    let address = cx.new(|cx| {
        let mut a = InputState::new(window, cx).placeholder("https://");
        if !clipboard.is_empty() {
            a.set_value(clipboard.clone(), window, cx);
        }
        a
    });
    let login = cx.new(|cx| InputState::new(window, cx));
    let password = cx.new(|cx| InputState::new(window, cx).masked(true));
    // The link it was opened with is selected, so a link pasted or typed replaces it rather
    // than joining it.
    address.update(cx, |a, cx| {
        a.focus(window, cx);
        a.select_all(window, cx);
    });
    let screen = Screen::default();
    if !in_window {
        Screens::register(window.window_handle(), screen.clone(), true, cx);
    }
    cx.new(|cx| {
        // Return in a field is OK; what was said of the last address goes when it is changed
        // (the error stayed under a good one).
        for input in [&address, &login, &password] {
            cx.subscribe_in(
                input,
                window,
                |this: &mut AddUrl, _, event, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.ok(window, cx),
                    InputEvent::Change if this.says.take().is_some() => cx.notify(),
                    _ => {}
                },
            )
            .detach();
        }
        AddUrl {
            view,
            address: address.clone(),
            login,
            password,
            authorize: false,
            says: None,
            recent,
            forgotten: Vec::new(),
            done: false,
            screen,
            in_window,
        }
    })
}

impl crate::widgets::native::CloseButton for AddUrl {
    fn close_button(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel(window, cx);
    }
}
