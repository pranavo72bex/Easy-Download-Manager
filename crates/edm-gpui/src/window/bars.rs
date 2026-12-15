// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The bars above the list, each with its words and
//! its ways on: a download paused by itself for want of room or of its
//! drive (Choose another folder…, Resume); downloads that did not finish
//! (Retry all, Hide, until another fails); and, until the browser's
//! extension has spoken to EDM, the way to add it (each browser's page, Not
//! now).

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use edm_core::{Id, State};
use edm_desktop_base::i18n::{t, tf, tn};
use gpui::{div, prelude::*, Context};

use crate::widgets::native;
use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// Written once "Not now" is chosen on the add-to-browser bar.
const BROWSER_HINT_HIDDEN: &str = edm_core::paths::BROWSER_HINT_HIDDEN;

/// How long what was found about the browser's extension is believed before the add-to-browser
/// bar looks into it again.
const BROWSER_LOOKED_FOR: Duration = Duration::from_secs(3);

/// The room a bar's sentence asks for before its buttons go under it (`words`).
const BAR_WORDS_BASIS: f32 = if crate::platform::ON_A_PHONE {
    120.0
} else {
    300.0
};

/// The least width of the browser bar's sentence beside its browsers' buttons.
const BAR_WORDS_MIN: f32 = 150.0;

/// The browser bar's buttons at their words' width with the macOS and Linux least width,
/// not Windows' dialog width (`native::BUTTON_MIN`, 120): four of those left its words no
/// room in Windows' first window.
const BAR_BUTTON_MIN: f32 = if crate::platform::ON_A_PHONE {
    56.0
} else {
    80.0
};

/// A bar's body: its words first, its buttons after, wrapping where the window is narrow.
/// `framed` draws it as a bar: its mark, its edges.
pub(crate) fn body() -> gpui::Div {
    div()
        .flex()
        // Its words, then its buttons, from the right where the window is mirrored (E19).
        .map(crate::window::mirror::row)
        .flex_wrap()
        .items_center()
        .gap(px(native::LABEL_GAP))
}

/// A bar's sentence, beside its buttons (`actions`): it asks for `BAR_WORDS_BASIS` of the line
/// and takes what else is free; where its share and the buttons do not fit on one line (a
/// narrow window, a large text size), the buttons go under it together.
pub(crate) fn words(said: impl IntoElement) -> gpui::Div {
    div()
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .flex_basis(px(BAR_WORDS_BASIS))
        // As narrow as the room beside the mark and "+N messages", its words wrapping: a least
        // width of 150 points was 300 at 200% text and ran under "+1 message" on a phone
        // (better-layout review). The buttons go under the words by the basis, not by this.
        .min_w_0()
        // A button's height, its words centred in it: the bar's first line is that tall whether
        // its buttons stand beside the words or under them, so the mark and "+N messages" line
        // up with the sentence (on a phone they floated between it and the buttons).
        .min_h(px(FIRST_LINE))
        .flex()
        .items_center()
        // Its words may wrap: a flex row's child is otherwise as wide as its words, and at 200%
        // the sentence ran under "+1 message" (better-layout review).
        .child(div().flex_1().min_w_0().child(said))
}

/// A bar's buttons, kept together: they move to the next line as one, never one left beside
/// the words and the other under them (at 150% "Retry all" went under "1 download didn't
/// finish." with "Hide" still beside it).
pub(crate) fn actions() -> gpui::Div {
    div()
        .flex()
        .map(crate::window::mirror::row)
        .flex_none()
        .items_center()
        .gap(px(native::LABEL_GAP))
}

/// What a bar says, as its mark tells it at a glance: something went wrong, or something to
/// know or do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    /// A failure: a download that did not finish, one stalled, a problem from outside.
    Failure,
    /// An offer or a step to take: a link on the clipboard, an update, the browser's extension.
    Note,
}

impl Tone {
    /// The mark's letter, told by its shape and not its colour alone (`docs/ui-design.md`).
    fn letter(self) -> &'static str {
        match self {
            Tone::Failure => "!",
            Tone::Note => "i",
        }
    }
}

/// The bar's mark: a ring with "!" in the error colour for a failure, with "i" in the hint
/// colour for a note.
fn mark(tone: Tone, theme: Theme) -> gpui::Div {
    let colour = match tone {
        Tone::Failure => theme.warning,
        Tone::Note => theme.muted,
    };
    div()
        .flex_none()
        .size(px(16.0))
        .rounded_full()
        .border(px(1.5))
        .border_color(colour)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(crate::widgets::native::MARK_TEXT))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(colour)
        .child(tone.letter())
}

/// A bar above the list: its mark, its body (the sentence in the text colour and
/// its buttons), and where `more` bars wait behind it, "+N messages" at its end, which shows them
/// all. One bar where a message and its count were two.
pub(crate) fn framed(
    tone: Tone,
    body: gpui::Div,
    more: usize,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> gpui::AnyElement {
    div()
        .flex()
        // Its mark first, at the right where the window is mirrored, beside its sentence: it
        // stood at the far end, across the bar.
        .map(crate::window::mirror::row)
        .items_start()
        .gap(px(native::LABEL_GAP))
        .px(px(space::L))
        .py(px(space::S))
        .border_b_1()
        .border_color(theme.separator)
        .child(first_line(mark(tone, theme)))
        .child(div().flex_1().min_w_0().child(body))
        .when(more > 0, |d| {
            // Named as messages: a bare "+1 more" beside "1 download didn't finish." read as one
            // more failed download.
            let words = tn("+{} message||+{} messages", more as u64, &[&more]);
            d.child(first_line(
                div()
                    .id("more-bars")
                    // A button as native::button is: named, reached by Tab, pressed by Space or
                    // Return, its place ringed.
                    .role(gpui::Role::Button)
                    .aria_label(gpui::SharedString::from(words.clone()))
                    .tab_index(0)
                    .rounded(px(native::RADIUS))
                    .focus_visible(move |s| s.border_2().border_color(theme.ring(false)))
                    .flex_none()
                    .text_size(px(native::SMALL_TEXT))
                    .text_color(theme.accent_text)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.layout.bars.all = true;
                        cx.notify();
                    }))
                    .child(screen.label(words)),
            ))
        })
        .into_any_element()
}

/// A quiet action in a bar (gaps row D3): underlined words in the link's colour, a finger's
/// height on a phone; named, reached by Tab and ringed as a button is.
fn quiet_link(
    id: &'static str,
    words: gpui::SharedString,
    theme: Theme,
    screen: &Screen,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(words.clone())
        .tab_index(0)
        .flex()
        .items_center()
        .when(crate::platform::ON_A_PHONE, |b| b.h(px(space::TOUCH)))
        .rounded(px(native::RADIUS))
        .focus_visible(move |s| s.border_2().border_color(theme.ring(false)))
        .text_color(theme.accent_text)
        .underline()
        .cursor_pointer()
        .child(screen.label(words))
}

/// A bar's first line's height: a button's on a computer, where the buttons may stand beside
/// the words; on a phone, where they always go under them, the words' own line (48 left a
/// band of nothing over the buttons, unslop review on the emulator).
const FIRST_LINE: f32 = if crate::platform::ON_A_PHONE {
    32.0
} else {
    native::CONTROL
};

/// `piece` (the mark, "+N messages") centred on a bar's first line, a button tall (`words`).
fn first_line(piece: impl IntoElement) -> gpui::Div {
    div()
        .flex_none()
        .h(px(FIRST_LINE))
        .flex()
        .items_center()
        .child(piece)
}

/// What the bars remember: which failures were hidden, and whether the
/// browser's extension has been heard from (looked at every few seconds).
#[derive(Default)]
pub struct Bars {
    /// "+N messages" was clicked: every bar shown, until one or none is left.
    pub(crate) all: bool,
    /// The failures hidden: the bar stays away until another fails.
    failed_hidden: BTreeSet<Id>,
    /// When the add-to-browser bar was last looked into, and whether it shows.
    browser: Option<(Instant, bool)>,
    /// When a look into it, off the window's thread, began; none while no
    /// look is under way.
    browser_looking: Option<Instant>,
}

impl Downloads {
    /// A download paused by itself for want of room or of its drive: what
    /// happened, and the two ways on — another folder (its unfinished parts
    /// moved there too), or Resume once there is room again.
    pub(crate) fn stalled_bar(
        &self,
        theme: Theme,
        screen: &Screen,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Div> {
        let row = self
            .rows
            .iter()
            .find(|r| r.state == State::Paused && !r.stalled.is_empty())?;
        let id = row.id;
        let words = tf(
            "{} is paused: {}.",
            &[
                &edm_shell::app::names::name_of(row),
                &edm_desktop_base::rows::stalled_said(row),
            ],
        );
        Some(
            body().child(self::words(screen.label(words))).child(
                actions()
                    .child(
                        native::button("stalled-resume", t("Resume").into(), false, theme, screen)
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.later_then_read(move |backend| backend.resume(id), cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        native::button(
                            "stalled-folder",
                            t("Choose another folder…").into(),
                            // Plain beside the toolbar's Add URL, the window's one filled button
                            // (`docs/ui-design.md` rule 1, gaps row E15).
                            false,
                            theme,
                            screen,
                        )
                        .on_click(cx.listener(move |_, _, _, cx| {
                            crate::platform::services::ask_then(
                                crate::platform::services::Asked::folder(),
                                cx,
                                move |view: &mut Self, dir, cx| view.relocate_later(id, dir, cx),
                            );
                        })),
                    ),
            ),
        )
    }

    /// Downloads that failed, counted above the list with one button to try
    /// them all again, so a failure further down is not missed. Hidden, it
    /// stays away until another download fails.
    pub(crate) fn failed_bar(
        &self,
        theme: Theme,
        screen: &Screen,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Div> {
        let failed: BTreeSet<Id> = self
            .rows
            .iter()
            .filter(|r| matches!(r.state, State::Failed(_)))
            .map(|r| r.id)
            .collect();
        if failed.is_empty() || failed.is_subset(&self.layout.bars.failed_hidden) {
            return None;
        }
        let count = failed.len();
        let retried = failed.clone();
        Some(
            body()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(space::S))
                        .child(
                            div()
                                .size(px(7.0))
                                .flex_none()
                                .rounded_full()
                                // The spec's amber dot (#D97706), a mark beside the words.
                                .bg(gpui::rgb(0xd97706)),
                        )
                        .child(words(screen.label(tn(
                            "{} download didn’t finish||{} downloads didn’t finish",
                            count as u64,
                            &[&count],
                        )))),
                )
                .child(
                    actions()
                        .child(
                            quiet_link("failed-hide", t("Hide").into(), theme, screen).on_click(
                                cx.listener(move |view, _, _, cx| {
                                    view.layout.bars.failed_hidden.clone_from(&failed);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            quiet_link("failed-retry", t("Retry all").into(), theme, screen)
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    // Off the window's thread, as the toolbar's Resume is.
                                    let ids = retried.clone();
                                    view.later_then_read(
                                        move |backend| {
                                            for id in &ids {
                                                backend.retry(*id);
                                            }
                                        },
                                        cx,
                                    );
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }

    /// Until the browser's extension has spoken to EDM, the way to add it:
    /// each browser's page, or Not now, kept. Looked into every few seconds,
    /// not every frame.
    pub(crate) fn browser_bar(
        &mut self,
        theme: Theme,
        screen: &Screen,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Div> {
        // No browser extension reaches EDM on a phone: a link comes by Share instead.
        if crate::platform::ON_A_PHONE {
            return None;
        }
        let stale = self
            .layout
            .bars
            .browser
            .is_none_or(|(at, _)| at.elapsed() > BROWSER_LOOKED_FOR);
        if stale && self.layout.bars.browser_looking.is_none() {
            // Two files looked for off the window's thread, and drawn again
            // where the answer changed: a frame waited on the disk for them.
            let began = Instant::now();
            self.layout.bars.browser_looking = Some(began);
            let home = edm_shell::settings::home();
            let looked = cx.background_spawn(async move {
                !edm_shell::host::browser_seen(&home) && !home.join(BROWSER_HINT_HIDDEN).exists()
            });
            cx.spawn(async move |this, cx| {
                let shows = looked.await;
                let _ = this.update(cx, |this, cx| {
                    this.layout.bars.browser_looking = None;
                    // Not now, pressed while it looked, has the last word.
                    if this.layout.bars.browser.is_some_and(|(at, _)| at > began) {
                        return;
                    }
                    let before = this.layout.bars.browser.map(|(_, shows)| shows);
                    this.layout.bars.browser = Some((Instant::now(), shows));
                    if before != Some(shows) {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        if !self.layout.bars.browser.is_some_and(|(_, shows)| shows) {
            return None;
        }
        let pages = edm_desktop_base::project::extension_browsers()
            .into_iter()
            .enumerate()
            .map(|(n, (name, page, _))| {
                native::button(("add-to-browser", n), name.into(), false, theme, screen)
                    .min_w(px(BAR_BUTTON_MIN))
                    .on_click(cx.listener(move |view, _, _, _| view.open_path(page)))
            });
        Some(
            // On one line where it fits; where the window is narrower, the
            // browsers' buttons go on to a second line, "Not now" at its end, rather than being
            // cut off at the window's edge (gaps row V15).
            body()
                .child(
                    div()
                        .id("add-to-browser")
                        .flex_shrink(1.0)
                        // Room enough that, in a narrow window, the browsers' buttons go to the
                        // next line rather than squeeze beside it (gaps row V15).
                        .min_w(px(BAR_WORDS_MIN))
                        .overflow_hidden()
                        // Whole on a second line where the window is too narrow for one,
                        // as Windows' first window is (840 wide), never cut to "Add EDM…".
                        .line_clamp(2)
                        .text_ellipsis()
                        // In the bars' one weight: bold here, regular in every other bar's
                        // sentence, it read as another kind of bar.
                        .child(screen.label(t("Add EDM to your browser:")))
                        .tooltip(|window, cx| {
                            gpui_component::tooltip::Tooltip::new(gpui::SharedString::from(t(
                                "Sends browser downloads to EDM once the extension is added.",
                            )))
                            .build(window, cx)
                        }),
                )
                .children(pages)
                .child(div().flex_1())
                .child(
                    native::button("not-now", t("Not now").into(), false, theme, screen)
                        .min_w(px(BAR_BUTTON_MIN))
                        .on_click(cx.listener(|view, _, _, cx| {
                            let home = edm_shell::settings::home();
                            let _ = std::fs::create_dir_all(&home);
                            let _ = std::fs::write(home.join(BROWSER_HINT_HIDDEN), b"");
                            view.layout.bars.browser = Some((Instant::now(), false));
                            cx.notify();
                        })),
                ),
        )
    }
}
