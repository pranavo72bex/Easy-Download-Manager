// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a person chose for the connectors: `connectors.json` in EDM's home, and their secrets in
//! the operating system's store. A secret is never written in the file: with no store it is not
//! kept at all, and the person is told.

use crate::app::backend::Backend;
use crate::settings::Settings;
use edm_core::connectors::manifest::Field;
use edm_core::connectors::queue_item::Standing;
use edm_core::connectors::rpc::{Hello, Hidden, Network, PROTOCOL};
use edm_core::connectors::settings::{validate_settings, Tag, Values};
use edm_core::connectors::{self, Chosen, Connectors, Found, Tried};
use edm_core::secretstore::SecretStore;
use edm_core::{paths, DownloadList};
use edm_protocol::CatchRules;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

const FORMAT: u32 = 1;

/// Reads which connectors there are and what was chosen for them, for `queue` to ask. None is
/// started yet. What went wrong, in words.
pub fn start(settings: &Settings, queue: &DownloadList) -> Option<String> {
    let all = Connectors::new(crate::settings::home(), hello(settings));
    queue.set_connectors(all.into());
    list(queue).1
}

/// One connector, as Options › Connectors shows it.
#[derive(Debug, Clone)]
pub struct Listed {
    /// The connector.
    pub found: Found,
    /// What was chosen for it.
    pub choice: Choice,
    /// Whether it is on and kept failing.
    pub broken: bool,
    /// The file its words are kept in, once it has said any.
    pub log: Option<PathBuf>,
}

/// Reads the connectors and their choices again and has `queue` use them: each one, the first
/// asked first, and what went wrong, in words.
pub fn list(queue: &DownloadList) -> (Vec<Listed>, Option<String>) {
    let home = crate::settings::home();
    let (path, own) = (
        home.join(paths::CONNECTORS_FILE),
        home.join(paths::CONNECTORS),
    );
    let (choices, unread) = Choices::load(&path);
    let found = connectors::found(connectors::manifest::WITH_EDM, &own);
    let (mut chosen, refused) = choices.chosen(found, &Secrets::at(&path));
    let all = queue.connectors();
    if let Some(all) = all {
        all.set(chosen.clone());
    }
    // As `router::route_url` asks them.
    chosen.sort_by_cached_key(|one| {
        let manifest = one.found.manifest.as_ref();
        let priority = manifest.map_or(0, |m| m.matchers.priority);
        let place = one.place.unwrap_or(u16::MAX);
        (place, std::cmp::Reverse(priority), one.found.id.clone())
    });
    let listed = chosen.into_iter().map(|one| Listed {
        choice: choices.of(&one.found),
        broken: all.is_some_and(|all| all.standing(&one.found.id) == Standing::Broken),
        log: Some(own.join(format!("{}.log", one.found.id))).filter(|log| log.is_file()),
        found: one.found,
    });
    (listed.collect(), unread.or(refused))
}

/// Puts into `rules` what the connectors that are on take, by the files in `home`, which are only
/// read: for the browser's host, which has no window to say that it moved one aside.
pub(crate) fn tell(home: &Path, rules: &mut CatchRules) {
    let choices = std::fs::read(home.join(paths::CONNECTORS_FILE)).ok();
    let choices: Choices = choices
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let (mut schemes, mut extensions) = (Vec::new(), Vec::new());
    let (mut read, mut unread) = (Vec::new(), Vec::new());
    for one in connectors::found(
        connectors::manifest::WITH_EDM,
        &home.join(paths::CONNECTORS),
    ) {
        let (on, with_edm) = (choices.of(&one).enabled, one.folder.is_none());
        let Ok(manifest) = one.manifest else { continue };
        if on {
            read.extend(manifest.matchers.domains);
            schemes.extend(manifest.matchers.schemes);
            extensions.extend(manifest.matchers.extensions);
        } else if with_edm {
            unread.extend(manifest.matchers.domains);
        }
    }
    unread.retain(|site| !read.contains(site));
    rules.panel_off_hosts = unread;
    rules.link_schemes = Some(schemes);
    rules.link_extensions = Some(extensions);
}

/// Alters the choices with `alter`, keeps them, and [`list`]s the connectors as they are then.
pub fn change(
    queue: &DownloadList,
    alter: impl FnOnce(&mut Choices),
) -> (Vec<Listed>, Option<String>) {
    let path = crate::settings::home().join(paths::CONNECTORS_FILE);
    let (mut choices, unread) = Choices::load(&path);
    alter(&mut choices);
    let saved = choices.save(&path);
    let unsaved = saved
        .err()
        .map(|e| format!("the connectors' settings could not be saved: {e}"));
    let (listed, refused) = list(queue);
    (listed, unsaved.or(unread).or(refused))
}

/// Keeps `given` as settings of `found`, and [`list`]s the connectors as they are then.
pub fn fill(
    queue: &DownloadList,
    found: &Found,
    given: Vec<(Field, Value)>,
) -> (Vec<Listed>, Option<String>) {
    let secrets = Secrets::at(&crate::settings::home().join(paths::CONNECTORS_FILE));
    let mut refused = None;
    let (listed, wrong) = change(queue, |all| {
        for (field, value) in given {
            if let Err(why) = all.set(found, &field, value, &secrets) {
                refused = Some(why);
            }
        }
    });
    (listed, refused.or(wrong))
}

/// Adds the connector in the folder `from`, and [`list`]s them as they are then.
pub fn add(queue: &DownloadList, from: &Path) -> (Vec<Listed>, Option<String>) {
    let added = connectors::install(from, &crate::settings::home());
    let (listed, wrong) = list(queue);
    let refused = added.err().map(|why| format!("Not added: {why}"));
    (listed, refused.or(wrong))
}

/// Begins a connector called `name` for the links of `site`, opens its folder, and [`list`]s them
/// as they are then.
pub fn begin(backend: &Backend, name: &str, site: &str) -> (Vec<Listed>, Option<String>) {
    let begun = connectors::begin(name, site, &crate::settings::home());
    let (listed, wrong) = list(&backend.queue);
    let refused = match begun {
        Ok(folder) => backend.platform.open(&folder.to_string_lossy()).err(),
        Err(why) => Some(format!("Not created: {why}")),
    };
    (listed, refused.or(wrong))
}

/// Has the connector `id` tried with `link`, beside the downloads; letting go of this ends the
/// trial and its program.
pub fn try_link(
    backend: &Backend,
    id: String,
    link: String,
) -> impl Future<Output = Option<Tried>> + use<> {
    let all = backend.queue.connectors().cloned();
    let tried = while_held(
        backend,
        async move { Some(all?.try_link(&id, &link).await) },
    );
    async move { tried.await.flatten() }
}

/// Runs `work` on the application's runtime, and ends it when the answer is let go of.
pub(crate) fn while_held<R: Send + 'static, W: Future<Output = R> + Send + 'static>(
    backend: &Backend,
    work: W,
) -> impl Future<Output = Option<R>> + use<R, W> {
    let (held, let_go) = tokio::sync::oneshot::channel::<()>();
    let answer = backend.on_runtime(async move {
        tokio::select! {
            done = work => Some(done),
            _ = let_go => None,
        }
    });
    async move {
        let _held = held;
        answer.await.flatten()
    }
}

/// Ends `found`, a person's own, and deletes it with all that was kept for it; then [`list`]s the
/// connectors as they are.
pub fn remove(backend: &Backend, found: &Found) -> (Vec<Listed>, Option<String>) {
    let home = crate::settings::home();
    // The secrets first: their names are in its manifest.
    let removed = Secrets::at(&home.join(paths::CONNECTORS_FILE))
        .forget(found)
        .and_then(|()| {
            if let Some(all) = backend.queue.connectors() {
                backend.block_on(all.end(&found.id, Duration::from_secs(2)));
            }
            connectors::uninstall(found, &home)
        });
    let (listed, wrong) = match &removed {
        Ok(()) => change(&backend.queue, |all| all.forget(&found.id)),
        Err(_) => list(&backend.queue),
    };
    let refused = removed.err().map(|why| format!("Not removed: {why}"));
    (listed, refused.or(wrong))
}

/// What each connector is told first: the person's language and how the network may be used.
pub fn hello(settings: &Settings) -> Hello {
    let language = Some(settings.general.language.clone()).filter(|l| !l.is_empty());
    let only_through = Some(settings.advanced.only_through.clone()).filter(|n| !n.is_empty());
    Hello {
        protocol: PROTOCOL,
        edm: env!("CARGO_PKG_VERSION").into(),
        locale: language
            .or_else(sys_locale::get_locale)
            .unwrap_or_else(|| "en".into()),
        data_dir: String::new(),
        network: Network {
            only_through,
            proxy: settings.advanced.proxy.url_for_tools().map(Hidden),
            identify_as_dm: settings.identify_as_dm,
        },
    }
}

/// `connectors.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choices {
    /// The IDs a person put in order, the first asked first.
    pub order: Vec<String>,
    /// What they chose for each, by ID.
    pub connectors: BTreeMap<String, Choice>,
}

/// What a person chose for one connector.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    /// It is switched on.
    pub enabled: bool,
    /// It may have a site's cookies.
    pub cookies: bool,
    /// It is told of each finished download.
    pub finished: bool,
    /// Its settings, the secrets apart.
    pub settings: Map<String, Value>,
}

impl Choices {
    /// The choices in the file at `path`, and what to tell the person where it could not be read.
    pub fn load(path: &Path) -> (Self, Option<String>) {
        let read = match std::fs::read(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Default::default(),
            Err(e) => Err(e.to_string()),
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
        };
        let why = match read {
            Ok(choices) => return (choices, None),
            Err(why) => why,
        };
        let aside = edm_core::paths::unreadable(path);
        let kept = match std::fs::rename(path, &aside) {
            Ok(()) => format!("they were kept as {}", aside.display()),
            Err(e) => format!("they could not be moved aside ({e})"),
        };
        let notice = format!(
            "the connectors' settings could not be read ({why}); {kept} and the defaults are in use"
        );
        (Self::default(), Some(notice))
    }

    /// Writes them to `path` at once.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let stamped = edm_core::saved::Stamped {
            format: FORMAT,
            body: self,
        };
        edm_core::write_atomic(path, serde_json::to_string_pretty(&stamped)?.as_bytes())
    }

    /// What was chosen for `found`. One that comes with EDM is on until it is switched off; a
    /// person's own is off until it is switched on.
    pub fn of(&self, found: &Found) -> Choice {
        self.connectors.get(&found.id).cloned().unwrap_or(Choice {
            enabled: found.folder.is_none(),
            // EDM's own reads what only a signed-in person is shown, as it always has.
            cookies: found.folder.is_none(),
            ..Choice::default()
        })
    }

    /// Keeps `value` as a setting of `found`: a secret in the store, anything else here, for
    /// [`Choices::save`]. An error is in words, and nothing was kept.
    pub fn set(
        &mut self,
        found: &Found,
        field: &Field,
        value: Value,
        secrets: &Secrets,
    ) -> Result<(), String> {
        if field.tag == Tag::Secret {
            return secrets.put(&found.id, field, value.as_str().unwrap_or_default());
        }
        let mut choice = self.of(found);
        choice.settings.insert(field.key.clone(), value);
        self.connectors.insert(found.id.clone(), choice);
        Ok(())
    }

    fn forget(&mut self, id: &str) {
        self.order.retain(|one| one != id);
        self.connectors.remove(id);
    }

    /// Each of `found` with what was chosen for it, and what to tell the person where the store
    /// refused.
    pub fn chosen(&self, found: Vec<Found>, secrets: &Secrets) -> (Vec<Chosen>, Option<String>) {
        let mut note = None;
        let chosen = found.into_iter().map(|found| {
            let choice = self.of(&found);
            let settings = match &found.manifest {
                // One that is off is asked nothing: its secrets stay in the store.
                Ok(manifest) if choice.enabled => {
                    let fields = &manifest.settings_schema;
                    values(&found.id, fields, choice.settings, secrets, &mut note)
                }
                _ => Values::new(),
            };
            let place = self.order.iter().position(|id| *id == found.id);
            Chosen {
                enabled: choice.enabled,
                cookies: choice.cookies,
                finished: choice.finished,
                settings,
                place: place.and_then(|at| u16::try_from(at).ok()),
                found,
            }
        });
        (chosen.collect(), note)
    }
}

/// The settings as the connector gets them. One that is missing or does not fit is left out, so
/// that the connector itself can say what it needs.
fn values(
    id: &str,
    fields: &[Field],
    mut given: Map<String, Value>,
    secrets: &Secrets,
    note: &mut Option<String>,
) -> Values {
    let mut all = Values::new();
    for field in fields {
        if field.tag == Tag::Secret {
            // One written in the file by hand is not used.
            given.remove(&field.key);
            match secrets.get(id, field) {
                Ok(Some(text)) => {
                    given.insert(field.key.clone(), text.into());
                }
                Ok(None) => {}
                Err(why) => *note = Some(why),
            }
        }
        all.extend(
            validate_settings(std::slice::from_ref(field), &given)
                .into_iter()
                .flatten(),
        );
    }
    all
}

/// The connectors' secrets in the operating system's store.
pub struct Secrets<'a> {
    store: Option<&'a dyn SecretStore>,
    ns: String,
}

impl Secrets<'static> {
    /// Those of the EDM whose choices are at `path`.
    pub fn at(path: &Path) -> Self {
        Self {
            store: crate::settings::store(),
            ns: edm_core::secretstore::namespace(path),
        }
    }

    /// The keys of `found`'s secrets that are kept.
    pub fn kept(found: &Found) -> Vec<String> {
        Self::at(&crate::settings::home().join(paths::CONNECTORS_FILE)).keys(found)
    }
}

impl Secrets<'_> {
    fn keys(&self, found: &Found) -> Vec<String> {
        let fields = found.manifest.iter().flat_map(|m| &m.settings_schema);
        fields
            .filter(|field| field.tag == Tag::Secret)
            .filter(|field| matches!(self.get(&found.id, field), Ok(Some(_))))
            .map(|field| field.key.clone())
            .collect()
    }

    /// Deletes those of `found`, by its manifest: one that cannot be read names none.
    fn forget(&self, found: &Found) -> Result<(), String> {
        let fields = found.manifest.iter().flat_map(|m| &m.settings_schema);
        fields
            .filter(|field| field.tag == Tag::Secret && self.store.is_some())
            .try_for_each(|field| self.put(&found.id, field, ""))
    }

    fn name(&self, id: &str, key: &str) -> String {
        format!("dm:connector:{}:{id}:{key}", self.ns)
    }

    fn get(&self, id: &str, field: &Field) -> Result<Option<String>, String> {
        let Some(store) = self.store else {
            return Ok(None);
        };
        let kept = store.get(&self.name(id, &field.key)).map_err(|why| {
            format!(
                "the operating system's store for passwords could not be read ({why}): \"{}\" of \
                 {id} may be missing",
                field.label
            )
        })?;
        Ok(kept.and_then(|bytes| String::from_utf8(bytes).ok()))
    }

    /// Keeps `text`; an empty one forgets what was kept.
    fn put(&self, id: &str, field: &Field, text: &str) -> Result<(), String> {
        let name = self.name(id, &field.key);
        let done = match self.store {
            None => Err("there is none".to_owned()),
            Some(store) if text.is_empty() => store.delete(&name),
            Some(store) => store.put(&name, text.as_bytes()),
        };
        done.map_err(|why| {
            format!(
                "\"{}\" was not saved: the operating system's store for passwords could not be \
                 used ({why})",
                field.label
            )
        })
    }
}

#[cfg(test)]
mod tests;
