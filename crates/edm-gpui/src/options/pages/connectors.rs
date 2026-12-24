// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Connectors page: each program beside EDM that finds or fetches a link's file, its
//! switch and its place among them. A change is kept at once.

use super::*;

pub(crate) mod begun;
pub(crate) mod form;
pub(crate) mod try_it;
use edm_core::connectors::manifest::Matchers;
use edm_shell::app::backend::Backend;
use edm_shell::connectors::{Choices, Listed};

type Alter = Box<dyn FnOnce(&mut Choices) + Send>;

/// What was clicked for a connector and waits for a yes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Asked {
    SwitchOn,
    Try,
    Remove,
}

impl Options {
    /// Reads the connectors again beside the window, with their choices altered first by `alter`.
    pub(crate) fn change_connectors(&mut self, alter: Option<Alter>, cx: &mut Context<Self>) {
        self.ask_connectors(
            move |backend| match alter {
                Some(alter) => edm_shell::connectors::change(&backend.queue, alter),
                None => edm_shell::connectors::list(&backend.queue),
            },
            |_, _| {},
            cx,
        );
    }

    /// Shows the connectors as `work` gives them, done beside the window; `then` where it said
    /// that nothing was wrong.
    fn ask_connectors(
        &mut self,
        work: impl FnOnce(&Backend) -> (Vec<Listed>, Option<String>) + Send + 'static,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        // Not when the answer comes: another page may have said something by then.
        self.says = None;
        let me = cx.entity().downgrade();
        view.update(cx, |view, cx| {
            view.later(
                work,
                move |_, (all, wrong), cx| {
                    let _ = me.update(cx, |o, cx| {
                        o.connectors = Some(all);
                        match wrong {
                            Some(wrong) => o.says = Some(wrong.into()),
                            None => then(o, cx),
                        }
                        cx.notify();
                    });
                },
                cx,
            );
        });
    }

    /// Its switch was clicked. A person's own is switched on only after a yes.
    fn switch_connector(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(one) = self.connectors.iter().flatten().nth(at) else {
            return;
        };
        if one.found.folder.is_some() && !one.choice.enabled {
            return self.ask_first(at, Asked::SwitchOn, cx);
        }
        let on = !one.choice.enabled;
        self.set_connector(one.clone(), on, cx);
    }

    fn set_connector(&mut self, one: Listed, on: bool, cx: &mut Context<Self>) {
        let id = one.found.id;
        let alter = move |all: &mut Choices| {
            all.connectors.entry(id).or_insert(one.choice).enabled = on;
        };
        self.change_connectors(Some(Box::new(alter)), cx);
    }

    /// Whether the connector `one` gets the site's cookies: kept at once, as its switch is.
    fn allow_cookies(&mut self, one: Listed, allowed: bool, cx: &mut Context<Self>) {
        let scripted = |view: gpui::Entity<_>| scripted(&view, cx);
        if allowed && self.view.upgrade().is_some_and(scripted) {
            self.says = Some(
                t("Not switched on: a script was driving the window a moment ago; click again")
                    .into(),
            );
            return cx.notify();
        }
        let id = one.found.id;
        let alter = move |all: &mut Choices| {
            all.connectors.entry(id).or_insert(one.choice).cookies = allowed;
        };
        self.change_connectors(Some(Box::new(alter)), cx);
    }

    fn ask_first(&mut self, at: usize, what: Asked, cx: &mut Context<Self>) {
        let one = self.connectors.iter().flatten().nth(at);
        self.asked = one.map(|one| (one.found.id.clone(), what));
        self.to_opened = true;
        cx.notify();
    }

    /// The question under the connector `one` was answered with yes.
    fn yes(&mut self, one: Listed, what: Asked, cx: &mut Context<Self>) {
        self.asked = None;
        if what == Asked::Remove {
            let work = move |backend: &Backend| edm_shell::connectors::remove(backend, &one.found);
            return self.ask_connectors(work, |_, _| {}, cx);
        }
        // What makes EDM run a program is a person's to set.
        let scripted = |view: gpui::Entity<_>| scripted(&view, cx);
        if self.view.upgrade().is_some_and(scripted) {
            let refused = if what == Asked::Try {
                t("Not tried: a script was driving the window a moment ago; click again")
            } else {
                t("Not switched on: a script was driving the window a moment ago; click again")
            };
            self.says = Some(refused.into());
            return cx.notify();
        }
        if what == Asked::Try {
            return self.open_trial(one.found.id, cx);
        }
        self.set_connector(one, true, cx);
    }

    /// Adds the connector in `from`, a folder or a zip file.
    pub(crate) fn add_connector(&mut self, from: std::path::PathBuf, cx: &mut Context<Self>) {
        self.ask_connectors(
            move |backend| edm_shell::connectors::add(&backend.queue, &from),
            |_, _| {},
            cx,
        );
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
                .children(form::opener(p, at, one, cx))
                .child(try_it::opener(p, at, one, cx))
                .children(remover(p, at, one, cx)),
        );
        p.attach();
        question(o, p, one, cx);
        form::form(o, p, one, window, cx);
        try_it::trial(o, p, one, window, cx);
    }
    o.connectors = Some(all);
    let folder = button(p, "connector-add", t("Add from a folder…"));
    let zip = button(p, "connector-add-zip", t("Add from a zip file…"));
    p.add(
        div()
            .flex()
            .flex_wrap()
            .gap(px(native::LABEL_GAP))
            .child(begun::opener(p, cx))
            .child(folder.on_click(cx.listener(|o, _, _, cx| {
                o.choose_folder(cx, |o, folder, cx| o.add_connector(folder.into(), cx));
            })))
            .child(zip.on_click(cx.listener(|_, _, _, cx| {
                let asked = crate::platform::services::Asked {
                    filter: Some(("zip", &["zip"])),
                    ..Default::default()
                };
                crate::platform::services::ask_then(asked, cx, Options::add_connector);
            }))),
    );
    begun::boxes(o, p, window, cx);
}

/// Remove…, for a person's own.
fn remover(
    p: &Page,
    at: usize,
    one: &Listed,
    cx: &mut Context<Options>,
) -> Option<impl IntoElement> {
    one.found.folder.as_ref()?;
    let remove = button(p, ("connector-remove", at), t("Remove…"));
    Some(remove.on_click(cx.listener(move |o, _, _, cx| o.ask_first(at, Asked::Remove, cx))))
}

/// What waits for a yes, asked under the connector it is about.
fn question(o: &mut Options, p: &mut Page, one: &Listed, cx: &mut Context<Options>) {
    let Some((_, what)) = o.asked.as_ref().filter(|(id, _)| *id == one.found.id) else {
        return;
    };
    let (what, one) = (*what, one.clone());
    let (words, go) = match what {
        Asked::SwitchOn | Asked::Try => (
            t("This program runs with your rights. Switch it on only if you trust who made it."),
            button(
                p,
                "connector-yes",
                t(if what == Asked::Try {
                    "Go on"
                } else {
                    "Switch on"
                }),
            ),
        ),
        Asked::Remove => (
            t("Its folder is deleted, with its settings, its saved passwords and all it kept."),
            destructive(p, "connector-yes", t("Remove")),
        ),
    };
    let no = button(p, "connector-no", t("Cancel")).on_click(cx.listener(|o, _, _, cx| {
        o.asked = None;
        cx.notify();
    }));
    p.hint(words);
    p.add(
        div()
            .flex()
            .gap(px(native::LABEL_GAP))
            .child(go.on_click(cx.listener(move |o, _, _, cx| o.yes(one.clone(), what, cx))))
            .child(no),
    );
    p.attach();
    p.show_last(&o.scroll, &mut o.to_opened);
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
