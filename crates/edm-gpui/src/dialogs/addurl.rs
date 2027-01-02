// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Add URL, a window of its own (B42: work, not a question): the address (a
//! link on the clipboard put in), a sign-in where it needs one, OK and
//! Cancel. What OK does is EDM's (`edm_desktop_base::add_url::decide`, B01
//! and B02); where it sends the address is the main window's
//! (`Downloads::after_add_url`).

use edm_core::connectors::rpc::Choice;
use edm_desktop_base::add_url::{decide, Next};
use edm_desktop_base::i18n::{t, tf};
use edm_shell::app::lookups::connector_choices;
use gpui::{div, prelude::*, App, Context, Entity, KeyDownEvent, SharedString, WeakEntity, Window};
use gpui_component::input::{InputEvent, InputState};

use crate::dialogs::details::quality_chip;
use crate::widgets::native;
use crate::widgets::popup::{self, Pick};
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The height of one line of Add URL's warning; two are kept, as most wrap once.
const WARNING_LINE: f32 = 18.0;

/// How long typing rests before a connector is asked about the address.
const TYPING_RESTS: std::time::Duration = std::time::Duration::from_millis(400);

/// A form as macOS lays one out: the labels right-aligned in a column of their own, this wide, and
/// every control in a second.
fn labels_width() -> f32 {
    native::label_width(&[
        t("Address"),
        t("Recent"),
        t("User name"),
        t("Password"),
        t("Quality"),
    ])
}

/// The connector that takes the address.
struct Taken {
    name: String,
    choices: Vec<Choice>,
    /// Which of them is picked; the first until a person picks another, as the connector put it
    /// there.
    picked: usize,
}

/// The Add URL window's view.
pub struct AddUrl {
    view: WeakEntity<Downloads>,
    address: Entity<InputState>,
    login: Entity<InputState>,
    password: Entity<InputState>,
    authorize: bool,
    says: Option<SharedString>,
    /// What it says is good news, not a warning: sending to the computer, and sent.
    good_news: bool,
    taken: Option<Taken>,
    /// Sending the address to the computer, on a phone.
    sending: Option<gpui::Task<()>>,
    /// Asking about the address; let go of, the asking ends.
    asking: gpui::Task<()>,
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
    /// Download: the address decided on, added and started, or the reason it stays said.
    fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go(false, window, cx);
    }

    /// As Download, or with `details` through Download details (folder, name, Add for later).
    fn go(&mut self, details: bool, window: &mut Window, cx: &mut Context<Self>) {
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
            self.warn(words);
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
        let picked = self.taken.take().and_then(|mut taken| {
            (taken.picked < taken.choices.len()).then(|| taken.choices.swap_remove(taken.picked))
        });
        let _ = self.view.update(cx, |view, cx| {
            view.after_add_url(decided, details, picked, cx)
        });
    }

    #[cfg(all(test, feature = "phone-layout"))]
    pub(crate) fn address_text(&self, cx: &App) -> String {
        self.address.read(cx).value().to_string()
    }

    /// The computer links can be sent to: a phone's alone, once it is paired.
    fn computer(&self, cx: &App) -> Option<(std::net::SocketAddr, String)> {
        let view = self
            .view
            .upgrade()
            .filter(|_| crate::platform::ON_A_PHONE)?;
        let settings = view.read(cx).backend.settings();
        edm_shell::from_phone::paired(&settings.browser)
    }

    /// The buttons on a phone: the sheet's ✕ and a swipe close it, so no ? or Cancel, More
    /// options… and a wide Download side by side (the maintainer, 2026-12-17: "not looking good
    /// from mobile perspective"), and over them Send to computer once one is paired.
    fn phone_foot(&self, theme: Theme, screen: &Screen, cx: &mut Context<Self>) -> gpui::Div {
        let to_computer = self.computer(cx).map(|_| {
            native::button("send", t("Send to computer").into(), false, theme, screen)
                .w_full()
                .on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(native::BUTTON_GAP))
            .children(to_computer)
            .child(
                div()
                    .w_full()
                    .flex()
                    .gap(px(native::BUTTON_GAP))
                    .child(
                        native::button("details", t("More options…").into(), false, theme, screen)
                            .on_click(cx.listener(|this, _, window, cx| this.go(true, window, cx))),
                    )
                    .child(
                        native::button("ok", t("Download").into(), true, theme, screen)
                            .flex_1()
                            .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx))),
                    ),
            )
    }

    fn warn(&mut self, words: impl Into<SharedString>) {
        self.says = Some(words.into());
        self.good_news = false;
    }

    /// Send to computer: the address goes once the computer said it took it; until then, and
    /// where it does not answer, it stays in its field.
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let link = self.address.read(cx).value().trim().to_string();
        let Some((to, key)) = self.computer(cx).filter(|_| self.sending.is_none()) else {
            return;
        };
        if link.is_empty() {
            return;
        }
        let links = [link.clone()];
        let sent = cx
            .background_executor()
            .spawn(async move { edm_shell::from_phone::send(to, &key, &links) });
        self.says = Some(t("Sending to your computer…").into());
        self.good_news = true;
        self.sending = Some(cx.spawn_in(window, async move |this, cx| {
            let sent = sent.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.sending = None;
                this.good_news = sent.is_some_and(|taken| taken > 0);
                this.says = Some(
                    match sent {
                        Some(1..) => t("Sent to your computer"),
                        Some(0) => t("Your computer cannot download this link"),
                        None => t("Your computer did not answer. The link is still here."),
                    }
                    .into(),
                );
                let same = this.address.read(cx).value().trim() == link;
                if this.good_news && same {
                    // Without its Change event, which would take back what is said.
                    this.address.update(cx, |a, cx| a.set_value("", window, cx));
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// The address is another: once typing rests, the connector that takes it is asked what there
    /// is to choose.
    fn look(&mut self, cx: &mut Context<Self>) {
        if self.taken.take().is_some() {
            cx.notify();
        }
        self.asking = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TYPING_RESTS).await;
            let asked = this.update(cx, |this, cx| {
                let view = this.view.upgrade()?;
                let url = this.address.read(cx).value().trim().to_string();
                let (name, choices) = connector_choices(&view.read(cx).backend, &url)?;
                this.taken = Some(Taken {
                    name,
                    choices: Vec::new(),
                    picked: 0,
                });
                cx.notify();
                Some(choices)
            });
            let Ok(Some(choices)) = asked else {
                return;
            };
            let choices = choices.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(taken) = &mut this.taken {
                    taken.choices = choices;
                }
                cx.notify();
            });
        });
    }

    /// Which connector takes the address, and what it offers.
    fn taken_rows(
        &self,
        width: f32,
        theme: Theme,
        screen: &Screen,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::Div> {
        let Some(taken) = &self.taken else {
            return Vec::new();
        };
        let said = tf("The {} connector takes this link", &[&taken.name]);
        let said = div().text_color(theme.muted).child(screen.label(said));
        let mut rows = vec![native::row(None, width, screen, said)];
        if !taken.choices.is_empty() {
            let chips = taken.choices.iter().enumerate().map(|(i, choice)| {
                let on = i == taken.picked;
                quality_chip(i, choice.label.clone(), on, theme, screen).on_click(cx.listener(
                    move |this, _, _, cx| {
                        if let Some(taken) = &mut this.taken {
                            taken.picked = i;
                        }
                        cx.notify();
                    },
                ))
            });
            let chips = div().flex().flex_wrap().gap(px(space::M)).children(chips);
            rows.push(native::row(Some(t("Quality")), width, screen, chips));
        }
        rows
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
            self.look(cx);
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
            Err(e) => self.warn(e),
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
            Err(e) => self.warn(e),
        }
        cx.notify();
    }
}

/// The card's inside width below which its buttons stack.
const NARROW_CARD: f32 = 420.0;

impl AddUrl {
    /// Add URL as a card over EDM's window (`overlay::card_frame`); Escape cancels and Return
    /// is Next, as in its window.
    fn card(
        &mut self,
        body: gpui::Div,
        foot: gpui::Div,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let screen = self.screen.clone();
        crate::window::overlay::card_frame(
            "add-url",
            t("Add URL").into(),
            body,
            foot,
            (theme, &screen),
            cx,
            |this: &mut Self, window, cx| this.cancel(window, cx),
        )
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
        let theme = Theme::of(window.appearance(), crate::window::theme::Look::System);
        if self.in_window {
            self.screen.begin_at(crate::window::overlay::inside_width(
                crate::window::overlay::CARD_WIDTH,
                window,
            ));
        } else {
            self.screen.begin_in(window);
        }
        let screen = self.screen.clone();
        let authorize = self.authorize;
        let width = labels_width();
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
            .children(self.taken_rows(width, theme, &screen, cx))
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
            // the pointer as a warning appears: it moved down a line. Two lines, as a warning held
            // to the field's width mostly wraps once.
            .child(native::row(
                None,
                width,
                &screen,
                // Its line exactly the room kept: the font's own line was 1.5 points
                // taller on Windows, and OK still moved by that.
                // Held to the field's width, a long warning wraps onto a second line rather
                // than running past the card's edge (Linux, 2026-12-17).
                div()
                    .w_full()
                    .min_w_0()
                    .h(px(2.0 * WARNING_LINE))
                    .line_height(px(WARNING_LINE))
                    .child(native::said(
                        "addurl-says",
                        self.says
                            .clone()
                            // A host that copies another in another alphabet's
                            // letters, said as it is typed.
                            .or_else(|| {
                                lookalike_said(&self.address.read(cx).value()).map(Into::into)
                            }),
                        if self.good_news && self.says.is_some() {
                            theme.muted
                        } else {
                            theme.warning
                        },
                        &screen,
                    )),
            ));
        let phone_foot = crate::platform::ON_A_PHONE.then(|| self.phone_foot(theme, &screen, cx));
        // The default rightmost, Cancel beside it, as on a Mac.
        let foot = if let Some(foot) = phone_foot {
            foot
        } else {
            // A card too narrow for ?, Cancel, More options… and Download side by side (a
            // 360-point window: Cancel ran past the card's edge) stacks them, Download lowest.
            native::buttons_in(
                self.in_window && screen.width() < NARROW_CARD,
                // Its page of the guide.
                vec![native::help_button("add-url", theme, &screen).into_any_element()],
                vec![
                    native::button("cancel", t("Cancel").into(), false, theme, &screen)
                        .on_click(cx.listener(|this, _, window, cx| this.cancel(window, cx)))
                        .into_any_element(),
                    native::button("details", t("More options…").into(), false, theme, &screen)
                        .on_click(cx.listener(|this, _, window, cx| this.go(true, window, cx)))
                        .into_any_element(),
                    native::button("ok", t("Download").into(), true, theme, &screen)
                        .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx)))
                        .into_any_element(),
                ],
            )
        };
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
    cx.defer(move |cx| {
        open_now(view, None, cx);
    });
}

/// Add URL with `link`, another app's share, in its address: where the phone is paired, so the
/// link can go to the computer instead. With Add URL already open the link is added at once, so
/// what is typed there stays and the link is not lost.
pub(crate) fn open_with(view: WeakEntity<Downloads>, link: String, cx: &mut App) {
    cx.defer(move |cx| {
        if !open_now(view.clone(), Some(link.clone()), cx) {
            let _ = view.update(cx, |view, cx| view.add_dropped(vec![link], cx));
        }
    });
}

/// Whether it opened: not where it was open already.
fn open_now(view: WeakEntity<Downloads>, link: Option<String>, cx: &mut App) -> bool {
    // Asked for again while open: the one open, as it stands.
    if crate::window::screen::bring_named(t("Add URL"), cx) {
        return false;
    }
    let Some(downloads) = view.upgrade() else {
        return false;
    };
    let recent = edm_desktop_base::add_url::recent(&downloads.read(cx).backend.settings());
    let clipboard = downloads.read(cx).backend.platform.clipboard();
    let link = link
        .or_else(|| clipboard.and_then(|text| edm_shell::app::links::looks_downloadable(&text)))
        .unwrap_or_default();
    // A card over EDM's window, on a phone a sheet up from its foot (the design spec).
    let width = crate::window::overlay::CARD_WIDTH;
    crate::window::overlay::open_card(
        view.clone(),
        t("Add URL").into(),
        width,
        cx,
        move |screen, window, cx| build(view, recent, link, Some(screen), window, cx),
    );
    true
}

/// Add URL's view and its fields, the clipboard's link put in and chosen, the address field
/// given the keys; `in_window` drawn over EDM's window rather than in a window of its own,
/// whose words it then records as its own window's.
fn build(
    view: WeakEntity<Downloads>,
    recent: Vec<String>,
    clipboard: String,
    drawn_in: Option<Screen>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<AddUrl> {
    let in_window = drawn_in.is_some();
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
    let screen = drawn_in.unwrap_or_default();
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
                |this: &mut AddUrl, input, event, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.ok(window, cx),
                    InputEvent::Change => {
                        if *input == this.address {
                            this.look(cx);
                        }
                        if this.says.take().is_some() {
                            cx.notify();
                        }
                    }
                    _ => {}
                },
            )
            .detach();
        }
        let mut this = AddUrl {
            view,
            address: address.clone(),
            login,
            password,
            authorize: false,
            says: None,
            good_news: false,
            taken: None,
            sending: None,
            asking: gpui::Task::ready(()),
            recent,
            forgotten: Vec::new(),
            done: false,
            screen,
            in_window,
        };
        // The clipboard's link.
        this.look(cx);
        this
    })
}

impl crate::widgets::native::CloseButton for AddUrl {
    fn close_button(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel(window, cx);
    }
}
