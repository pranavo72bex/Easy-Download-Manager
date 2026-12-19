// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The rows of the place chosen as cards, at a phone's width: each its file's kind and name,
//! its progress bar, its size (what has come of it while it is not finished), its speed, its
//! time left and its state, in the table's own words (`table::words`). A tap opens a card as a
//! double-click opens a row; its Stop or Resume button does that in one tap; its ⋯, a long
//! press or a right-click opens its row menu as a sheet.

use edm_core::{Entry, State};
use edm_desktop_base::columns::Column;
use edm_desktop_base::i18n::t;
use gpui::{div, prelude::*, uniform_list, Context, SharedString};

use crate::widgets::space;
use crate::window::list::{kind_picture, Downloads};
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// A card's height, in points: a name, a bar and two lines of figures, a finger's room around
/// (well over `space::TOUCH`). 80 on a phone: a running card's three lines take about 58, and
/// at 92 a phone showed four cards where it holds five (unslop review on the emulator; a
/// Material three-line item is 88, a two-line one 72).
pub(crate) const CARD_HEIGHT: f32 = if crate::platform::ON_A_PHONE {
    80.0
} else {
    84.0
};

/// A card's file name, as a phone's lists set an item's first line (Material's 16 sp).
const NAME_TEXT: f32 = if crate::platform::ON_A_PHONE {
    15.0
} else {
    16.0
};
/// A card's line of state and figures (Material's 13 sp supporting text).
const META_TEXT: f32 = if crate::platform::ON_A_PHONE {
    crate::widgets::native::SMALL_TEXT
} else {
    13.0
};
/// The tile of the file's kind at a card's start.
const TILE: f32 = 44.0;
/// The round Stop or Resume button.
const QUICK: f32 = 40.0;

/// What a card's round button does.
#[derive(Clone)]
pub(crate) enum Quick {
    /// Runs this command on the card.
    Run(edm_shell::app::commands::Command),
    /// Stops sharing the whole torrent whose files are here.
    StopSharing(String),
}

/// The cards of the place chosen, only those on screen laid out, scrolled as the table is.
pub(super) fn cards(
    view: &Downloads,
    theme: Theme,
    cx: &mut Context<Downloads>,
) -> impl IntoElement {
    let screen = view.screen.clone();
    let count = view.list.shown.len();
    uniform_list(
        "cards",
        count,
        cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
            let _drawing = edm_shell::app::costs::drawing();
            this.laid_out(range.clone(), cx);
            let categories = this.known.drawn.categories();
            let drawn = range
                .filter_map(|i| {
                    this.list
                        .shown
                        .get(i)
                        .and_then(|&r| this.rows.get(r))
                        .map(|row| (i, row))
                })
                .map(|(i, row)| {
                    let kind = this.list.places.placed(row, &categories).0;
                    let chosen = this.list.selected.contains(&row.id);
                    // A card just added fades in, as a list's row does.
                    crate::window::table::arriving(
                        row.id,
                        div().child(card(this, row, i, kind, chosen, theme, &screen, cx)),
                    )
                })
                .collect::<Vec<_>>();
            drawn
        }),
    )
    .track_scroll(&view.list.scroll)
    .flex_1()
    // The last card can be scrolled clear of the floating Add URL button over the list.
    .pb(px(super::FLOATING + 2.0 * space::XL))
}

/// What a card says of its size: what has come of the whole while it is not finished, the
/// whole once it is.
fn size_words(row: &Entry) -> String {
    let size = edm_desktop_base::rows::size_of(row);
    let going = !matches!(row.state, State::Completed) && row.progress.downloaded > 0;
    if going && !size.is_empty() {
        format!(
            "{} / {size}",
            edm_desktop_base::format::bytes(row.progress.downloaded)
        )
    } else {
        size
    }
}

/// What a card's round button does, with its picture and words: Stop while it runs or waits,
/// Resume while stopped or failed, Stop sharing for a whole torrent still shared; none else.
pub(crate) fn quick_of(row: &Entry) -> Option<(Quick, &'static str, &'static str)> {
    match row.state {
        State::Running | State::Queued => Some((
            Quick::Run(edm_shell::app::commands::Command::StopDownload),
            "icons/stop.svg",
            t("Stop"),
        )),
        State::Paused | State::Failed(_) => Some((
            Quick::Run(edm_shell::app::commands::Command::DownloadNow),
            "icons/resume.svg",
            t(edm_desktop_base::rows::resume_word(&[row])),
        )),
        // A whole torrent still shared: its sharing stopped in a tap, as a phone's torrent
        // apps pause a seeding torrent.
        State::Completed
            if edm_core::is_torrent(&row.url)
                && edm_core::sharing(std::path::Path::new(&row.path)).is_some() =>
        {
            Some((
                Quick::StopSharing(row.path.clone()),
                "icons/stop.svg",
                t("Stop sharing"),
            ))
        }
        State::Completed | State::Cancelled => None,
    }
}

/// A card's state in its colour: going in the accent, failed in the warning's, finished in the
/// secondary colour beside its green tick (`state_mark`), as the computer's list says it; a
/// list of finished cards was a column of green words as loud as a failure. On a chosen card,
/// the choice's.
fn state_colour(row: &Entry, chosen: bool, theme: Theme) -> gpui::Rgba {
    if chosen {
        return theme.chosen().text;
    }
    match row.state {
        State::Running => theme.accent_text,
        State::Failed(_) => theme.warning,
        _ => theme.muted,
    }
}

/// A card's line under its bar: on the left its state and size (for a running torrent, who it
/// comes from), on the right its speed (for a whole torrent still shared, what it sends).
/// A finished card's state and size are two pieces (the third, its size, apart): one string
/// mixed a language read right to left with a Latin unit and read "MB 2.1" in Hebrew (unslop
/// review, references/rtl.md).
fn figures(row: &Entry, status: &str, speed: String) -> (String, Option<String>, String) {
    let swarm = edm_core::is_torrent(&row.url)
        .then(|| edm_desktop_base::rows::swarm_of(row.id))
        .flatten();
    let size = size_words(row);
    let left = if size.is_empty() || matches!(row.state, State::Failed(_)) {
        status.to_string()
    } else if row.state == State::Running {
        // How far it is, the bar shows already: what has come of the whole is said.
        match swarm {
            Some(swarm) => edm_desktop_base::i18n::tf(
                "{} seeders · {} leechers",
                &[&swarm.seeders, &swarm.leechers()],
            ),
            None => size,
        }
    } else {
        return (
            status.to_string(),
            Some(size),
            right_figures(row, swarm, speed),
        );
    };
    (left, None, right_figures(row, swarm, speed))
}

/// A card's figures at its line's end: its speed, or what a shared torrent sends.
fn right_figures(row: &Entry, swarm: Option<edm_core::Swarm>, speed: String) -> String {
    match swarm {
        Some(swarm) if row.state == State::Completed && swarm.connected > 0 => {
            edm_desktop_base::i18n::tf(
                "↑ {} · {} leechers",
                &[
                    &edm_desktop_base::format::rate(swarm.upload_speed),
                    &swarm.leechers(),
                ],
            )
        }
        _ => speed,
    }
}

/// A card's first line: its name, cut in its middle, and the time left beside it.
fn name_line(name: SharedString, left: String, card_theme: Theme, screen: &Screen) -> gpui::Div {
    div()
        .flex()
        .map(crate::window::mirror::row)
        .items_center()
        .gap(px(space::M))
        .child(
            div()
                .flex_1()
                // A few letters of the name stay, whatever the figures beside
                // it: they give up their room first.
                .min_w(px(NAME_LEAST))
                .overflow_hidden()
                .whitespace_nowrap()
                // Cut in its middle, as the list's is: its extension stays.
                .text_ellipsis_middle()
                .text_size(px(NAME_TEXT))
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(screen.label(name)),
        )
        .when(!left.trim().is_empty(), |line| {
            // Able to be cut, as `small` is: at 360 points and a larger
            // text size a fixed "Calculating…" left the name a few letters.
            line.child(small(left, card_theme.muted, screen))
        })
}

/// The least a card's name is drawn, in points: its first letters beside any figures.
const NAME_LEAST: f32 = 64.0;

/// A card's small words, cut with "…" where they do not fit.
fn small(words: String, colour: gpui::Rgba, screen: &Screen) -> gpui::Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(META_TEXT))
        .text_color(colour)
        // Its figures one width, as the list's are.
        .font_features(crate::widgets::native::figures())
        .child(screen.label(SharedString::from(words)))
}

/// `line` with " · " and a card's size after its state, the size cut first where the line is
/// short, so the state's percentage is not cut to "Stopped · 9…" (issue #136).
fn with_size(line: gpui::Div, size: String, theme: Theme, screen: &Screen) -> gpui::Div {
    line.child(small("·".into(), theme.muted, screen))
        .child(small(size, theme.muted, screen).flex_shrink(1000.0))
}

/// A round button on a card, a finger's size, whose tap is its own and not the card's.
fn round(
    id: (&'static str, usize),
    _words: SharedString,
    theme: Theme,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(space::TOUCH))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .active(move |b| b.bg(theme.control))
        .map(|b| crate::widgets::press::first(b, space::TOUCH / 2.0, theme))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// Row `row`, the `i`th shown, as a card: its kind's tile, its name and time left, its bar and
/// figures, its round button and its menu.
#[allow(clippy::too_many_arguments)]
fn card(
    view: &Downloads,
    row: &Entry,
    _i: usize,
    kind: Option<edm_core::Category>,
    chosen: bool,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> gpui::AnyElement {
    let id = row.id;
    let name = crate::window::table::shown_name(row, &view.known.shown_names);
    let menu_of = name.clone();
    let status = edm_desktop_base::rows::short_failure(row)
        .unwrap_or_else(|| edm_desktop_base::rows::status_of(row));
    let whens = &view.known.whens;
    let speed = crate::window::table::words(Column::Rate, row, whens);
    let left = time_left(row, whens);
    let choosing = view.layout.narrow.choosing;
    // Chosen, the card is marked as Options marks its chosen page: the accent's soft tint and its
    // bar at the leading edge, every word in the text's colour (`Theme::chosen`).
    let card_theme = if chosen { theme.chosen() } else { theme };
    let (left_words, size_after, right_words) = figures(row, &status, speed);
    div()
        .id(("card", id as usize))
        // Where the keys stand, said as the keyboard's place (as the table's row).
        .when(view.list.cursor == Some(id), |r| r)
        .w_full()
        .h(px(CARD_HEIGHT))
        // Its tile at the right, its buttons at the left, where the window is mirrored: the phone's
        // layout was not mirrored.
        .map(|card| {
            if crate::window::mirror::rtl() {
                card.pr(px(space::L)).pl(px(space::XS))
            } else {
                card.pl(px(space::L)).pr(px(space::XS))
            }
        })
        .flex()
        .map(crate::window::mirror::row)
        .items_center()
        .gap(px(space::M))
        .border_b_1()
        .border_color(theme.separator)
        .when(chosen, |c| {
            c.bg(theme.chosen_soft())
                .child(crate::window::sidebar::chosen_bar(theme))
        })
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |view, event: &gpui::MouseDownEvent, _, cx| {
                view.card_pressed(id, event.position, cx);
            }),
        )
        // A finger that moves is scrolling the list: no long press.
        .on_mouse_move(
            cx.listener(move |view, event: &gpui::MouseMoveEvent, _, _| {
                view.card_moved(id, event.position);
            }),
        )
        .on_scroll(cx.listener(|view, _, _, _| {
            view.layout.narrow.pressed = None;
        }))
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener(move |view, _, _, cx| view.open_card_menu(id, cx)),
        )
        .on_click(cx.listener(move |view, event: &gpui::ClickEvent, _, cx| {
            if !event.standard_click() {
                return;
            }
            view.card_tapped(id, event.click_count(), cx);
        }))
        .relative()
        // A finger's press shown as it lands.
        .map(|card| crate::widgets::press::first(card, 0.0, theme))
        // A finger held on it: GPUI's own long press, claimed so it is no tap.
        .child(long_press_layer(id, cx))
        .child(tile(kind, choosing && chosen, card_theme))
        // Its name and time left, its bar, and a line of its state and figures.
        .child(card_info(
            row,
            name,
            left,
            left_words,
            size_after,
            right_words,
            chosen,
            card_theme,
            theme,
            screen,
        ))
        // While several are being chosen the top bar acts on them: a card's own buttons stood
        // beside the choice, to act on one card alone (unslop review on the emulator).
        .when_some(quick_of(row).filter(|_| !choosing), |card, quick| {
            card.child(quick_button(id, quick, false, theme, screen, cx))
        })
        // Its menu.
        .when(!choosing, |card| {
            card.child(
                // Named with its download, as a screen reader moves from card to card; a finger's
                // whole 48 points. Matches the quick button's bordered face so both cardside
                // buttons look like buttons, not one button and one floating icon.
                round(
                    ("card-menu", id as usize),
                    format!("{}, {menu_of}", t("Row menu")).into(),
                    theme,
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.open_card_menu(id, cx);
                }))
                .child(
                    div()
                        .size(px(QUICK))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(if chosen {
                            card_theme.text
                        } else {
                            theme.control_border
                        })
                        .when(!chosen, |b| b.bg(theme.control))
                        .child(
                            screen.mark(
                                t("Row menu"),
                                gpui::svg()
                                    .path("icons/more-vertical.svg")
                                    .size(px(crate::widgets::native::ICON_LARGE))
                                    .text_color(card_theme.muted),
                            ),
                        ),
                ),
            )
        })
        .into_any_element()
}

/// A card's name and time left, its bar, and a line of its state and figures.
#[allow(clippy::too_many_arguments)]
fn card_info(
    row: &Entry,
    name: SharedString,
    left: String,
    left_words: String,
    size_after: Option<String>,
    right_words: String,
    chosen: bool,
    card_theme: Theme,
    theme: Theme,
    screen: &Screen,
) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(space::S))
        .child(name_line(name, left, card_theme, screen))
        .children(card_bar(row, card_theme))
        .child(
            div()
                .flex()
                .map(crate::window::mirror::row)
                .justify_between()
                .gap(px(space::M))
                // A mark told by its shape, then the words.
                .child(
                    div()
                        .flex()
                        .map(crate::window::mirror::row)
                        .items_center()
                        .gap(px(space::XS))
                        .min_w_0()
                        .children(crate::window::table::state_mark(&row.state, card_theme))
                        .child(small(left_words, state_colour(row, chosen, theme), screen))
                        .when_some(size_after, |line, size| {
                            with_size(line, size, card_theme, screen)
                        }),
                )
                // Cut with "…" where the card is narrow, not run under its buttons; cut
                // first, so what has come of the whole stays whole (at 360 points both
                // were cut: "852.0 KB / 2.1…", "311.2 K…").
                .child(small(right_words, card_theme.muted, screen).flex_shrink(1000.0)),
        )
}

/// A card's kind, its picture on a tile of its colour; `ticked` (chosen among several), a tick
/// on the accent, as a phone's own lists mark what is chosen: a soft tint alone was hard to see.
fn tile(kind: Option<edm_core::Category>, ticked: bool, card_theme: Theme) -> gpui::Div {
    if ticked {
        return div()
            .flex_none()
            .size(px(TILE))
            .rounded(px(TILE / 4.0))
            .flex()
            .items_center()
            .justify_center()
            .bg(card_theme.accent)
            .child(
                gpui::svg()
                    .path("icons/check.svg")
                    .size(px(24.0))
                    .text_color(card_theme.on_accent),
            );
    }
    let (picture, tint) = kind_picture(kind, card_theme);
    div()
        .flex_none()
        .size(px(TILE))
        .rounded(px(TILE / 4.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::Rgba { a: 0.16, ..tint })
        .child(gpui::svg().path(picture).size(px(24.0)).text_color(tint))
}

/// A card's round button, doing what [`quick_of`] says.
fn quick_button(
    id: edm_core::Id,
    (command, picture, words): (Quick, &'static str, &'static str),
    chosen: bool,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> gpui::Stateful<gpui::Div> {
    let card_theme = if chosen { theme.chosen() } else { theme };
    // A finger's 48 points to hit, its 40-point ring drawn inside (the ring was
    // the whole of what could be hit).
    round(("card-quick", id as usize), words.into(), theme)
        .on_click(cx.listener(move |view, _, _, cx| {
            view.choose_card(id);
            match &command {
                Quick::Run(command) => view.run(*command, cx),
                Quick::StopSharing(path) => {
                    edm_core::stop_sharing(std::path::Path::new(path));
                }
            }
            cx.notify();
        }))
        .child(
            div()
                .size(px(QUICK))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(if chosen {
                    card_theme.text
                } else {
                    theme.control_border
                })
                // A button's face, as every button has: where a look draws controls by their face
                // and no edge (macOS's dark), an edge alone left a bare triangle, not a button.
                .when(!chosen, |b| b.bg(theme.control))
                .child(
                    screen.mark(
                        words,
                        // In the words' colour: the accent is for a fill, the chosen and progress,
                        // not a button's picture.
                        gpui::svg()
                            .path(picture)
                            .size(px(crate::widgets::native::ICON_LARGE))
                            .text_color(card_theme.text),
                    ),
                ),
        )
}

/// A layer over card `id` that takes GPUI's long press on it (a phone's touch held still, which
/// the platform's gesture recogniser reports as `LongPressEvent`, not as a held button): the
/// card's menu opens while the finger is still down, and the press is claimed, so it is not
/// also a tap that opens the download.
fn long_press_layer(id: edm_core::Id, cx: &mut Context<Downloads>) -> gpui::AnyElement {
    held_layer(cx, move |view, cx| {
        view.layout.narrow.pressed = None;
        view.layout.narrow.held_open = Some(id);
        view.open_card_menu(id, cx);
    })
}

/// A layer, over all of what it is put in, that runs `on_hold` when a finger is held still on
/// it (GPUI's `LongPressEvent`) and claims the press.
pub(crate) fn held_layer(
    cx: &mut Context<Downloads>,
    on_hold: impl Fn(&mut Downloads, &mut Context<Downloads>) + Clone + 'static,
) -> gpui::AnyElement {
    let view = cx.entity().downgrade();
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let view = view.clone();
            let on_hold = on_hold.clone();
            window.on_mouse_event(move |event: &gpui::LongPressEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Bubble
                    || event.phase != gpui::TouchPhase::Started
                    || !bounds.contains(&event.start_position)
                {
                    return;
                }
                window.prevent_default();
                // Felt, as a phone's own long press is.
                edm_desktop_base::phone::felt();
                cx.stop_propagation();
                let _ = view.update(cx, |view, cx| on_hold(view, cx));
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

/// How far, in points, a finger may move from where it pressed a card and still be holding it:
/// past it, it is scrolling the list.
const MOVED_FROM_PRESS: f32 = 10.0;

impl Downloads {
    /// A tap on card `id`: held long, its menu; on the card already chosen alone, or twice,
    /// what a double-click on its row does (Options › General); else the card chosen alone.
    fn card_tapped(&mut self, id: edm_core::Id, clicks: usize, cx: &mut Context<Self>) {
        // The lift after a long press that already opened the menu.
        if self.layout.narrow.held_open.take() == Some(id) {
            self.layout.narrow.pressed = None;
            return;
        }
        // Choosing several: the card ticked or unticked; none left ends the choosing.
        if self.layout.narrow.choosing {
            // The press is over: its timer must not open the menu as well.
            self.layout.narrow.pressed = None;
            if !self.list.selected.remove(&id) {
                self.list.selected.insert(id);
            }
            self.list.cursor = Some(id);
            if self.list.selected.is_empty() {
                self.layout.narrow.choosing = false;
            }
            cx.notify();
            return;
        }
        let held = self
            .layout
            .narrow
            .pressed
            .take()
            .filter(|(pressed, _)| *pressed == id)
            .is_some_and(|(_, at)| at.elapsed() >= super::LONG_PRESS);
        if held {
            self.open_card_menu(id, cx);
            return;
        }
        // A tap opens the card, as a phone's list opens what is tapped: what a double-click on
        // its row does (Options › General), the card chosen first so the menus speak of it.
        let _ = clicks;
        self.choose_card(id);
        self.double_click(id, cx);
        cx.notify();
    }

    /// A finger down on card `id` at `from`: held there for `LONG_PRESS`, the card's menu opens
    /// while it is still down, as a phone's long press does.
    pub(crate) fn card_pressed(
        &mut self,
        id: edm_core::Id,
        from: gpui::Point<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        let at = std::time::Instant::now();
        self.layout.narrow.pressed = Some((id, at));
        self.layout.narrow.pressed_from = Some(from);
        self.layout.narrow.held_open = None;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(super::LONG_PRESS).await;
            let _ = this.update(cx, |view, cx| {
                // Still the same press, not lifted, moved or scrolled since.
                if view.layout.narrow.pressed != Some((id, at)) {
                    return;
                }
                view.layout.narrow.pressed = None;
                view.layout.narrow.held_open = Some(id);
                view.open_card_menu(id, cx);
            });
        })
        .detach();
    }

    /// The finger moved over card `id` to `to`: past a few points from where it went down, the
    /// press is a scroll, not a long press.
    pub(crate) fn card_moved(&mut self, id: edm_core::Id, to: gpui::Point<gpui::Pixels>) {
        let Some(((pressed, _), from)) = self
            .layout
            .narrow
            .pressed
            .zip(self.layout.narrow.pressed_from)
        else {
            return;
        };
        let (dx, dy) = (f32::from(to.x - from.x), f32::from(to.y - from.y));
        if pressed != id || dx * dx + dy * dy > MOVED_FROM_PRESS * MOVED_FROM_PRESS {
            self.layout.narrow.pressed = None;
        }
    }

    /// The finger lifted from card `id`, as a tap ends: what [`Self::card_tapped`] makes of it.
    #[cfg(test)]
    pub(crate) fn card_lifted(&mut self, id: edm_core::Id, cx: &mut Context<Self>) {
        self.card_tapped(id, 1, cx);
    }

    /// Card `id` chosen alone, as a click chooses a row.
    fn choose_card(&mut self, id: edm_core::Id) {
        self.click_row(id, false, false);
    }
}

/// A card's time left once it is known: "Calculating…" said nothing the bar under it did not,
/// and took the name's room ("ubuntu-24.0…64.iso" on the emulator, unslop review).
fn time_left(row: &Entry, whens: &edm_desktop_base::format::Whens) -> String {
    if row.state == State::Running && row.progress.eta.is_none() {
        String::new()
    } else {
        // The card's room is short: the largest unit alone (`format::Form`).
        match row.progress.eta {
            Some(eta) if row.state == State::Running => {
                edm_desktop_base::format::span_in(eta, edm_desktop_base::format::Form::Short)
            }
            _ => crate::window::table::words(Column::TimeLeft, row, whens),
        }
    }
}

/// A card's bar under its name. None on a finished card, its tick says it, but one
/// just finished fills and fades rather than vanishing; nor on a failed one, an
/// empty track under "This link no longer works" said nothing (unslop review, 2026-11-27).
fn card_bar(row: &Entry, card_theme: Theme) -> Option<gpui::AnyElement> {
    crate::window::table::row_bar(row, card_theme)
}
