// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A connector's settings, from its manifest: Configure opens them under it, Save keeps them.

use std::collections::HashMap;

use super::super::*;
use edm_core::connectors::manifest::Field;
use edm_core::connectors::settings::{Tag, Wrong};
use edm_core::connectors::{READS_PAGES, RUNS_TORRENTS};
use edm_shell::connectors::{Listed, Secrets};
use serde_json::Value;

/// The settings being filled in.
pub(crate) struct Form {
    /// Whose they are.
    id: String,
    /// The secrets that are kept already, by key.
    saved: Vec<String>,
    /// What was typed or chosen and is not saved yet, by key.
    given: HashMap<String, Value>,
    /// Just opened, and still to be scrolled to.
    to_show: bool,
}

/// The connectors whose settings are EDM's own, in `settings.json`: OK keeps them.
const OWN: [&str; 2] = [READS_PAGES, RUNS_TORRENTS];

/// The key its box has among Options' fields.
const BOX: &str = "connector";

impl Options {
    /// Opens the settings of the connector `one`, or closes them, what was not saved forgotten.
    fn configure(&mut self, one: &Listed, cx: &mut Context<Self>) {
        self.forget(BOX);
        cx.notify();
        let was = self.form.take();
        let found = one.found.clone();
        let Some(view) = self
            .view
            .upgrade()
            .filter(|_| was.is_none_or(|form| form.id != found.id))
        else {
            return;
        };
        let me = cx.entity().downgrade();
        let id = found.id.clone();
        // The operating system's store for passwords can take its time.
        let read = move |_: &_| Secrets::kept(&found);
        let then = move |_: &mut _, saved, cx: &mut Context<_>| {
            let _ = me.update(cx, |o, cx| {
                o.form = Some(Form {
                    id,
                    saved,
                    given: HashMap::new(),
                    to_show: true,
                });
                cx.notify();
            });
        };
        view.update(cx, |view, cx| view.later(read, then, cx));
    }

    /// What was typed in the box of the setting `key`; false where it is not one of a form's.
    pub(crate) fn put_connector(&mut self, key: &str, text: &str) -> bool {
        let Some(key) = key.strip_prefix(BOX).and_then(|key| key.strip_prefix('.')) else {
            return false;
        };
        if let Some(form) = &mut self.form {
            form.given.insert(key.to_owned(), text.into());
        }
        true
    }

    /// What an empty box says, where it says something.
    pub(crate) fn connector_hint(&self, key: &str) -> Option<&'static str> {
        let key = key.strip_prefix(BOX)?.strip_prefix('.')?;
        let form = self.form.as_ref()?;
        form.saved
            .iter()
            .any(|saved| saved == key)
            .then(|| t("Saved"))
    }

    /// As if the secret `key` of the form were kept, its box made again.
    #[cfg(test)]
    pub(crate) fn secret_is_kept(&mut self, key: &str) {
        self.forget(BOX);
        self.form.as_mut().unwrap().saved.push(key.into());
    }

    /// The option `index` chosen for the setting `field` of the form.
    pub(crate) fn pick_connector(&mut self, field: usize, index: usize) {
        let (Some(form), Some(all)) = (&mut self.form, &self.connectors) else {
            return;
        };
        let one = all.iter().find(|one| one.found.id == form.id);
        let field =
            one.and_then(|one| one.found.manifest.as_ref().ok()?.settings_schema.get(field));
        if let Some((field, option)) = field.and_then(|f| Some((f, f.options.get(index)?))) {
            form.given
                .insert(field.key.clone(), option.value.clone().into());
        }
    }

    /// Keeps what was filled in and fits; the form stays open on the rest.
    pub(crate) fn save_connector(&mut self, cx: &mut Context<Self>) {
        let (Some(form), Some(all)) = (&mut self.form, &self.connectors) else {
            return;
        };
        let Some(one) = all.iter().find(|one| one.found.id == form.id) else {
            return;
        };
        let fields = one.found.manifest.iter().flat_map(|m| &m.settings_schema);
        let good: Vec<(Field, Value)> = fields
            .filter_map(|field| {
                let value = meant(field, form.given.get(&field.key)?);
                field.check(&value).ok()?;
                form.given.remove(&field.key);
                Some((field.clone(), value))
            })
            .collect();
        let (found, done) = (one.found.clone(), form.given.is_empty());
        if !good.is_empty() {
            self.ask_connectors(
                move |backend| edm_shell::connectors::fill(&backend.queue, &found, good),
                |_, _| {},
                cx,
            );
        }
        if done {
            self.form = None;
            self.forget(BOX);
        }
        cx.notify();
    }
}

/// What was typed for `field`, as the kind it is: a number where one is wanted.
fn meant(field: &Field, given: &Value) -> Value {
    match given {
        Value::String(text) if field.tag == Tag::Int => {
            text.trim().parse::<i64>().map_or(Value::Null, Value::from)
        }
        given => given.clone(),
    }
}

/// Why `value` cannot be `field`, for under its box.
fn why(field: &Field, value: &Value) -> Option<String> {
    let wrong = field.check(value).err()?;
    Some(match (field.tag, wrong, field.min, field.max) {
        (Tag::Int, Wrong::Range, Some(min), Some(max)) => tf("From {} to {}", &[&min, &max]),
        (Tag::Int, Wrong::Range, Some(min), None) => tf("{} or more", &[&min]),
        (Tag::Int, Wrong::Range, None, Some(max)) => tf("{} or less", &[&max]),
        (Tag::Int, ..) => t("Write a whole number").into(),
        _ => t("Choose one").into(),
    })
}

/// The button that opens the settings of `one`, where it has any.
pub(super) fn opener(
    p: &Page,
    at: usize,
    one: &Listed,
    cx: &mut Context<Options>,
) -> Option<gpui::Stateful<gpui::Div>> {
    let manifest = one.found.manifest.as_ref().ok()?;
    let empty = manifest.settings_schema.is_empty()
        && !manifest.wants_cookies()
        && !manifest.wants_finished();
    if empty && !OWN.contains(&one.found.id.as_str()) {
        return None;
    }
    let one = one.clone();
    let button = button(p, ("connector-form", at), t("Configure"));
    Some(button.on_click(cx.listener(move |o, _, _, cx| {
        o.configure(&one, cx);
    })))
}

/// The settings EDM itself keeps for the connector `id`.
fn own(o: &mut Options, p: &mut Page, id: &str, window: &mut Window, cx: &mut Context<Options>) {
    match id {
        READS_PAGES => {
            video::video(o, p, cx);
            video::ask_where(p, cx, o.draft.general.ask_panel_downloads);
        }
        RUNS_TORRENTS => torrents::bittorrent(o, p, window, cx),
        _ => {}
    }
}

/// While Options is searched, all of them, open or not.
pub(super) fn searched(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    if o.is_searched(cx) {
        for id in OWN {
            own(o, p, id, window, cx);
        }
    }
}

/// The settings of `one`, where they are open: the first of them on screen once opened.
pub(super) fn form(
    o: &mut Options,
    p: &mut Page,
    one: &Listed,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    let first = p.items.len();
    settings(o, p, one, window, cx);
    if let Some(form) = o.form.as_mut().filter(|form| form.id == one.found.id) {
        p.show(first, &o.scroll, &mut form.to_show);
    }
}

/// The settings [`form`] shows. The labels are its writer's, shown as they are.
fn settings(
    o: &mut Options,
    p: &mut Page,
    one: &Listed,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    let (Some(form), Ok(manifest)) = (&o.form, &one.found.manifest) else {
        return;
    };
    if form.id != one.found.id {
        return;
    }
    if manifest.wants_cookies() {
        let allowed = one.choice.cookies;
        let label = tf(
            "Give {} my sign-in to the site of each link it takes",
            &[&manifest.name],
        );
        p.says(&label);
        let switch = native::switch(
            "connector-cookies",
            label.into(),
            allowed,
            p.theme,
            &p.screen,
        );
        let asked = one.clone();
        p.add(switch.on_click(cx.listener(move |o, _, _, cx| {
            o.allow(asked.clone(), !allowed, |c| &mut c.cookies, cx);
        })));
        p.hint(t("The program can then act as you on that site."));
    }
    if manifest.wants_finished() {
        let allowed = one.choice.finished;
        let label = tf("Tell {} about each finished download", &[&manifest.name]);
        p.says(&label);
        let switch = native::switch(
            "connector-finished",
            label.into(),
            allowed,
            p.theme,
            &p.screen,
        );
        let asked = one.clone();
        p.add(switch.on_click(cx.listener(move |o, _, _, cx| {
            o.allow(asked.clone(), !allowed, |c| &mut c.finished, cx);
        })));
        p.hint(t("The program is given its name, place, size and link."));
    }
    if !o.is_searched(cx) {
        own(o, p, &one.found.id, window, cx);
    }
    let Some(form) = o
        .form
        .as_ref()
        .filter(|_| !manifest.settings_schema.is_empty())
    else {
        return;
    };
    let now: Vec<Value> = manifest
        .settings_schema
        .iter()
        .map(|field| {
            let kept = one.choice.settings.get(&field.key);
            let now = form
                .given
                .get(&field.key)
                .or(kept)
                .or(field.default.as_ref());
            now.cloned().unwrap_or_default()
        })
        .collect();
    for (at, (field, now)) in manifest.settings_schema.iter().zip(now).enumerate() {
        setting(o, p, at, field, &now, window, cx);
        if !field.description.is_empty() {
            p.hint(&field.description);
        }
        // A secret kept already is not in `now`, and one left out is the connector's to ask for.
        let wrong = why(field, &meant(field, &now)).filter(|_| field.tag != Tag::Secret);
        if let Some(why) = wrong {
            p.says(&why);
            p.add(native::note(why, p.theme.warning, &p.screen));
            p.attach();
        }
    }
    let save = button(p, "connector-save", t("Save"));
    p.add(
        div()
            .flex()
            .child(save.on_click(cx.listener(|o, _, _, cx| o.save_connector(cx)))),
    );
    p.attach();
}

/// One setting with the control of its kind, showing `now`.
fn setting(
    o: &mut Options,
    p: &mut Page,
    at: usize,
    field: &Field,
    now: &Value,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    let key = field.key.clone();
    let width = match field.tag {
        Tag::Bool => {
            let on = now.as_bool().unwrap_or_default();
            let label = field.label.clone().into();
            let switch = native::switch(("connector-bool", at), label, on, p.theme, &p.screen);
            p.says(&field.label);
            return p.add(switch.on_click(cx.listener(move |o, _, _, cx| {
                if let Some(form) = &mut o.form {
                    form.given.insert(key.clone(), (!on).into());
                    cx.notify();
                }
            })));
        }
        Tag::Select => {
            let chosen = field
                .options
                .iter()
                .position(|one| now == one.value.as_str());
            let labels: Vec<SharedString> = field
                .options
                .iter()
                .map(|one| one.label.clone().into())
                .collect();
            let shown = chosen.map(|at| labels[at].clone()).unwrap_or_default();
            let pop_up =
                popup::button_of("connector", at, shown, labels, chosen, p.theme, &p.screen);
            return p.setting(&field.label, true, pop_up);
        }
        // Its minus and plus stop at zero.
        Tag::Int if field.min.is_some_and(|min| min >= 0) => NUMBER,
        _ => WIDE,
    };
    let secret = field.tag == Tag::Secret;
    let text = match now {
        Value::String(text) if !secret => text.clone(),
        Value::Number(number) => number.to_string(),
        _ => String::new(),
    };
    let key = format!("{BOX}.{key}");
    let field_box = input(o, window, cx, &key, "", width, true, secret, |_| text);
    if width == NUMBER {
        p.setting(&field.label, true, field_box);
    } else {
        p.labelled(&field.label, true, field_box);
    }
}
