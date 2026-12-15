// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options, a window of its own with six pages (B43) and their words, laid
//! out as macOS's own settings are: the pages as a tab view's segments at
//! the top, each setting a check box, a pop-up or a field, with what it
//! does under it, in sections under bold headings. OK keeps only what
//! Options changed and refuses what cannot be kept, on the page that holds
//! it (`edm_desktop_base::options`); Cancel keeps nothing. The pages are
//! drawn in `options/pages.rs`.

/// What is typed in its fields put into the draft.
mod draft;
/// A phone's Options in force as it changes, and each page's help (gaps rows C21, E11).
mod instant;
pub(crate) use instant::help_page;
/// Opening Options from the main window, and putting what it keeps in force there.
mod open;
mod pagelist;
/// Its six pages (B43).
pub(crate) mod pages;

use std::collections::HashMap;

use edm_desktop_base::i18n::t;
use edm_desktop_base::options::{self, Tab, Typed};
use edm_shell::settings::Settings;
use edm_shell::settings::TEXT_SIZE;
use gpui::{
    div, prelude::*, size, App, Bounds, Context, Entity, ScrollHandle, SharedString, WeakEntity,
    Window, WindowBounds, WindowOptions,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::slider::{SliderEvent, SliderState};

use crate::widgets::native;
use crate::widgets::popup::Pick;
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::{Screen, Screens};
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The window's size: one for every page, so the tabs and the buttons stay
/// where they are when another page is picked; a page longer than that
/// scrolls. Smaller on Windows, where 600 points stood nearly the height of
/// a laptop's screen.
const WIDTH: f32 = crate::widgets::native::WindowSize::Options.here().0;
/// The list of pages beside a page at a computer's width (gaps row C21): the main window's side
/// panel's width.
const PAGES_WIDTH: f32 = edm_shell::settings::SIDEBAR_WIDTH.default;
const HEIGHT: f32 = crate::widgets::native::WindowSize::Options.here().1;

/// Options' view.
pub struct Options {
    pub(crate) view: WeakEntity<Downloads>,
    /// The page shown.
    pub(crate) tab: Tab,
    /// The settings as they are being edited.
    pub(crate) draft: Settings,
    /// The settings as they were when Options opened: OK writes only what
    /// differs from these.
    pub(crate) opened: Settings,
    /// The lists typed as words.
    pub(crate) typed: Typed,
    /// What went wrong, said above the buttons.
    pub(crate) says: Option<SharedString>,
    /// Advanced is to show its proxy section, where a proxy that cannot be
    /// one was said.
    pub(crate) to_proxy: bool,
    /// The queues there are, for Downloads' limits and start times.
    pub(crate) queues: Vec<String>,
    /// The networks offered for Only through and the second network, as last listed.
    pub(crate) networks: Vec<edm_core::Interface>,
    /// "How to use your phone" is open.
    pub(crate) phone: bool,
    /// Each change in force as it is made, as a phone's own settings are, with Done in place
    /// of OK and Cancel (gaps row C21): on a phone.
    pub(crate) instant: bool,
    /// The settings last put in force by an instant change, as text, so a frame with nothing
    /// changed puts nothing in force again.
    pub(crate) applied: Option<String>,
    /// Who opens magnet links and `.torrent` files (Windows), once read
    /// beside the window; read again after a change.
    #[cfg(windows)]
    pub(crate) handlers: Option<(edm_shell::register::Owner, edm_shell::register::Owner)>,
    /// They are being read.
    #[cfg(windows)]
    pub(crate) handlers_asked: bool,
    /// Each field, by its key, made the first time it is drawn.
    fields: HashMap<String, Entity<InputState>>,
    /// The fields that hold a number, by key, and those left holding words that are not
    /// one: what was typed was not taken, and the field says so until it is typed in again.
    numbers: std::collections::HashSet<String>,
    pub(crate) not_numbers: std::collections::HashSet<String>,
    /// Appearance's scale slider, once drawn.
    scale: Option<Entity<SliderState>>,
    pub(crate) scroll: ScrollHandle,
    focus: gpui::FocusHandle,
    done: bool,
    pub(crate) screen: Screen,
    /// Each browser whose extension has talked to EDM and when it was last heard from: read
    /// once as Options opens and again by Check now, not at every frame.
    pub(crate) heard: Vec<(String, Option<u64>)>,
    /// What Options' search field holds: the settings of every page that say it are shown in
    /// place of the page.
    pub(crate) search: Entity<InputState>,
    /// At a narrow width (a phone's, or a window narrowed to one), whether the list of pages
    /// is shown, not a page: a page opens over it, with a bar back to it (gaps row C21).
    pub(crate) pages_shown: bool,
    /// Whether the last frame showed the list of pages alone (narrow, no page over it): its
    /// footer then has no Restore defaults, which is a page's.
    list_only: bool,
    /// The passwords tried on an archive that has one, as edited (gaps row C2): kept sealed in
    /// EDM's home, apart from the settings, and written by OK where they changed.
    pub(crate) archive_passwords: Vec<String>,
    /// They, as Options opened with them.
    archive_passwords_opened: Vec<String>,
}

/// Whether `text` is a number as a number box holds one.
fn is_number(text: &str) -> bool {
    text.trim().parse::<f64>().is_ok()
}

impl Options {
    /// The field `key`, holding `value` when it is first made; what is
    /// typed in it goes into the draft (`put`).
    pub(crate) fn field(
        &mut self,
        key: &str,
        value: impl FnOnce(&Options) -> String,
        masked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(field) = self.fields.get(key) {
            return field.clone();
        }
        let text = value(self);
        if is_number(&text) {
            self.numbers.insert(key.to_string());
        }
        // A site rule's headers say how they are typed while the field is empty.
        let hint = key.ends_with(".headers");
        let field = cx.new(|cx| {
            let mut input = InputState::new(window, cx).masked(masked);
            if hint {
                input = input.placeholder(t("Name: value | Name: value"));
            }
            input.set_value(text, window, cx);
            input
        });
        let owned = key.to_string();
        cx.subscribe_in(
            &field,
            window,
            move |this: &mut Options, input, event, window, cx| match event {
                InputEvent::Change => {
                    let text = input.read(cx).value().to_string();
                    this.put(&owned, &text);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => this.ok(window, cx),
                // A number box left holding letters says the number before was kept (they
                // were not taken, `put`); typed in again, it says no more.
                InputEvent::Blur if this.numbers.contains(&owned) => {
                    if !is_number(&input.read(cx).value()) {
                        this.not_numbers.insert(owned.clone());
                        cx.notify();
                    }
                }
                InputEvent::Focus if this.not_numbers.remove(&owned) => cx.notify(),
                _ => {}
            },
        )
        .detach();
        self.fields.insert(key.to_string(), field.clone());
        field
    }

    /// The field `key` forgotten, to be made again from the draft: a button
    /// changed what it holds (Browse…, Choose…, a preset).
    pub(crate) fn forget_field(&mut self, key: &str) {
        self.fields.remove(key);
    }

    /// Every field made again from the draft, and the lists' words read
    /// again from it: settings loaded from a file.
    pub(crate) fn retype(&mut self) {
        self.typed = Typed::of(&self.draft);
        self.fields.clear();
    }

    /// The system's folder panel; `then` with the folder chosen, once it
    /// is closed (`services::ask`: the window is not held meanwhile).
    pub(crate) fn choose_folder(
        &self,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, String, &mut Context<Self>) + 'static,
    ) {
        crate::platform::services::ask_then(
            crate::platform::services::Asked::folder(),
            cx,
            |o, picked, cx| then(o, picked.display().to_string(), cx),
        );
    }

    /// The system's open or save panel, `name` suggested; `then` with the
    /// file chosen, once it is closed.
    pub(crate) fn choose_file(
        &self,
        save: bool,
        name: &str,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, std::path::PathBuf, &mut Context<Self>) + 'static,
    ) {
        crate::platform::services::ask_then(
            crate::platform::services::Asked::file(save, name),
            cx,
            then,
        );
    }

    /// A sound file played, as it would be heard.
    pub(crate) fn play(&self, path: &str, cx: &App) {
        if let Some(view) = self.view.upgrade() {
            view.read(cx).backend.platform.play_file(path);
        }
    }

    /// A page opened in the browser (an extension's store).
    pub(crate) fn open_page(&self, page: &str, cx: &App) {
        if let Some(view) = self.view.upgrade() {
            view.read(cx).open_path(page);
        }
    }

    /// Who opens magnet links or `.torrent` files was changed (`done`): what
    /// went wrong said, and who opens them read again, so the page says
    /// what is so now.
    #[cfg(windows)]
    pub(crate) fn handlers_changed(&mut self, done: Result<(), String>, cx: &mut Context<Self>) {
        if let Err(why) = done {
            self.says = Some(why.into());
        }
        self.handlers = None;
        self.handlers_asked = false;
        cx.notify();
    }

    /// The fields of a list's rows forgotten, to be made again from the
    /// draft: a row added or deleted moves the rows after it.
    pub(crate) fn forget(&mut self, prefix: &str) {
        let start = format!("{prefix}.");
        self.fields.retain(|key, _| !key.starts_with(&start));
    }

    /// The window's scale chosen (Appearance's slider or one of its stops):
    /// not a draft, in force at once in every window and kept whatever OK
    /// or Cancel, as View › Larger and Smaller are.
    pub(crate) fn pick_scale(&mut self, size: f32, cx: &mut Context<Self>) {
        if let Some(view) = self.view.upgrade() {
            // After this update: the list redraws and resizes every window,
            // this one included.
            cx.defer(move |cx| view.update(cx, |view, cx| view.set_text_size(size, cx)));
        }
        cx.notify();
    }

    /// Appearance's slider, made the first time it is drawn, at the scale
    /// in force then and after (a key in another window moves it too). A
    /// choice is put in force when the slider is let go: resized under a
    /// drag, the window would move the slider from under the pointer.
    pub(crate) fn scale_slider(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<SliderState> {
        // By stop, not by percent: the stops (60 to 200) are not evenly apart, and their
        // percentages under the track are, so at 100 the thumb stood between "80%" and "100%".
        let at = TEXT_SIZE.index(crate::window::zoom::factor()) as f32;
        if let Some(slider) = self.scale.clone() {
            if (slider.read(cx).value().start() - at).abs() > 0.5 {
                slider.update(cx, |s, cx| s.set_value(at, window, cx));
            }
            return slider;
        }
        let stops = TEXT_SIZE.stops;
        let slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max((stops.len() - 1) as f32)
                .step(1.0)
                .default_value(at)
        });
        cx.subscribe(
            &slider,
            move |this: &mut Options, _, event: &SliderEvent, cx| {
                if let SliderEvent::Release(value) = event {
                    let i = (value.start().round().max(0.0) as usize).min(stops.len() - 1);
                    this.pick_scale(stops[i], cx);
                }
            },
        )
        .detach();
        self.scale = Some(slider.clone());
        slider
    }

    /// A choice made in one of the pages' pop-ups.
    fn pick(&mut self, pick: &Pick, cx: &mut Context<Self>) {
        crate::options::pages::pick(self, pick);
        cx.notify();
    }

    /// Restore defaults: the page's settings back to a new install's, in the
    /// draft, and its fields made again from them.
    fn restore_defaults(&mut self, cx: &mut Context<Self>) {
        self.draft = options::restore_defaults(self.tab, &self.draft);
        self.typed = Typed::of(&self.draft);
        self.fields.clear();
        cx.notify();
    }

    /// OK: what Options changed kept, or the reason it is not said on the
    /// page that holds it, with what was typed left as it was.
    fn ok(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.done {
            return;
        }
        let Some(view) = self.view.upgrade() else {
            window.remove_window();
            return;
        };
        let now = view.read(cx).backend.settings();
        match options::ok(&self.opened, &self.draft, &self.typed, &now) {
            Err(refused) => {
                self.says = Some(refused.says.into());
                if let Some(tab) = refused.tab {
                    self.tab = tab;
                }
                self.to_proxy = refused.to_proxy;
                cx.notify();
            }
            Ok(wanted) => match view.update(cx, |view, cx| view.apply_settings(wanted, cx)) {
                Ok(()) => {
                    if self.archive_passwords != self.archive_passwords_opened {
                        let home = edm_shell::settings::home();
                        if let Err(e) =
                            edm_core::extract::passwords::save(&home, &self.archive_passwords)
                        {
                            self.says = Some(e.to_string().into());
                            cx.notify();
                            return;
                        }
                    }
                    self.done = true;
                    window.remove_window();
                }
                Err(e) => {
                    self.says = Some(e.into());
                    cx.notify();
                }
            },
        }
    }

    /// Where each change was put in force as it was made: the settings as Options
    /// opened with them, in force again; nothing where nothing was changed.
    fn put_back(&mut self, cx: &mut Context<Self>) {
        let changed = self
            .applied
            .as_ref()
            .is_some_and(|now| serde_json::to_string(&self.opened).ok().as_ref() != Some(now));
        if !self.instant || !changed {
            return;
        }
        let opened = self.opened.clone();
        if let Some(view) = self.view.upgrade() {
            let _ = view.update(cx, |view, cx| view.apply_settings(opened, cx));
        }
    }

    fn cancel(&mut self, window: &mut Window) {
        self.done = true;
        window.remove_window();
    }

    /// The page `by` places after the one shown (before it where negative), round the end,
    /// as Ctrl+Tab and Ctrl+Shift+Tab and the arrows on the pages' strip move (gaps row U2).
    pub(crate) fn step_page(&mut self, by: isize, cx: &mut Context<Self>) {
        let count = options::TABS.len() as isize;
        let at = options::TABS
            .iter()
            .position(|(tab, _)| *tab == self.tab)
            .unwrap_or(0) as isize;
        let next = (at + by).rem_euclid(count) as usize;
        if let Some((tab, _)) = options::TABS.get(next) {
            self.show(*tab, cx);
        }
    }

    /// Another page shown, from its top.
    pub(crate) fn show(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.pages_shown = false;
        if self.tab != tab {
            self.tab = tab;
            self.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
        }
        cx.notify();
    }
}

impl Render for Options {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // On a phone, the last change put in force before the frame is drawn (gaps row C21).
        self.apply_now(cx);
        let theme = Theme::of(window.appearance());
        self.screen.begin_in(window);
        let screen = self.screen.clone();
        let wanted = self.search.read(cx).value().to_string();
        let searching = !wanted.trim().is_empty();
        // One layout for the phone and the computer, by the window's width (gaps row C21):
        // narrow, the list of pages and a page are screens of their own; wide, side by side.
        let narrow = crate::widgets::layout::is_narrow(window);
        let list_only = narrow && self.pages_shown && !searching;
        self.list_only = list_only;
        let page = if searching {
            crate::options::pages::search(self, &wanted, theme, window, cx)
        } else if list_only {
            Vec::new()
        } else {
            crate::options::pages::page(self, theme, window, cx)
        };
        // A phone's Options has no Browser page: no browser extension reaches EDM there.
        let phone = crate::platform::ON_A_PHONE;
        let tabs: Vec<(options::Tab, &'static str)> = options::TABS
            .iter()
            .filter(|(tab, _)| !(phone && *tab == options::Tab::FileTypes))
            .copied()
            .collect();
        let mut list = (!narrow || list_only)
            .then(|| self.page_list(&tabs, narrow, theme, &screen, window, cx));
        let search_input = self.search.clone();
        let search = || {
            native::field_kind(
                &search_input,
                "Find a setting",
                true,
                native::kind::Kind::Search,
                theme,
            )
        };
        // At a phone's width, Find a setting across the top of the list of pages, which it
        // searches, as beside a page it stands at the top of the side panel: the
        // panel's room above and under it. Not over a page, which opens with its name as it does
        // beside the list; Back (the title bar's arrow, Escape) takes it to the list and the field.
        let header = (narrow && (self.pages_shown || searching)).then(|| {
            div()
                .px(px(native::MARGIN))
                .pt(px(space::L))
                .pb(px(space::M))
                .child(search())
        });
        let name_of = |tab: options::Tab| {
            tabs.iter()
                .find(|(t, _)| *t == tab)
                .map(|(_, words)| *words)
                .unwrap_or("General")
        };
        // The page shown opens with its name and what it holds, beside the list and at a phone's
        // width alike: over a page a phone's had its name alone, smaller, under a line, from
        // another edge than the settings under it.
        let heading = (!searching && !narrow).then(|| {
            // The cards carry the section titles, so no line of them under the name (issue 366).
            let summary = String::new();
            crate::options::pagelist::page_heading(name_of(self.tab), summary, theme, &screen)
                .map(|h| crate::options::pagelist::with_saved(h, self.instant, theme, &screen))
        });
        // At a phone's width the bar names the page: "Auto-saved" alone at the page's top.
        let heading = heading.or_else(|| {
            // Not on a phone, whose list of pages says it under its cards.
            (narrow && !phone && !list_only && !searching)
                .then(|| crate::options::pagelist::with_saved(div(), self.instant, theme, &screen))
        });
        // Beside a page, the list is the dialog's side panel, Find a setting at its top.
        let side =
            (!narrow).then(|| crate::options::pagelist::side_panel(search(), list.take(), theme));
        let mut page = page;
        if phone && !list_only {
            page.push(self.phone_page_foot(theme, &screen, cx).into_any_element());
        }
        let page_view = (!list_only).then(|| self.page_view(narrow, heading, page));
        // On a phone the bar names the screen: Settings over the list, the page's name, with "‹
        // Settings" to go back, over a page (issue 366).
        let (bar_title, back_words) = if narrow && !list_only && !searching {
            (t(name_of(self.tab)), t("Settings"))
        } else if narrow {
            // A phone's Options is a bottom tab: its list has nothing to go back to.
            (t("Settings"), if phone { "" } else { t("Back") })
        } else {
            (t("Options"), t("Back"))
        };
        let root = crate::widgets::native::dialog_back(
            "options", bar_title, back_words, theme, cx, window,
        )
        .track_focus(&self.focus)
        .on_action(cx.listener(|this, pick: &Pick, _, cx| this.pick(pick, cx)))
        .on_action(
            cx.listener(|this, _: &crate::window::menus::NextPage, _, cx| this.step_page(1, cx)),
        )
        .on_action(
            cx.listener(|this, _: &crate::window::menus::PreviousPage, _, cx| {
                this.step_page(-1, cx)
            }),
        )
        .text_size(px(native::TEXT))
        .text_color(theme.text)
        .flex()
        .flex_col()
        .children(header)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .children(side)
                .children(list)
                .children(page_view),
        )
        // Not under a phone's list of pages, where it held "?" alone.
        // A phone's page ends with its own Help and Restore defaults; the band is for a message.
        .when(!phone || (!list_only && self.says.is_some()), |root| {
            root.child(self.footer(theme, &screen, cx))
        })
        .when(phone, |root| {
            root.child(crate::window::narrow::bottomnav::nav(
                [false, false, false, true],
                theme,
                &screen,
                cx,
                |this: &mut Self, tab, window, cx| {
                    this.cancel(window);
                    if let Some(view) = this.view.upgrade() {
                        view.update(cx, |view, cx| view.go_to_tab(tab, cx));
                    }
                },
            ))
        });
        crate::window::safe::kept_clear(root, window)
    }
}

impl Options {
    /// The page shown, scrolling, with a bar at its side while there is more to scroll to.
    fn page_view(
        &self,
        narrow: bool,
        heading: Option<gpui::Div>,
        page: Vec<gpui::AnyElement>,
    ) -> gpui::Div {
        let page = div()
            .id("page")
            .flex_1()
            .min_h_0()
            // Its long lines wrap within it rather than widening it past the window.
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            // The settings its own children, so the page scrolls to one by its place
            // (Advanced to its proxy section, where a proxy was refused).
            .p(px(space::XL))
            // At a phone's width from the margin the search field and the footer keep.
            .px(px(if narrow { native::MARGIN } else { space::XXL }))
            .flex()
            .flex_col()
            .gap(px(native::ROW_GAP))
            .children(heading)
            .children(page);
        // A bar at its side while there is more to scroll to (the maintainer, 2026-12-14:
        // "side scroll bar in settings"), as the side panel has one.
        let more = self.scroll.max_offset().y > gpui::px(0.0);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .child(page)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(gpui_base::Scrollbar::width())
                    .child(
                        gpui_base::Scrollbar::vertical(&self.scroll)
                            .viewport_from_layout()
                            .mode(if more {
                                gpui_base::ScrollbarMode::Always
                            } else {
                                crate::window::list::scrollbar_mode()
                            }),
                    ),
            )
    }

    /// Under the page: what went wrong, and the buttons, Restore defaults where the page has
    /// settings of its own.
    /// A phone's page's last rows, scrolling with it (the maintainer, 2026-12-15): Help, and
    /// Restore defaults in the warning's colour, each a whole row a finger's height, in a card.
    fn phone_page_foot(&self, theme: Theme, screen: &Screen, cx: &Context<Self>) -> gpui::Div {
        let restore = !options::tab_settings(self.tab).is_empty();
        let row = |id: &'static str, words: &'static str, colour: gpui::Rgba| {
            div()
                .id(id)
                .role(gpui::Role::Button)
                .aria_label(gpui::SharedString::from(t(words)))
                .min_h(px(space::TOUCH))
                .px(px(space::L))
                .flex()
                .items_center()
                .text_color(colour)
                .cursor_pointer()
                .map(|d| crate::widgets::press::first(d, 0.0, theme))
                .child(screen.label(t(words)))
        };
        let page = help_page(self.tab);
        div()
            .mt(px(space::L))
            .flex_none()
            .flex()
            .flex_col()
            .rounded(px(space::CORNER_L * 2.0))
            .border_1()
            .border_color(theme.separator)
            .bg(theme.stripe)
            .overflow_hidden()
            .child(
                row("page-help", "Help", theme.accent_text)
                    .on_click(move |_, _, cx| crate::widgets::native::open_help(page, cx)),
            )
            .when(restore, |card| {
                card.child(div().h(px(1.0)).bg(theme.separator)).child(
                    row("restore", "Restore defaults", theme.warning)
                        .on_click(cx.listener(|this, _, _, cx| this.restore_defaults(cx))),
                )
            })
    }

    fn footer(&self, theme: Theme, screen: &Screen, cx: &Context<Self>) -> gpui::Div {
        let restore = !self.list_only && !options::tab_settings(self.tab).is_empty();
        div()
            .px(px(native::MARGIN))
            .pb(px(native::MARGIN))
            // Its own band under the page, a line above, at every width, so the page's last
            // setting does not run into the buttons (at a computer's narrow width it did); a
            // phone's nearer the line, as a phone's bottom bar.
            .pt(px(if crate::platform::ON_A_PHONE {
                space::S
            } else {
                space::L
            }))
            .border_t_1()
            .border_color(theme.separator)
            .bg(theme.window)
            .flex()
            .flex_col()
            .gap(px(native::ROW_GAP))
            .when(self.says.is_some(), |d| d.mt(px(native::ROW_GAP)))
            .child(native::says(
                "options-says",
                self.says.clone(),
                theme,
                screen,
            ))
            .child(native::buttons(
                // The page's own page of the guide (gaps row E11), then Restore defaults.
                std::iter::once(
                    native::help_button(help_page(self.tab), theme, screen).into_any_element(),
                )
                .chain(restore.then(|| {
                    native::button(
                        "restore",
                        t("Restore defaults").into(),
                        false,
                        theme,
                        screen,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.restore_defaults(cx)))
                    .into_any_element()
                }))
                .collect(),
                if self.instant && crate::platform::ON_A_PHONE {
                    // Saved as each is changed; Back leaves (reference sheet, 2026-12-13).
                    Vec::new()
                } else if self.instant {
                    // Each change in force already: Done closes, saying first what does not
                    // pass (gaps row C21); Cancel puts back what Options opened with, so a
                    // Restore defaults or a Delete tapped by mistake is not for good.
                    vec![
                        native::button("cancel", t("Cancel").into(), false, theme, screen)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.put_back(cx);
                                this.cancel(window)
                            }))
                            .into_any_element(),
                        native::button("ok", t("Done").into(), true, theme, screen)
                            .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx)))
                            .into_any_element(),
                    ]
                } else {
                    vec![
                        native::button("cancel", t("Cancel").into(), false, theme, screen)
                            .on_click(cx.listener(|this, _, window, _| this.cancel(window)))
                            .into_any_element(),
                        native::button("ok", t("OK").into(), true, theme, screen)
                            .on_click(cx.listener(|this, _, window, cx| this.ok(window, cx)))
                            .into_any_element(),
                    ]
                },
            ))
    }
}

impl crate::widgets::native::CloseButton for Options {
    /// Back, Escape, the title bar's arrow or the window's close: at a narrow width over a page,
    /// back to the list of pages, as a phone's settings step back (gaps row C21); else Cancel.
    fn close_button(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let narrow = crate::widgets::layout::is_narrow(window);
        let searching = !self.search.read(cx).value().trim().is_empty();
        if narrow && !self.pages_shown && !searching {
            self.pages_shown = true;
            cx.notify();
            return;
        }
        // On a computer Escape and the window's close are Cancel: what was changed put back.
        // A phone's Back keeps each change, as its settings do.
        if !crate::platform::ON_A_PHONE {
            self.put_back(cx);
        }
        self.cancel(window);
    }
}
