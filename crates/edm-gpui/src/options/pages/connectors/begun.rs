// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! New connector…: a name and a site, and a person's own is begun with files that work.

use super::super::*;

/// What was typed for the new one: its name and its site.
pub(crate) type Begun = [String; 2];

/// The keys their boxes have among Options' fields.
const BOX: &str = "new-connector";
const NAME: &str = "new-connector.name";
pub(crate) const SITE: &str = "new-connector.site";

impl Options {
    /// What was typed in one of the two boxes; false where `key` is neither.
    pub(crate) fn put_begun(&mut self, key: &str, text: &str) -> bool {
        let Some(at) = [NAME, SITE].iter().position(|one| *one == key) else {
            return false;
        };
        if let Some(begun) = &mut self.begun {
            begun[at] = text.into();
        }
        true
    }

    fn begin_connector(&mut self, cx: &mut Context<Self>) {
        let Some([name, site]) = self.begun.clone() else {
            return;
        };
        self.ask_connectors(
            move |backend| edm_shell::connectors::begin(backend, &name, &site),
            |o, _| o.begun = None,
            cx,
        );
    }
}

pub(super) fn opener(p: &Page, cx: &mut Context<Options>) -> impl IntoElement {
    button(p, "connector-new", t("New connector…")).on_click(cx.listener(|o, _, _, cx| {
        o.forget(BOX);
        o.begun = Some(Begun::default());
        o.to_opened = true;
        cx.notify();
    }))
}

pub(super) fn boxes(o: &mut Options, p: &mut Page, window: &mut Window, cx: &mut Context<Options>) {
    let Some([name, site]) = &o.begun else {
        return;
    };
    let ready = [name, site].iter().all(|text| !text.trim().is_empty());
    for (key, words) in [(NAME, t("Name")), (SITE, t("Site"))] {
        let one = input(o, window, cx, key, "", WIDE, true, false, |_| String::new());
        p.labelled(words, true, one);
    }
    let create = button(p, "connector-create", t("Create"))
        .on_click(cx.listener(|o, _, _, cx| o.begin_connector(cx)));
    let no = button(p, "connector-not-new", t("Cancel")).on_click(cx.listener(|o, _, _, cx| {
        o.begun = None;
        cx.notify();
    }));
    p.add(
        div()
            .flex()
            .gap(px(native::LABEL_GAP))
            .child(native::enabled(ready, create))
            .child(no),
    );
    p.show_last(&o.scroll, &mut o.to_opened);
}
