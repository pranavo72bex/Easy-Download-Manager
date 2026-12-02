// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The Grabber (Tasks › Grabber, B60, B61), a window of its own: a start
//! page, the kinds of file to find (a template fills them in), how deep to
//! follow its links and whether to other sites, whether to keep the site's
//! folders, how long to read pages, the files' sizes and paths; Find files,
//! the files found ticked to add for later; and a search saved to run by
//! itself every so many hours. What it searches and saves is EDM's
//! (`edm_desktop_base::grabber`).

use std::collections::HashSet;

use edm_desktop_base::format;
use edm_desktop_base::grabber::{templates, Grab, SiteFiles};
use edm_desktop_base::i18n::{t, tf};
use gpui::{
    div, prelude::*, size, uniform_list, App, Bounds, Context, Entity, FocusHandle, KeyDownEvent,
    Role, SharedString, UniformListScrollHandle, WeakEntity, Window, WindowBounds, WindowOptions,
};
use gpui_component::input::{InputEvent, InputState};

use crate::widgets::native;
use crate::widgets::popup::{self, Pick};
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

mod sections;

/// How often the Grabber is drawn again while it reads, so its count moves.
const LOOKING_DRAWN_EVERY: std::time::Duration = std::time::Duration::from_millis(300);

/// A found file's row, in points.
const ROW: f32 = 22.0;
/// The rows shown before the list scrolls.
const SHOWN: usize = 10;

/// The Grabber window's view.
pub struct Grabber {
    view: WeakEntity<Downloads>,
    d: SiteFiles,
    page: Entity<InputState>,
    types: Entity<InputState>,
    depth: Entity<InputState>,
    minutes: Entity<InputState>,
    min_kb: Entity<InputState>,
    max_kb: Entity<InputState>,
    include: Entity<InputState>,
    exclude: Entity<InputState>,
    name: Entity<InputState>,
    every: Entity<InputState>,
    /// Addresses already in the list (bare), offered unticked.
    listed: HashSet<String>,
    focus: FocusHandle,
    screen: Screen,
    scroll: UniformListScrollHandle,
    /// The crawl under way, its pages and files so far, and its Stop (gaps row U25).
    watch: std::sync::Arc<edm_shell::lists::CrawlWatch>,
    /// The saved search last deleted, for Undo: Delete search took it for good at once.
    deleted: Option<edm_shell::lists::Search>,
}

/// A whole number as typed, within its bounds; what is not one is 0.
fn number(input: &Entity<InputState>, most: u64, cx: &App) -> u64 {
    input
        .read(cx)
        .value()
        .trim()
        .parse::<u64>()
        .map(|n| n.min(most))
        .unwrap_or(0)
}

impl Grabber {
    /// What the fields say, into the search.
    fn read_fields(&mut self, cx: &App) {
        self.d.page = self.page.read(cx).value().to_string();
        self.d.types = self.types.read(cx).value().to_string();
        self.d.depth = number(&self.depth, u64::from(edm_shell::lists::MAX_DEPTH), cx) as u8;
        self.d.stop_after_minutes = number(&self.minutes, edm_shell::lists::MOST_MINUTES, cx);
        self.d.min_kb = number(&self.min_kb, u64::from(u32::MAX), cx);
        self.d.max_kb = number(&self.max_kb, u64::from(u32::MAX), cx);
        self.d.include = self.include.read(cx).value().to_string();
        self.d.exclude = self.exclude.read(cx).value().to_string();
        self.d.name = self.name.read(cx).value().to_string();
        self.d.every_hours = number(&self.every, 24 * 31, cx);
    }

    /// The settings in force, from the main window's view.
    fn settings(&self, cx: &App) -> edm_shell::Settings {
        self.view
            .upgrade()
            .map(|v| v.read(cx).backend.settings())
            .unwrap_or_default()
    }

    /// Find files: the site read in the background, what it found shown
    /// here, those already in the list unticked.
    fn look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.read_fields(cx);
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let backend = view.read(cx).backend.clone();
        let mut search = self.d.search();
        // The login Options › Sign-ins keeps for the site, where it keeps one.
        search.page = backend.settings().with_login(&search.page);
        *edm_core::lock(&self.d.state) = Grab::Looking;
        let state = self.d.state.clone();
        let listed = self.listed.clone();
        let (tell, told) = async_channel::bounded::<()>(1);
        self.watch = Default::default();
        edm_shell::app::search::crawl_watched_later(
            &backend,
            search,
            self.watch.clone(),
            move |found| {
                *edm_core::lock(&state) = match found {
                    Ok(found) => Grab::Found(
                        found
                            .files
                            .into_iter()
                            .map(|l| {
                                let new = !listed.contains(&edm_shell::lists::bare(&l));
                                (l, new, None)
                            })
                            .collect(),
                        found.pages,
                        found.stopped,
                    ),
                    Err(e) => Grab::Failed(e),
                };
                let _ = tell.try_send(());
            },
        );
        cx.spawn_in(window, async move |this, cx| {
            if told.recv().await.is_ok() {
                let _ = this.update(cx, |_, cx| cx.notify());
            }
        })
        .detach();
        // Drawn again while it reads, so its count moves (gaps row U25).
        let state = self.d.state.clone();
        cx.spawn_in(window, async move |this, cx| loop {
            cx.background_executor().timer(LOOKING_DRAWN_EVERY).await;
            if !matches!(*edm_core::lock(&state), Grab::Looking) {
                return;
            }
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                return;
            }
        })
        .detach();
        cx.notify();
    }

    /// Check links: each found link asked of its server in the background; a dead one is
    /// unticked and each row says what the server said (gaps row C4c).
    fn check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let backend = view.read(cx).backend.clone();
        let links: Vec<String> = match &*edm_core::lock(&self.d.state) {
            Grab::Found(links, _, _) => links.iter().map(|l| l.0.clone()).collect(),
            _ => return,
        };
        let state = self.d.state.clone();
        let (tell, told) = async_channel::bounded::<()>(1);
        edm_shell::app::search::check_later(&backend, links, move |results| {
            edm_core::lock(&state).checked(results);
            let _ = tell.try_send(());
        });
        cx.spawn_in(window, async move |this, cx| {
            if told.recv().await.is_ok() {
                let _ = this.update(cx, |_, cx| cx.notify());
            }
        })
        .detach();
    }

    /// Stop: the crawl ends after the page it is reading, keeping what it found.
    fn stop(&mut self, cx: &mut Context<Self>) {
        self.watch
            .stop
            .store(true, std::sync::atomic::Ordering::Relaxed);
        cx.notify();
    }

    /// Save search: saved under its name, to run by itself every so many
    /// hours (0: by hand).
    fn save(&mut self, cx: &mut Context<Self>) {
        self.read_fields(cx);
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let backend = view.read(cx).backend.clone();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        match edm_desktop_base::grabber::saved(&backend.settings(), self.d.search(), now) {
            Ok(settings) => {
                self.d.says.clear();
                if let Err(e) = backend.set_settings(settings) {
                    self.d.says = e;
                }
            }
            Err(words) => self.d.says = words.to_string(),
        }
        cx.notify();
    }

    /// A saved search run now, or deleted.
    fn saved_search(&mut self, name: String, run: bool, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let backend = view.read(cx).backend.clone();
        let mut settings = backend.settings();
        if run {
            if let Some(search) = settings
                .site_searches
                .iter()
                .find(|s| s.name == name)
                .cloned()
            {
                let _ = self.view.update(cx, |view, _| view.run_search(search));
            }
            return;
        }
        self.deleted = settings
            .site_searches
            .iter()
            .find(|s| s.name == name)
            .cloned();
        settings.site_searches.retain(|s| s.name != name);
        if let Err(e) = backend.set_settings(settings) {
            self.d.says = e;
        }
        cx.notify();
    }

    /// Undo after Delete search: the search kept again, where it was not saved anew since.
    fn undelete(&mut self, cx: &mut Context<Self>) {
        let Some(search) = self.deleted.take() else {
            return;
        };
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let backend = view.read(cx).backend.clone();
        let mut settings = backend.settings();
        if !settings.site_searches.iter().any(|s| s.name == search.name) {
            settings.site_searches.push(search);
            if let Err(e) = backend.set_settings(settings) {
                self.d.says = e;
            }
        }
        cx.notify();
    }

    /// Add for later, or Start now (`later` false, gaps row U25): the files ticked, in the Main
    /// queue (in folders that mirror the site's, where that is asked for).
    fn add(&mut self, later: bool, window: &mut Window, cx: &mut Context<Self>) {
        let chosen: Vec<String> = match &*edm_core::lock(&self.d.state) {
            Grab::Found(links, _, _) => links.iter().filter(|l| l.1).map(|l| l.0.clone()).collect(),
            _ => return,
        };
        let keep_layout = self.d.keep_layout;
        let with = edm_core::AddOptions {
            later,
            queue: edm_core::MAIN_QUEUE.into(),
            ..edm_core::AddOptions::default()
        };
        let _ = self.view.update(cx, |view, cx| {
            if let Ok(n) = view.add_found(chosen, with, keep_layout, cx) {
                view.say(edm_desktop_base::i18n::tn(
                    "Added {} download to {}.||Added {} downloads to {}.",
                    n as u64,
                    &[&n, &edm_desktop_base::i18n::name(edm_core::MAIN_QUEUE)],
                ));
            }
        });
        window.remove_window();
    }

    /// A template chosen: its types filled in.
    fn pick(&mut self, pick: &Pick, window: &mut Window, cx: &mut Context<Self>) {
        if pick.field == "template" {
            if let Some((_, types)) = templates().get(pick.index) {
                let types = types.to_string();
                self.types
                    .update(cx, |f, cx| f.set_value(types, window, cx));
            }
        }
        cx.notify();
    }
}

impl Render for Grabber {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance());
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let settings = self.settings(cx);
        // Whether Options › Sign-ins keeps a login for the start page's
        // site: the search uses it.
        let page = self.page.read(cx).value().trim().to_string();
        let signed_in = !page.is_empty() && settings.with_login(&page) != page;
        let saved = settings.site_searches.clone();
        let labels = [
            t("Start page"),
            t("Template"),
            t("File types"),
            t("Page depth"),
            t("Time limit (minutes)"),
            t("Smallest file (KB)"),
            t("Largest file (KB)"),
            t("Only paths containing"),
            t("Skip paths containing"),
            // The saving rows', on the same column (`saving`).
            t("Save this search as"),
            t("Run every (hours)"),
        ];
        let width = native::label_width(&labels);
        // On a phone a field under its words at the whole width, a number or a choice at the
        // right of them (gaps row N31); a computer's form as it was.
        let row = |i: usize, control: gpui::AnyElement| {
            native::row_wide(Some(labels[i]), width, &screen, control)
        };
        let short = |i: usize, control: gpui::AnyElement| {
            native::row_short(Some(labels[i]), width, &screen, control)
        };
        // What a value means, under its field in the fields' column: the labels say what is
        // asked and stay short (in brackets they made the labels' column half the window).
        let hint = |words: &'static str| native::hint_under(t(words), width, theme, &screen);
        let field = |input: &Entity<InputState>, name: &'static str| {
            div()
                .flex_1()
                .child(native::field(input, name, theme))
                .into_any_element()
        };
        let small = |input: &Entity<InputState>, name: &'static str| {
            div()
                .w(px(crate::widgets::native::NUMBER_FIELD))
                .child(native::field(input, name, theme))
                .into_any_element()
        };
        let templates: Vec<SharedString> = templates().iter().map(|(w, _)| (*w).into()).collect();
        let other = self.d.other_sites;
        let keep = self.d.keep_layout;

        let state = self.state(theme, &screen, cx);
        let found_any = matches!(&*edm_core::lock(&self.d.state), Grab::Found(links, _, _) if !links.is_empty());

        let body = native::body(theme)
            .child(row(0, field(&self.page, "Start page")))
            .when(signed_in, |d| {
                d.child(native::row(
                    None,
                    width,
                    &screen,
                    native::note(
                        t("Signed in with the login Options › Sign-ins keeps for this site."),
                        theme.muted,
                        &screen,
                    ),
                ))
            })
            .child(short(
                1,
                popup::button(
                    "template",
                    t("Choose…").into(),
                    templates,
                    None,
                    theme,
                    &screen,
                )
                .into_any_element(),
            ))
            .child(row(2, field(&self.types, "File types")))
            .child(short(3, small(&self.depth, "Page depth")))
            .child(hint(
                "0 reads the start page alone; 1 also the pages it links to.",
            ))
            .child(Self::follow(other, keep, theme, &screen, width, cx))
            .child(short(4, small(&self.minutes, "Time limit (minutes)")))
            .child(hint("0 for no limit."))
            .child(short(5, small(&self.min_kb, "Smallest file (KB)")))
            .child(short(6, small(&self.max_kb, "Largest file (KB)")))
            .child(hint("0 for any size."))
            .child(row(7, field(&self.include, "Only paths containing")))
            .child(row(8, field(&self.exclude, "Skip paths containing")))
            // The dialog's action straight after what it acts on.
            .child(native::row(
                None,
                width,
                &screen,
                // Filled until files are found: then Start now is the main action (rule 1).
                native::button("find", t("Find files").into(), !found_any, theme, &screen)
                    .on_click(cx.listener(|this, _, window, cx| this.look(window, cx))),
            ))
            .child(
                div()
                    .h(px(space::LINE))
                    .my(px(space::XS))
                    .bg(theme.separator),
            );
        let body = self.saving(theme, &screen, &saved, width, body, cx);
        // The buttons stay in sight above a scrolling body on a short screen (gaps row Q10).
        let foot = div()
            .child(
                div()
                    .h(px(space::LINE))
                    .my(px(space::XS))
                    .bg(theme.separator),
            )
            .children(state)
            .child(Self::buttons(theme, &screen, found_any, cx));

        let root = div()
            .id("grabber")
            .role(Role::Dialog)
            .map(crate::window::mirror::text)
            .aria_label(t("Grabber"))
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, pick: &Pick, window, cx| this.pick(pick, window, cx)))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    window.remove_window();
                } else if event.keystroke.key == "enter"
                    && crate::widgets::native::return_is_default(window, Some(&this.focus), cx)
                {
                    this.look(window, cx);
                }
            }))
            .size_full()
            .bg(theme.window);
        let root = native::phone_framed(root, t("Grabber"), theme)
            .child(crate::widgets::fit::fitted_with_foot(body, foot, theme));
        crate::window::safe::kept_clear(root, window)
    }
}

/// Opens the Grabber.
pub fn open(view: WeakEntity<Downloads>, cx: &mut App) {
    // After the update that asked: the main window's view is read.
    cx.defer(move |cx| open_now(view, SiteFiles::default(), cx));
}

/// Opens the Grabber filled in with a saved `search`: a Grabber project clicked in the side
/// panel (gaps rows U40, U41).
pub fn open_with(view: WeakEntity<Downloads>, search: &edm_shell::lists::Search, cx: &mut App) {
    let filled = SiteFiles::from_search(search);
    cx.defer(move |cx| open_now(view, filled, cx));
}

fn open_now(view: WeakEntity<Downloads>, filled: SiteFiles, cx: &mut App) {
    // Asked for again while open: the one open, as it stands.
    if crate::window::screen::bring_named(t("Grabber"), cx) {
        return;
    }
    let Some(downloads) = view.upgrade() else {
        return;
    };
    let listed = edm_shell::app::control_api::listed_addresses(&downloads.read(cx).rows);
    // Smaller on Windows, as Options is.
    let (width, height) = crate::widgets::native::WindowSize::Grabber.here();
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let opened = crate::window::screen::open_window(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(t("Grabber").into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        move |window, cx| {
            let screen = Screen::default();
            Screens::register(window.window_handle(), screen.clone(), true, cx);
            let d = filled;
            let field = |value: String, window: &mut Window, cx: &mut App| {
                cx.new(|cx| {
                    let mut s = InputState::new(window, cx);
                    s.set_value(value, window, cx);
                    s
                })
            };
            let page = field(d.page.clone(), window, cx);
            let types = field(d.types.clone(), window, cx);
            let depth = field(d.depth.to_string(), window, cx);
            let minutes = field(d.stop_after_minutes.to_string(), window, cx);
            let min_kb = field(d.min_kb.to_string(), window, cx);
            let max_kb = field(d.max_kb.to_string(), window, cx);
            let include = field(d.include.clone(), window, cx);
            let exclude = field(d.exclude.clone(), window, cx);
            let name = field(d.name.clone(), window, cx);
            let every = field(d.every_hours.to_string(), window, cx);
            page.update(cx, |p, cx| p.focus(window, cx));
            let grabber = cx.new(|cx| {
                // Return in the start page finds files; in the name, saves.
                cx.subscribe_in(&page, window, |this: &mut Grabber, _, event, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        this.look(window, cx);
                    }
                })
                .detach();
                Grabber {
                    view,
                    d,
                    page,
                    types,
                    depth,
                    minutes,
                    min_kb,
                    max_kb,
                    include,
                    exclude,
                    name,
                    every,
                    listed,
                    focus: cx.focus_handle(),
                    screen,
                    scroll: UniformListScrollHandle::new(),
                    watch: Default::default(),
                    deleted: None,
                }
            });
            cx.new(|cx| gpui_component::Root::new(grabber, window, cx))
        },
    );
    if let Err(e) = opened {
        edm_core::note!(error, "edm-gpui: the Grabber could not be opened: {e}");
    }
}

#[cfg(test)]
impl Grabber {
    /// The start page, the types, the smallest size and the name as typed (the window's tests).
    pub(crate) fn typed(&self, cx: &App) -> (String, String, String, String) {
        let value = |field: &Entity<InputState>| field.read(cx).value().to_string();
        (
            value(&self.page),
            value(&self.types),
            value(&self.min_kb),
            value(&self.name),
        )
    }
}
