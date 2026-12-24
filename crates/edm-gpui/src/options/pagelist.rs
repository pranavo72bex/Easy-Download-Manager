// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' list of pages: beside the page at a computer's width, a screen of its own at a
//! phone's.

use edm_desktop_base::i18n::t;
use edm_desktop_base::options::Tab;
use gpui::{div, prelude::*, Context, Div, SharedString, Stateful, Window};

use super::Options;
use crate::widgets::{native, space};
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

impl Options {
    /// The list of pages, each with its picture, name and what it holds: beside a page, rows
    /// close-set as the main window's side panel's places; at a phone's width, a screen of its own.
    pub(super) fn page_list(
        &mut self,
        tabs: &[(Tab, &'static str)],
        narrow: bool,
        theme: Theme,
        screen: &Screen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if narrow {
            return self.phone_list(tabs, theme, screen, window, cx);
        }
        let entries: Vec<_> = tabs
            .iter()
            .map(|(tab, words)| {
                let summary = crate::options::pages::summary(self, *tab, theme, window, cx);
                // A hairline sets Advanced and Sign-ins apart from the pages above (issue 366).
                let row = self.page_tab(*tab, words, summary, narrow, theme, screen, cx);
                div()
                    .when(*tab == Tab::Advanced, |d| {
                        d.mt(px(space::S))
                            .pt(px(space::S))
                            .border_t_1()
                            .border_color(theme.separator)
                    })
                    .child(row)
            })
            .collect();
        div()
            .id("pages")
            .flex()
            .flex_col()
            .overflow_y_scroll()
            // At a phone's width, from the margin the search field and the footer keep.
            .when(narrow, |l| {
                l.flex_1()
                    .min_h_0()
                    .w_full()
                    .gap(px(space::XXS))
                    .px(px(native::MARGIN - space::M))
                    .pb(px(space::M))
            })
            .when(!narrow, |l| {
                l.flex_1()
                    .min_h_0()
                    .gap(px(space::XXS))
                    .px(px(space::M))
                    .pb(px(space::M))
            })
            .children(entries)
            .when(narrow, |l| l.child(self.more_row(theme, screen, cx)))
    }

    /// A phone's list of pages (the maintainer, 2026-12-15: EDM's own look, a phone's layout and touch): grouped cards,
    /// the pages, then Advanced and Sign-ins, then More options, and under them a line saying
    /// changes are kept at once.
    fn phone_list(
        &mut self,
        tabs: &[(Tab, &'static str)],
        theme: Theme,
        screen: &Screen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let group = |rows: Vec<gpui::AnyElement>| {
            div()
                .flex()
                .flex_col()
                .rounded(px(space::CORNER_L * 2.0))
                .bg(theme.stripe)
                .overflow_hidden()
                .children(rows.into_iter().enumerate().map(|(i, row)| {
                    div()
                        .when(i > 0, |d| {
                            // From the words' edge, as a grouped list's hairline is.
                            d.child(div().ml(px(PHONE_TEXT_AT)).h(px(1.0)).bg(theme.separator))
                        })
                        .child(row)
                }))
        };
        let (mut first, mut second) = (Vec::new(), Vec::new());
        for (tab, words) in tabs {
            let summary = crate::options::pages::summary(self, *tab, theme, window, cx);
            let row = self
                .page_tab(*tab, words, summary, true, theme, screen, cx)
                .into_any_element();
            if matches!(tab, Tab::Advanced | Tab::Connectors | Tab::SiteLogins) {
                second.push(row);
            } else {
                first.push(row);
            }
        }
        let saved = div()
            .flex()
            .justify_center()
            .items_center()
            .gap(px(space::XS))
            .py(px(space::S))
            .text_size(px(native::SMALL_TEXT))
            .text_color(theme.muted)
            .child(native::icon(
                "icons/check.svg",
                native::ICON_SMALL,
                theme.muted,
            ))
            .child(screen.label(t("Auto-saved")));
        div()
            .id("pages")
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .w_full()
            .gap(px(space::L))
            .px(px(space::L))
            .pt(px(space::XS))
            .pb(px(space::L))
            .child(group(first))
            .when(!second.is_empty(), |l| l.child(group(second)))
            .child(group(vec![self
                .more_row(theme, screen, cx)
                .into_any_element()]))
            .child(saved)
    }

    /// At a narrow width, under the pages: the commands a computer's toolbar and menus hold
    /// (start a queue, the speed limiter, the scheduler, import and export), which the phone's
    /// top bar held behind a ⋯ (the maintainer, 2026-12-14: "it can be done by settings").
    fn more_row(&self, theme: Theme, screen: &Screen, cx: &mut Context<Self>) -> Stateful<Div> {
        let words = t("More options");
        let entry = gpui::div()
            .id("more-options")
            .on_click(cx.listener(|this, _, window, cx| {
                this.cancel(window);
                if let Some(view) = this.view.upgrade() {
                    view.update(cx, |view, cx| view.open_overflow(cx));
                }
            }));
        phone_entry(
            entry,
            "icons/list-check.svg",
            screen.label(words).into_any_element(),
            theme,
        )
    }

    /// A page's entry in the list of pages, chosen by a click, Space or Return, the arrows
    /// moving from page to page. Beside a page, a source list's row: its picture and name on one
    /// line, as the main window's side panel draws a place, what it holds said at the top of the
    /// page. At a phone's width, where the list is a screen of its own, a row with
    /// what it holds under its name and an arrow on.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn page_tab(
        &self,
        tab: Tab,
        words: &'static str,
        summary: String,
        narrow: bool,
        theme: Theme,
        screen: &Screen,
        cx: &Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let entry = div()
            .id(SharedString::from(words))
            .on_click(cx.listener(move |this, _, _, cx| this.show(tab, cx)))
            // On the pages' strip, the arrows move from page to page, the keyboard's
            // place with them, as a tab view's do.
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    let by = match event.keystroke.key.as_str() {
                        "left" | "up" => -1,
                        "right" | "down" => 1,
                        _ => return,
                    };
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    cx.stop_propagation();
                    let tabs = this.tabs();
                    let at = tabs.iter().position(|(t, _)| *t == tab).unwrap_or(0);
                    let last = tabs.len() - 1;
                    // Not round the end, where the next place to go is another control.
                    if (by < 0 && at == 0) || (by > 0 && at == last) {
                        return;
                    }
                    this.step_page(by, cx);
                    if by > 0 {
                        window.focus_next(cx);
                    } else {
                        window.focus_prev(cx);
                    }
                }),
            );
        if narrow {
            self.phone_row(entry, tab, words, summary, theme, screen)
        } else {
            self.source_row(entry, tab, words, theme, screen)
        }
    }

    /// Beside a page: the side panel's row (`window::sidebar`), its height, margins, picture and
    /// chosen look, so Options and the main window read as one.
    fn source_row(
        &self,
        entry: gpui::Stateful<gpui::Div>,
        tab: Tab,
        words: &'static str,
        theme: Theme,
        screen: &Screen,
    ) -> gpui::Stateful<gpui::Div> {
        let on = self.tab == tab;
        // No tooltip of what it holds: the page says it under its name, and the tooltip, shown
        // as a click left the pointer on the row, hid the page's first heading.
        crate::window::sidebar::source_row(entry, on, picture(tab), theme)
            .child(crate::window::sidebar::row_words(screen.label(t(words))))
    }

    /// At a phone's width, the list a screen of its own: the side panel's row (its picture, its
    /// name in the body's weight, its fill under the pointer or a finger), grown to a finger's
    /// height with what the page holds under its name, and an arrow on to it. The rows set apart
    /// by space, as the side panel's are, not by lines (`better-layout`); a semibold name over
    /// each read as six headings (rule 4: bold is a group's heading).
    fn phone_row(
        &self,
        entry: gpui::Stateful<gpui::Div>,
        tab: Tab,
        words: &'static str,
        summary: String,
        theme: Theme,
        screen: &Screen,
    ) -> gpui::Stateful<gpui::Div> {
        let words = div()
            .flex()
            .flex_col()
            .gap(px(space::XXS))
            .child(
                div()
                    .text_color(theme.text)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(screen.label(t(words))),
            )
            .when(!summary.is_empty(), |d| {
                d.child(
                    div()
                        .text_size(px(native::SMALL_TEXT))
                        .line_height(gpui::relative(1.35))
                        .text_color(theme.muted)
                        .line_clamp(2)
                        .text_ellipsis()
                        .child(screen.label(summary)),
                )
            });
        phone_entry(entry, picture(tab), words.into_any_element(), theme)
    }
}

/// Where a phone row's words start: its margin, the picture's round and the gap after it.
const PHONE_TEXT_AT: f32 = space::L + PHONE_ROUND + space::L;
/// The round a phone row's picture sits in.
const PHONE_ROUND: f32 = 36.0;

/// A phone's row in a grouped list: its picture in a round, its words, an arrow on; a
/// finger's press shown as it lands.
fn phone_entry(
    entry: Stateful<Div>,
    picture: &'static str,
    words: gpui::AnyElement,
    theme: Theme,
) -> Stateful<Div> {
    entry
        .flex()
        .map(crate::window::mirror::row)
        .items_center()
        .gap(px(space::L))
        .px(px(space::L))
        .py(px(space::M))
        .min_h(px(space::TOUCH + space::S))
        .cursor_pointer()
        .map(|d| crate::widgets::press::first(d, 0.0, theme))
        .active(move |s| s.bg(theme.pressed_soft()))
        .child(
            div()
                .size(px(PHONE_ROUND))
                .flex_none()
                .rounded_full()
                // The bar's blue, soft, the picture in it full (the maintainer's reference,
                // 2026-12-17).
                .bg(gpui::Rgba {
                    a: 0.12,
                    ..theme.bar
                })
                .flex()
                .items_center()
                .justify_center()
                .child(native::icon(picture, native::ICON, theme.bar)),
        )
        .child(div().flex_1().min_w_0().child(words))
        .child(native::icon(
            crate::window::mirror::forward(),
            native::ICON_SMALL,
            theme.muted,
        ))
}

/// The page shown, at its top beside the list and over it at a phone's width: its name and what
/// it holds, as the list said them under each name before (`docs/behaviour-contract.md` B43).
/// The name a title's figure: at 16 it
/// was 1.2 times a computer's body and hardly larger than a phone's (15).
pub(super) fn page_heading(
    words: &'static str,
    summary: String,
    theme: Theme,
    screen: &Screen,
) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(space::XXS))
        // One room under the name, whatever comes first under it (`Page::section`).
        .pb(px(space::M))
        .child(
            div()
                .text_size(px(native::FIGURE_TEXT))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(screen.label(t(words))),
        )
        .when(!summary.is_empty(), |d| {
            d.child(
                div()
                    .text_size(px(native::SMALL_TEXT))
                    .text_color(theme.muted)
                    .child(screen.label(summary)),
            )
        })
}

/// A page's picture beside its name in the list, as the side panel's places have one.
fn picture(tab: Tab) -> &'static str {
    match tab {
        Tab::General => "icons/sliders.svg",
        Tab::FileTypes => "icons/grabber.svg",
        Tab::SaveTo => "icons/place-folder.svg",
        Tab::Downloads => "icons/place-all.svg",
        Tab::Advanced => "icons/page-advanced.svg",
        Tab::Connectors => "icons/link.svg",
        Tab::SiteLogins => "icons/page-sign-ins.svg",
    }
}

/// The side panel's and the rail's face beside a page: the main window's side panel's colour,
/// its height, a line at its edge.
fn panel(wide: f32, theme: Theme) -> Div {
    div()
        .flex_none()
        .w(px(wide))
        .h_full()
        .flex()
        .flex_col()
        .bg(crate::window::theme::frame(theme.sidebar))
        .map(|panel| {
            if crate::window::mirror::rtl() {
                panel.border_l_1()
            } else {
                panel.border_r_1()
            }
        })
        .border_color(theme.separator)
}

impl Options {
    /// Beside a page, the list of pages as the dialog's side panel: Find a setting (`search`) at
    /// its top, Collapse sidebar at its foot, as the main window's.
    pub(super) fn side_panel(
        &self,
        search: Div,
        list: Option<Stateful<Div>>,
        theme: Theme,
        screen: &Screen,
        cx: &mut Context<Self>,
    ) -> Div {
        panel(super::PAGES_WIDTH, theme)
            .child(
                div()
                    .px(px(space::M))
                    .pt(px(space::L))
                    .pb(px(space::M))
                    .child(search),
            )
            .children(list)
            .child(screen.mark(
                t("Collapse sidebar"),
                crate::window::sidebar::collapse_button(theme).on_click(cx.listener(
                    |this, _, window, cx| {
                        // The rail has no field to say what the page is narrowed to.
                        this.search.update(cx, |s, cx| s.set_value("", window, cx));
                        this.shut_pages(true, cx);
                    },
                )),
            ))
    }

    /// The list of pages shut, as the main window's rail: Find a setting (which opens the list
    /// at its field), each page's picture, named on hover, and Expand sidebar at the foot.
    pub(super) fn page_rail(
        &self,
        tabs: &[(Tab, &'static str)],
        theme: Theme,
        screen: &Screen,
        cx: &mut Context<Self>,
    ) -> Div {
        use crate::window::sidebar::{expand_button, rail_button, RAIL};
        let find = rail_button(
            "rail-find",
            t("Find a setting").into(),
            "icons/search.svg",
            false,
            theme,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            this.shut_pages(false, cx);
            this.search.update(cx, |s, cx| s.focus(window, cx));
        }));
        let pages: Vec<_> = tabs
            .iter()
            .map(|&(tab, words)| {
                let on = self.tab == tab;
                let page = rail_button(words, t(words).into(), picture(tab), on, theme)
                    .on_click(cx.listener(move |this, _, _, cx| this.show(tab, cx)));
                screen.mark(t(words), page)
            })
            .collect();
        panel(RAIL, theme)
            .items_center()
            .child(
                div()
                    .id("pages-rail")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .py(px(space::S))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(space::XXS))
                    .child(screen.mark(t("Find a setting"), find))
                    .children(pages),
            )
            .child(
                div().mb(px(space::S)).child(
                    screen.mark(
                        t("Expand sidebar"),
                        expand_button(theme)
                            .on_click(cx.listener(|this, _, _, cx| this.shut_pages(false, cx))),
                    ),
                ),
            )
    }

    /// The list of pages shut or opened, and kept so for the next time.
    fn shut_pages(&mut self, shut: bool, cx: &mut Context<Self>) {
        self.pages_shut = shut;
        if let Some(view) = self.view.upgrade() {
            view.read(cx)
                .backend
                .keep_look(|settings| settings.options_pages_shut = shut);
        }
        cx.notify();
    }
}

/// A page's name with "Auto-saved" at its trailing end where each change is in force as it
/// is made: a tick in the success colour and the words, small, in a pill.
pub(super) fn with_saved(
    heading: gpui::Div,
    instant: bool,
    theme: Theme,
    screen: &Screen,
) -> gpui::Div {
    if !instant {
        return heading;
    }
    let words = t("Auto-saved");
    div()
        .flex()
        .map(crate::window::mirror::row)
        .items_start()
        .justify_between()
        .gap(px(space::M))
        .child(heading.flex_1().min_w_0())
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(space::XXS))
                .px(px(space::S))
                .py(px(space::XXS))
                .rounded_full()
                .border_1()
                .border_color(theme.separator)
                .bg(theme.field)
                .text_size(px(native::SMALL_TEXT))
                .text_color(theme.muted)
                .child(native::icon(
                    "icons/check.svg",
                    native::ICON_SMALL,
                    theme.success,
                ))
                .child(screen.label(words)),
        )
}
