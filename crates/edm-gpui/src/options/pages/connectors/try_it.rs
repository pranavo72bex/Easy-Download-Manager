// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Try it…: a link, and under it what the connector answers to it or what is wrong with it, with
//! the end of its log. Nothing is downloaded.

use super::super::*;
use super::{Asked, Backend, Listed};
use edm_core::connectors::rpc::Resolved;
use edm_core::connectors::Tried;

/// The key its box has among Options' fields.
const BOX: &str = "try-connector";
const LINK: &str = "try-connector.link";
/// So many files or choices are shown.
const MOST: usize = 20;

/// A connector being tried.
pub(crate) struct Trial {
    id: String,
    link: String,
    /// It is being asked; letting go of this ends that.
    asking: Option<gpui::Task<()>>,
    tried: Option<Tried>,
}

impl Options {
    /// What was typed in the box; false where `key` is another's.
    pub(crate) fn put_trial(&mut self, key: &str, text: &str) -> bool {
        if let Some(trial) = self.trial.as_mut().filter(|_| key == LINK) {
            trial.link = text.into();
        }
        key == LINK
    }

    pub(super) fn open_trial(&mut self, id: String, cx: &mut Context<Self>) {
        self.forget(BOX);
        self.to_opened = true;
        self.trial = Some(Trial {
            id,
            link: String::new(),
            asking: None,
            tried: None,
        });
        cx.notify();
    }

    /// Reads the manifests again, then asks.
    fn try_connector(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        let backend = view.read(cx).backend.clone();
        let read = |backend: &Backend| edm_shell::connectors::list(&backend.queue);
        self.ask_connectors(read, move |o, cx| o.ask_trial(&backend, cx), cx);
    }

    fn ask_trial(&mut self, backend: &Backend, cx: &mut Context<Self>) {
        let Some(trial) = &mut self.trial else {
            return;
        };
        let link = trial.link.trim().to_owned();
        let tried = edm_shell::connectors::try_link(backend, trial.id.clone(), link);
        trial.tried = None;
        trial.asking = Some(cx.spawn(async move |o, cx| {
            let tried = tried.await;
            let _ = o.update(cx, |o, cx| {
                if let Some(trial) = &mut o.trial {
                    trial.asking = None;
                    trial.tried = tried;
                    o.to_opened = true;
                }
                cx.notify();
            });
        }));
    }
}

/// Try it…: one that is off is asked about first, as its switch does.
pub(super) fn opener(
    p: &Page,
    at: usize,
    one: &Listed,
    cx: &mut Context<Options>,
) -> impl IntoElement {
    let (id, on) = (one.found.id.clone(), one.choice.enabled);
    let open = move |o: &mut Options, cx: &mut Context<Options>| {
        if on {
            o.open_trial(id.clone(), cx);
        } else {
            o.ask_first(at, Asked::Try, cx);
        }
    };
    button(p, ("connector-try", at), t("Try it…"))
        .on_click(cx.listener(move |o, _, _, cx| open(o, cx)))
}

/// The box under the connector `one`, where it is the one tried, and how that went.
pub(super) fn trial(
    o: &mut Options,
    p: &mut Page,
    one: &Listed,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    let Some(trial) = o.trial.as_ref().filter(|trial| trial.id == one.found.id) else {
        return;
    };
    let asking = trial.asking.is_some();
    let ready = !asking && !trial.link.trim().is_empty();
    let tried = trial.tried.clone();

    let field = input(o, window, cx, LINK, "", WIDE, true, false, |_| {
        String::new()
    });
    p.labelled(t("Address"), true, field);
    let go = button(p, "connector-ask", t("Try it"))
        .on_click(cx.listener(|o, _, _, cx| o.try_connector(cx)));
    let close = button(p, "connector-tried", t("Close")).on_click(cx.listener(|o, _, _, cx| {
        o.trial = None;
        cx.notify();
    }));
    p.add(
        div()
            .flex()
            .gap(px(native::LABEL_GAP))
            .child(native::enabled(ready, go))
            .child(close),
    );
    if tried.is_none() {
        p.show_last(&o.scroll, &mut o.to_opened);
    }
    if asking {
        p.hint(t("Asking it…"));
    }
    // What is wrong with a manifest stands under its name already.
    if let Some(tried) = tried.filter(|_| one.found.manifest.is_ok()) {
        went(o, p, &tried, cx);
    }
}

fn went(o: &mut Options, p: &mut Page, tried: &Tried, cx: &mut Context<Options>) {
    if !tried.takes {
        p.hint(t(
            "Its manifest does not take this link, so EDM would not ask it.",
        ));
    }
    let answered = match &tried.answer {
        Ok(Resolved::Targets(all)) => all
            .iter()
            .map(|file| match &file.filename {
                Some(name) => format!("{name}: {}", file.url),
                None => file.url.clone(),
            })
            .collect(),
        Ok(Resolved::Choices(all)) => all.iter().map(|c| c.label.clone()).collect(),
        Ok(Resolved::Reading(text)) => vec![text.clone()],
        Ok(Resolved::Card(card)) => vec![card.title.clone()],
        Err(why) => {
            p.hint(why);
            Vec::new()
        }
    };
    if !answered.is_empty() {
        p.hint(t("It answered:"));
        lines(p, &answered[..answered.len().min(MOST)], cx);
        if answered.len() > MOST {
            p.hint(&tf("and {} more", &[&(answered.len() - MOST)]));
        }
    }
    p.show_last(&o.scroll, &mut o.to_opened);
    if !tried.log.is_empty() {
        p.hint(t("Its log ends with:"));
        lines(p, &tried.log, cx);
    }
}

/// What a program wrote, as it wrote it.
fn lines(p: &mut Page, all: &[String], cx: &mut Context<Options>) {
    let all: Vec<_> = all.iter().map(|line| p.screen.label(line)).collect();
    p.add(
        div()
            .font_family(native::mono(cx))
            .text_size(px(native::SMALL_TEXT))
            .text_color(p.theme.muted)
            .children(all.into_iter().map(|line| div().child(line))),
    );
    p.attach();
}
