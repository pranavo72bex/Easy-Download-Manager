// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Links on the clipboard, a window of its own: every link the clipboard
//! holds (`edm_shell::app::links::links_in`), each ticked but one already in
//! the list, which is offered unticked and said to be there; Check all,
//! Uncheck all; Save to, as "Download links" has it (`savefolder`: each to
//! its category's folder, as before, one category, or one folder typed or
//! chosen, made if it is not there yet); Start now and Add for later.

use edm_core::{AddOptions, MAIN_QUEUE};
use edm_desktop_base::i18n::{t, tf, tn, Said};
use edm_desktop_base::save_to::SaveChoice;
use gpui::{
    div, prelude::*, size, App, Bounds, Context, Entity, KeyDownEvent, SharedString, WeakEntity,
    Window, WindowBounds, WindowOptions,
};
use gpui_component::input::InputState;

use crate::widgets::native;
use crate::widgets::popup::Pick;
use crate::widgets::savefolder::{self, Saves};
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The window's view.
pub struct ClipLinks {
    /// Its name: the clipboard's links, or those another app shared.
    title: &'static str,
    view: WeakEntity<Downloads>,
    /// Each link, whether it is ticked, and whether it is listed already.
    links: Vec<(String, bool, bool)>,
    /// Where they are saved, and the folder's field.
    choice: SaveChoice,
    folder: Entity<InputState>,
    /// Why they were not added yet: no folder typed, or one that could not
    /// be made.
    says: Option<SharedString>,
    /// The window's keyboard, so Return and Escape reach it.
    focus: gpui::FocusHandle,
    done: bool,
    screen: Screen,
}

impl ClipLinks {
    /// Start now, or Add for later (`later`): the links ticked added.
    fn add(&mut self, later: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.done {
            return;
        }
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let settings = view.read(cx).backend.settings();
        // The folder they all go to made first, if it is not there yet; one
        // that cannot be is said here, the dialog left open.
        let save_dir = match self
            .chosen(cx)
            .ready(&settings.folders.download_dir, &settings.categories())
        {
            Ok(dir) => dir,
            Err(words) => {
                self.says = Some(words.into());
                cx.notify();
                return;
            }
        };
        self.done = true;
        window.remove_window();
        let chosen: Vec<String> = self
            .links
            .iter()
            .filter(|l| l.1)
            .map(|l| l.0.clone())
            .collect();
        let with = AddOptions {
            later,
            queue: if later {
                MAIN_QUEUE.into()
            } else {
                String::new()
            },
            save_dir,
            ..AddOptions::default()
        };
        let _ = self.view.update(cx, |view, cx| {
            let said = match view.add(chosen, with, cx) {
                Ok(n) if later => Said::counting_naming(
                    "Added {} download to {}.||Added {} downloads to {}.",
                    n as u64,
                    &[&n, &MAIN_QUEUE],
                )
                .shown(),
                Ok(n) => tn(
                    "Started {} download.||Started {} downloads.",
                    n as u64,
                    &[&n],
                ),
                Err(e) => e,
            };
            view.say(said);
            cx.notify();
        });
    }

    fn cancel(&mut self, window: &mut Window) {
        self.done = true;
        window.remove_window();
    }

    /// Check all, or Uncheck all.
    fn tick_all(&mut self, on: bool, cx: &mut Context<Self>) {
        for link in &mut self.links {
            link.1 = on;
        }
        cx.notify();
    }
}

impl Saves for ClipLinks {
    fn choice(&mut self) -> &mut SaveChoice {
        &mut self.choice
    }

    fn folder(&self) -> &Entity<InputState> {
        &self.folder
    }

    fn view(&self) -> &WeakEntity<Downloads> {
        &self.view
    }
}

impl Render for ClipLinks {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance(), Look::System);
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let ticked = self.links.iter().filter(|l| l.1).count();
        let found = self.links.len();
        let categories = savefolder::categories(cx, &self.view);
        let save_to = savefolder::section(self, &categories, theme, &screen, cx);
        let rows = self
            .links
            .iter()
            .enumerate()
            .map(|(i, (link, on, listed))| {
                let shown = edm_desktop_base::format::shown_url(link);
                let words = if *listed {
                    tf("{} (already in the list)", &[&shown])
                } else {
                    shown
                };
                native::checkbox(("link", i), words.into(), *on, theme, &screen).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if let Some(link) = this.links.get_mut(i) {
                            link.1 = !link.1;
                        }
                        cx.notify();
                    }),
                )
            });
        let root = crate::widgets::native::dialog("clip-links", t(self.title), theme, cx, window)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, pick: &Pick, _, cx| {
                let categories = savefolder::categories(cx, &this.view);
                if savefolder::pick(this, pick, &categories) {
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter"
                    && crate::widgets::native::return_is_default(window, Some(&this.focus), cx)
                {
                    this.add(false, window, cx);
                }
            }))
            .child(crate::widgets::fit::fitted_with_foot(
                native::body(theme)
                    // How many were found, and how many are ticked.
                    .child(screen.label(tn(
                        "Found {} link; {} ticked.||Found {} links; {} ticked.",
                        found as u64,
                        &[&found, &ticked],
                    )))
                    .child(
                        div()
                            .flex()
                            .gap(px(native::LABEL_GAP))
                            .child(
                                native::button(
                                    "check-all",
                                    t("Check all").into(),
                                    false,
                                    theme,
                                    &screen,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.tick_all(true, cx))),
                            )
                            .child(
                                native::button(
                                    "uncheck-all",
                                    t("Uncheck all").into(),
                                    false,
                                    theme,
                                    &screen,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.tick_all(false, cx))),
                            ),
                    )
                    .child(
                        div()
                            .id("links")
                            .max_h(px(260.0))
                            .overflow_y_scroll()
                            .rounded(px(native::RADIUS))
                            .border_1()
                            .border_color(theme.separator)
                            .bg(theme.background)
                            .p(px(space::S))
                            .flex()
                            .flex_col()
                            .gap(px(space::XS))
                            .children(rows),
                    )
                    .child(save_to)
                    .child(native::says(
                        "cliplinks-says",
                        self.says.clone(),
                        theme,
                        &screen,
                    )),
                native::buttons(
                    vec![
                        native::button("later", t("Add for later").into(), false, theme, &screen)
                            .on_click(cx.listener(|this, _, window, cx| this.add(true, window, cx)))
                            .into_any_element(),
                    ],
                    vec![
                        native::button("cancel", t("Cancel").into(), false, theme, &screen)
                            .on_click(cx.listener(|this, _, window, _| this.cancel(window)))
                            .into_any_element(),
                        native::button("start", t("Start now").into(), true, theme, &screen)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.add(false, window, cx)),
                            )
                            .into_any_element(),
                    ],
                ),
                theme,
            ));
        crate::window::safe::kept_clear(root, window)
    }
}

impl Downloads {
    /// Add links from clipboard: the links the clipboard holds offered to
    /// tick, one already in the list unticked and said so (it was fetched
    /// again as `e (1).zip`); none, said.
    pub(crate) fn add_from_clipboard(&mut self, cx: &mut gpui::Context<Self>) {
        let text = self.backend.platform.clipboard().unwrap_or_default();
        let found = edm_shell::app::links::links_in(&text);
        if found.is_empty() {
            self.say(t("There are no links on the clipboard.").into());
            cx.notify();
            return;
        }
        self.offer_links(found, "Links on the clipboard", cx);
    }

    /// Paste on the list: one link and nothing else is started at once, as Add URL's Download
    /// starts it; anything else is as Add links from clipboard.
    pub(crate) fn paste(&mut self, cx: &mut gpui::Context<Self>) {
        use edm_desktop_base::add_url::{decide, Next};
        let text = self.backend.platform.clipboard().unwrap_or_default();
        let link = text.trim();
        if edm_shell::app::links::links_in(&text) != [link] {
            return self.add_from_clipboard(cx);
        }
        let settings = self.backend.settings();
        let decided = decide(link, false, "", "", &settings, &self.rows);
        if let Next::Says(words) = &decided.next {
            self.say(words.to_string());
        }
        if self.system.clipboard.offered.as_deref() == Some(link) {
            self.system.clipboard.dismiss_all();
        }
        self.after_add_url(decided, false, None, cx);
    }

    /// `found` offered to tick under `title`, one already in the list unticked and said so.
    pub(crate) fn offer_links(
        &mut self,
        found: Vec<String>,
        title: &'static str,
        cx: &mut gpui::Context<Self>,
    ) {
        let listed = edm_shell::app::control_api::listed_addresses(&self.rows);
        let links = found
            .into_iter()
            .map(|l| {
                let there = listed.contains(&edm_shell::lists::bare(&l));
                (l, !there, there)
            })
            .collect();
        open(cx.entity().downgrade(), links, title, cx);
    }
}

/// Opens Links on the clipboard for `links`.
fn open(
    view: WeakEntity<Downloads>,
    links: Vec<(String, bool, bool)>,
    title: &'static str,
    cx: &mut App,
) {
    cx.defer(move |cx| {
        let (width, height) = crate::widgets::native::WindowSize::ClipboardLinks.here();
        let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
        crate::window::screen::open_window(
            cx,
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(t(title).into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                let screen = Screen::default();
                Screens::register(window.window_handle(), screen.clone(), true, cx);
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                let links = cx.new(|cx| {
                    let folder =
                        savefolder::field(window, cx, |this: &mut ClipLinks, window, cx| {
                            this.add(false, window, cx)
                        });
                    ClipLinks {
                        title,
                        view,
                        links,
                        choice: SaveChoice::default(),
                        folder,
                        says: None,
                        focus,
                        done: false,
                        screen,
                    }
                });
                crate::widgets::native::close_is_cancel(&links, window, cx);
                cx.new(|cx| gpui_component::Root::new(links, window, cx))
            },
            move |opened, _| {
                if let Err(e) = opened {
                    edm_core::note!(
                        error,
                        "edm-gpui: Links on the clipboard could not be opened: {e}"
                    );
                }
            },
        );
    });
}

impl crate::widgets::native::CloseButton for ClipLinks {
    fn close_button(&mut self, window: &mut Window, _: &mut Context<Self>) {
        self.cancel(window);
    }
}
