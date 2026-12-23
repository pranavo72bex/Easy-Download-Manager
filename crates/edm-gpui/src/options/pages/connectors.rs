// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Connectors page: each program beside EDM that finds or fetches a link's file, its
//! switch and its place among them. A change is kept at once.

use super::*;

pub(crate) mod form;
use edm_core::connectors::manifest::Matchers;
use edm_shell::connectors::{Choices, Listed};

type Alter = Box<dyn FnOnce(&mut Choices) + Send>;

impl Options {
    /// Reads the connectors again beside the window, with their choices altered first by `alter`.
    pub(crate) fn change_connectors(&mut self, alter: Option<Alter>, cx: &mut Context<Self>) {
        self.ask_connectors(
            move |queue| match alter {
                Some(alter) => edm_shell::connectors::change(queue, alter),
                None => edm_shell::connectors::list(queue),
            },
            cx,
        );
    }

    /// Shows the connectors as `work` gives them, done beside the window.
    fn ask_connectors(
        &mut self,
        work: impl FnOnce(&edm_core::DownloadList) -> (Vec<Listed>, Option<String>) + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let me = cx.entity().downgrade();
        view.update(cx, |view, cx| {
            view.later(
                move |backend| work(&backend.queue),
                move |_, (all, wrong), cx| {
                    let _ = me.update(cx, |o, cx| {
                        o.connectors = Some(all);
                        o.says = wrong.map(Into::into);
                        cx.notify();
                    });
                },
                cx,
            );
        });
    }

    fn switch_connector(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(one) = self.connectors.iter().flatten().nth(at) else {
            return;
        };
        let (id, mut choice) = (one.found.id.clone(), one.choice.clone());
        choice.enabled = !choice.enabled;
        // What makes EDM run a program is a person's to set.
        let scripted = |view: gpui::Entity<_>| scripted(&view, cx);
        if choice.enabled && self.view.upgrade().is_some_and(scripted) {
            self.says = Some(
                t("Not switched on: a script was driving the window a moment ago; click again")
                    .into(),
            );
            return cx.notify();
        }
        let alter = move |all: &mut Choices| {
            all.connectors.entry(id).or_insert(choice.clone()).enabled = choice.enabled;
        };
        self.change_connectors(Some(Box::new(alter)), cx);
    }

    /// Has the one at `at` change places with the one after it.
    fn swap_connectors(&mut self, at: usize, cx: &mut Context<Self>) {
        let all = self.connectors.iter().flatten();
        let mut order: Vec<String> = all.map(|one| one.found.id.clone()).collect();
        if at + 1 < order.len() {
            order.swap(at, at + 1);
            self.change_connectors(Some(Box::new(move |all| all.order = order)), cx);
        }
    }
}

fn scripted(view: &gpui::Entity<crate::window::list::Downloads>, cx: &gpui::App) -> bool {
    view.read(cx).port.scripted.by_script()
}

pub(super) fn connectors(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    p.note(t(
        "A connector is a program beside EDM that finds or fetches a link’s file. The first one here that takes a link gets it.",
    ));
    // Taken while they are drawn, for the form draws its boxes from `o`.
    let Some(all) = o.connectors.take() else {
        return;
    };
    if all.is_empty() {
        p.note(t("No connectors yet"));
    }
    for (at, one) in all.iter().enumerate() {
        let manifest = one.found.manifest.as_ref();
        let name = manifest.map_or(&one.found.id, |m| &m.name);
        let switch = native::switch(
            ("connector", at),
            name.clone().into(),
            one.choice.enabled,
            p.theme,
            &p.screen,
        )
        .on_click(cx.listener(move |o, _, _, cx| o.switch_connector(at, cx)));
        p.says(name);
        p.add(switch);
        p.hint(&line(one));
        if let Err(why) = manifest {
            p.hint(why);
        } else if one.broken {
            p.hint(t("It kept stopping. Switch it off and on to try it again."));
        }
        let move_to = |p: &Page, id: &'static str, words, from: Option<usize>| {
            let there = from.is_some_and(|from| from + 1 < all.len());
            let button = button(p, (id, at), words).on_click(cx.listener(move |o, _, _, cx| {
                if let Some(from) = from {
                    o.swap_connectors(from, cx);
                }
            }));
            native::enabled(there, button)
        };
        let up = move_to(p, "connector-up", t("Move up"), at.checked_sub(1));
        let down = move_to(p, "connector-down", t("Move down"), Some(at));
        let log = one.log.clone();
        let has_log = log.is_some();
        let show = button(p, ("connector-log", at), t("Show log")).on_click(cx.listener(
            move |o, _, _, cx| {
                if let Some(log) = &log {
                    o.open_page(&log.to_string_lossy(), cx);
                }
            },
        ));
        p.add(
            div()
                .flex()
                .flex_wrap()
                .gap(px(native::LABEL_GAP))
                .child(up)
                .child(down)
                .child(native::enabled(has_log, show))
                .children(form::opener(p, at, one, cx)),
        );
        p.attach();
        form::form(o, p, one, window, cx);
    }
    o.connectors = Some(all);
}

/// What stands under a connector's name: "1.2 · Added by you · Active · magnet links, .torrent".
fn line(one: &Listed) -> String {
    let manifest = one.found.manifest.as_ref().ok();
    let from = if one.found.folder.is_none() {
        t("Comes with EDM")
    } else {
        t("Added by you")
    };
    let state = if manifest.is_none() || one.broken {
        t("Error")
    } else if one.choice.enabled {
        t("Active")
    } else {
        t("Off")
    };
    let version = manifest.map(|m| m.version.clone());
    let takes = manifest.map(|m| takes(&m.matchers));
    [version, Some(from.into()), Some(state.into()), takes]
        .into_iter()
        .flatten()
        .filter(|words| !words.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Which links it takes: "magnet links, .torrent, example.com".
fn takes(wanted: &Matchers) -> String {
    let schemes = wanted.schemes.iter().map(|s| tf("{} links", &[s]));
    let endings = wanted.extensions.iter().map(|e| format!(".{e}"));
    let sites = wanted.domains.iter().cloned();
    schemes
        .chain(endings)
        .chain(sites)
        .collect::<Vec<_>>()
        .join(", ")
}
