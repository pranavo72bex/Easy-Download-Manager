// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The bottom navigation at a phone's width, as a phone's download and torrent apps have one
//! (the maintainer, 2026-11-21): All, Unfinished and Finished a thumb's tap away, and Options.
//! Every other place (the categories and queues) is the drawer's, opened by the top bar's ☰ at
//! its top left (the maintainer, 2026-12-14: "add the Places in top left on mobile view as
//! hamburger menu"). A place is the side panel's own, chosen as the side panel chooses it
//! (`Downloads::choose`).

use edm_desktop_base::i18n::t;
use edm_shell::app::places::Place;
use gpui::{div, prelude::*, Context, Div, SharedString, Stateful};

use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The bar's height: 60, the design spec's (2026-12-14; it was 68), above the room a phone's
/// own navigation bar keeps under it.
pub(crate) const HEIGHT: f32 = 60.0;

/// A tab's picture, as Material's: 24 points.
const ICON: f32 = 24.0;

/// The height of the pill behind a tab's picture, which marks the tab shown and a finger's press.
const PILL: f32 = 30.0;

/// What a tab does.
#[derive(Clone)]
pub(crate) enum Tab {
    /// Shows this place's rows.
    Place(Place),
    /// Opens Options, as the menu's Options does.
    Options,
}

impl Downloads {
    /// A tab of the bar chosen from another window (Options): what the tap does at home.
    pub(crate) fn go_to_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.layout.narrow.sheet = None;
        match tab {
            Tab::Place(place) => {
                self.layout.narrow.drawer = None;
                self.choose(place);
            }
            Tab::Options => {}
        }
        cx.notify();
    }
}

/// Which of the bar's four tabs is lit for `place`: the Downloads tab holds its own pills'
/// places and the places the drawer opens under it (a category other than Videos, a category
/// of one's own, a queue), so a person can always tell where they are; Videos and Torrents
/// light on their own tabs. Options lights on Options' own screen.
pub(crate) fn lit_tabs(place: &Place) -> [bool; 4] {
    match place {
        Place::Kind(edm_core::Category::Videos) => [false, true, false, false],
        Place::Torrents => [false, false, true, false],
        _ => [true, false, false, false],
    }
}

/// The bottom navigation.
pub(super) fn bottom_nav(
    view: &Downloads,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> Stateful<Div> {
    let place = &view.list.place;
    let lit = lit_tabs(place);
    nav(
        lit,
        theme,
        screen,
        cx,
        |view: &mut Downloads, tab, _, cx| {
            match &tab {
                Tab::Place(place) => {
                    view.layout.narrow.drawer = None;
                    view.layout.narrow.sheet = None;
                    view.choose(place.clone());
                }
                Tab::Options => {
                    view.layout.narrow.drawer = None;
                    view.layout.narrow.sheet = None;
                    view.open_options(cx);
                }
            }
            cx.notify();
        },
    )
}

/// The bar of four tabs, `lit` saying which is shown, for any screen of the phone's: a tap is
/// handed to `act` with the tab (Options draws the same bar, as the reference's Settings does).
pub(crate) fn nav<V: 'static>(
    lit: [bool; 4],
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<V>,
    act: impl Fn(&mut V, Tab, &mut gpui::Window, &mut Context<V>) + 'static,
) -> Stateful<Div> {
    let act = std::rc::Rc::new(act);
    let tabs = [
        (
            Tab::Place(Place::All),
            "icons/place-all.svg",
            t("Downloads"),
            lit[0],
        ),
        (
            Tab::Place(Place::Kind(edm_core::Category::Videos)),
            "icons/kind-videos.svg",
            t("Videos"),
            lit[1],
        ),
        (
            Tab::Place(Place::Torrents),
            "icons/place-torrents.svg",
            t("Torrents"),
            lit[2],
        ),
        (Tab::Options, "icons/options.svg", t("Options"), lit[3]),
    ];
    // A docked bottom navigation bar across the screen's foot, a line over it (the maintainer,
    // 2026-12-15: the floating bar overlapped; "use bottom navigation bar").
    div()
        .id("bottom-nav")
        .flex_none()
        .w_full()
        .h(px(HEIGHT))
        .flex()
        .items_center()
        .px(px(space::XS))
        // From the right where the window is mirrored: "All" stood at the left in Arabic and
        // Hebrew under a top bar read from the right (unslop review, references/rtl.md).
        .map(crate::window::mirror::row)
        .bg(theme.sidebar)
        .border_t_1()
        .border_color(theme.separator)
        .children(
            tabs.into_iter()
                .enumerate()
                .map(|(i, (tab, picture, words, lit))| {
                    tab_drawn(i, tab, picture, words, lit, theme, screen, cx, act.clone())
                }),
        )
}

/// What a tab's press does to the view drawing the bar.
type Act<V> = std::rc::Rc<dyn Fn(&mut V, Tab, &mut gpui::Window, &mut Context<V>)>;

/// One tab: its picture in a pill lit where it is the one shown, its word under it.
#[allow(clippy::too_many_arguments)]
fn tab_drawn<V: 'static>(
    i: usize,
    tab: Tab,
    picture: &'static str,
    words: &'static str,
    lit: bool,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<V>,
    act: Act<V>,
) -> impl IntoElement {
    let colour = if lit { theme.text } else { theme.muted };
    div()
        .id(("bottom-tab", i))
        .flex_1()
        // Each a quarter of the bar whatever its word: at 200% "Options" ran past the screen's
        // edge (better-layout review); a word too long for its quarter is cut with "…".
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(space::XS))
        .on_click(cx.listener(move |view, _, window, cx| act(view, tab.clone(), window, cx)))
        // A finger's press anywhere on the tab, shown on its pill as it lands.
        .map(|tab| crate::widgets::press::claims(tab, ("bottom-tab", i)))
        .child(
            div()
                .w(px(56.0))
                .h(px(PILL))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                // The chosen tab a soft tint of the accent with its picture in the accent, as the
                // computer's side panel marks its chosen place (`Theme::chosen_soft`) and as a
                // phone's tab bar marks its own: a solid accent pill was a second filled accent
                // beside the floating Add URL, the screen's one main action (rule 1).
                .when(lit, |pill| pill.bg(theme.chosen_soft()))
                .when(crate::widgets::press::SHOWN, |pill| {
                    pill.child(crate::widgets::press::face(
                        ("bottom-tab", i),
                        PILL / 2.0,
                        theme,
                    ))
                })
                .child(
                    gpui::svg()
                        .path(filled_if(picture, lit))
                        .size(px(ICON))
                        .text_color(if lit { theme.accent_text } else { colour }),
                ),
        )
        .child(
            div()
                .max_w_full()
                .px(px(space::XS))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(crate::widgets::native::CAPTION_TEXT))
                .text_color(colour)
                .when(lit, |d| d.font_weight(gpui::FontWeight::SEMIBOLD))
                .child(screen.label(SharedString::from(words))),
        )
}

/// `picture`'s filled form where its tab is lit: outline is a tab's picture, fill marks the one
/// shown (better-ui review; a phone's own tab bars do the same).
fn filled_if(picture: &'static str, lit: bool) -> &'static str {
    if !lit {
        return picture;
    }
    match picture {
        "icons/place-all.svg" => "icons/place-all-filled.svg",
        "icons/place-unfinished.svg" => "icons/place-unfinished-filled.svg",
        "icons/place-finished.svg" => "icons/place-finished-filled.svg",
        "icons/options.svg" => "icons/options-filled.svg",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    /// Each tab's filled picture is one EDM has: a missing one drew nothing on the lit tab.
    #[test]
    fn every_lit_tab_has_its_filled_picture() {
        for picture in [
            "icons/place-all.svg",
            "icons/place-unfinished.svg",
            "icons/place-finished.svg",
            "icons/options.svg",
        ] {
            let filled = super::filled_if(picture, true);
            assert_ne!(filled, picture);
            assert!(edm_assets::icon(filled).is_some(), "{filled}");
        }
    }
}
