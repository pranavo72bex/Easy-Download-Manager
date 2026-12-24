// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use crate::settings::{check, Given, Tag, Wrong};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::fmt;

/// The longest manifest read, in bytes.
pub const LONGEST: usize = 64 * 1024;

/// The connectors that come with EDM, by ID and manifest: they have no folder.
pub const WITH_EDM: &[(&str, &str)] = &[
    ("edm.video", include_str!("../shipped/edm.video.json")),
    ("edm.torrent", include_str!("../shipped/edm.torrent.json")),
];

/// What a connector says of itself: its `manifest.json`, with what it left out filled in.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    /// Its folder's name.
    pub id: String,
    /// The name people see.
    pub name: String,
    /// Its own version, in its own words.
    pub version: String,
    /// What it does, in a sentence.
    pub description: String,
    /// Who made it.
    pub author: String,
    /// What is started.
    pub entrypoint: Entrypoint,
    /// What it can do for a link.
    pub modes: Vec<Mode>,
    /// Whether its process stays and answers many requests, rather than being started for one link.
    pub stays: bool,
    /// How many requests it takes at once.
    pub max_inflight: u32,
    /// Which links it takes.
    pub matchers: Matchers,
    /// What it asks the person to allow: `cookies`, `finished`.
    pub wants: Vec<String>,
    /// What a person can set.
    pub settings_schema: Vec<Field>,
}

impl Manifest {
    /// Whether it asks for the site's cookies.
    pub fn wants_cookies(&self) -> bool {
        self.wants.iter().any(|w| w == "cookies")
    }

    /// Whether it asks to be told of each finished download.
    pub fn wants_finished(&self) -> bool {
        self.wants.iter().any(|w| w == "finished")
    }
}

/// What a connector can do for a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Says where the file is; EDM fetches it.
    Resolve,
    /// Fetches it itself.
    Engine,
}

/// The connector's program, a file in its folder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Entrypoint {
    /// One file for every system.
    Same(String),
    /// Another file on Windows.
    PerSystem {
        /// The file on Windows.
        windows: String,
        /// The file everywhere else.
        other: String,
    },
}

impl Entrypoint {
    /// The file to start on Windows, or on any other system.
    pub fn file(&self, windows: bool) -> &str {
        match self {
            Self::Same(file) => file,
            Self::PerSystem { windows: file, .. } if windows => file,
            Self::PerSystem { other, .. } => other,
        }
    }
}

/// Which links it takes: one is enough.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Matchers {
    /// A link's scheme, as `magnet`.
    pub schemes: Vec<String>,
    /// The ending of its path, as `torrent`.
    pub extensions: Vec<String>,
    /// Its site, with those under it, as `example.com`.
    pub domains: Vec<String>,
    /// The highest wins, after the person's own order.
    pub priority: i32,
}

impl Default for Matchers {
    fn default() -> Self {
        Self {
            schemes: Vec::new(),
            extensions: Vec::new(),
            domains: Vec::new(),
            priority: 50,
        }
    }
}

/// One setting, as Options shows it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Field {
    /// The setting's name in the messages.
    pub key: String,
    /// What kind it is.
    #[serde(rename = "type")]
    pub tag: Tag,
    /// The words beside it.
    pub label: String,
    /// More words under it.
    #[serde(default)]
    pub description: String,
    /// What it is until a person changes it; a secret has none.
    #[serde(default)]
    pub default: Option<Value>,
    /// The lowest an `int` may be.
    #[serde(default)]
    pub min: Option<i64>,
    /// The highest an `int` may be.
    #[serde(default)]
    pub max: Option<i64>,
    /// What a `select` offers.
    #[serde(default)]
    pub options: Vec<Choice>,
}

/// One of a `select` setting's options.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Choice {
    /// What the connector gets.
    pub value: String,
    /// What the person reads.
    pub label: String,
}

impl Field {
    /// Whether `given` can be this setting.
    pub fn check(&self, given: &Value) -> Result<(), Wrong> {
        let (kind, fits) = match given {
            Value::Null => (Given::Nothing, false),
            Value::Bool(_) => (Given::Bool, true),
            Value::Number(n) => match n.as_i64() {
                Some(n) => (
                    Given::Int,
                    self.min.is_none_or(|min| n >= min) && self.max.is_none_or(|max| n <= max),
                ),
                None => (Given::Other, false),
            },
            Value::String(text) => (
                Given::Text,
                self.tag != Tag::Select || self.options.iter().any(|o| o.value == *text),
            ),
            Value::Array(_) | Value::Object(_) => (Given::Other, false),
        };
        check(self.tag, kind, fits).map(|_| ())
    }
}

/// What is wrong with a manifest: the field, and what to write there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    /// Empty where the whole file is wrong.
    pub field: String,
    /// What to write there.
    pub say: String,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.field.is_empty() {
            write!(f, "manifest.json: {}", self.say)
        } else {
            write!(f, "manifest.json, \"{}\": {}", self.field, self.say)
        }
    }
}

impl std::error::Error for ManifestError {}

fn wrong(field: impl Into<String>, say: impl Into<String>) -> ManifestError {
    ManifestError {
        field: field.into(),
        say: say.into(),
    }
}

/// The field `key`, or `None` where it is left out.
fn read<T: DeserializeOwned>(
    all: &Map<String, Value>,
    key: &str,
    say: &str,
) -> Result<Option<T>, ManifestError> {
    match all.get(key) {
        None => Ok(None),
        Some(value) => T::deserialize(value)
            .map(Some)
            .map_err(|e| wrong(key, format!("{say} ({e})"))),
    }
}

/// Reads a manifest whose folder is called `folder`, and fills in what it leaves out. An ID that
/// begins `edm.` passes: whoever reads a person's folders refuses it there.
pub fn validate_manifest(text: &str, folder: &str) -> Result<Manifest, ManifestError> {
    if text.len() > LONGEST {
        return Err(wrong("", "is over 64 KiB; make it shorter"));
    }
    let all: Map<String, Value> =
        serde_json::from_str(text).map_err(|e| wrong("", format!("is not a JSON object ({e})")))?;

    if read::<u32>(&all, "manifest", "write 1")?.unwrap_or(1) != 1 {
        return Err(wrong("manifest", "write 1, the only kind this EDM reads"));
    }
    let id = read(&all, "id", "write a text")?.unwrap_or_else(|| folder.to_owned());
    if !is_id(id.as_bytes()) {
        return Err(wrong(
            "id",
            "write 3 to 64 of a-z, 0-9, - and . with a . inside, as my.site; the folder has the same name",
        ));
    }
    if id != folder {
        return Err(wrong(
            "id",
            format!("write \"{folder}\", the folder's name"),
        ));
    }
    let name: String = read(&all, "name", "write a text")?.unwrap_or_default();
    if name.trim().is_empty() {
        return Err(wrong("name", "write the name people see"));
    }

    let entrypoint: Entrypoint = read(
        &all,
        "entrypoint",
        "write a file's name, or {\"windows\": …, \"other\": …}",
    )?
    .ok_or_else(|| wrong("entrypoint", "write the program's file, as connector.py"))?;
    if [true, false]
        .iter()
        .any(|windows| !is_inside(entrypoint.file(*windows).as_bytes()))
    {
        return Err(wrong(
            "entrypoint",
            "write a file inside the connector's folder, with / between folders",
        ));
    }

    let modes = read(&all, "modes", "write [\"resolve\"] or [\"engine\"]")?
        .unwrap_or_else(|| vec![Mode::Resolve]);
    if modes.is_empty() {
        return Err(wrong("modes", "write [\"resolve\"], or leave it out"));
    }
    let max_inflight = read(&all, "max_inflight", "write a number from 1")?.unwrap_or(1);
    if max_inflight == 0 {
        return Err(wrong("max_inflight", "write a number from 1"));
    }

    let wants: Vec<String> =
        read(&all, "wants", "write a list, as [\"cookies\"]")?.unwrap_or_default();
    Ok(Manifest {
        id,
        name,
        version: read(&all, "version", "write a text, as \"1.0\"")?
            .unwrap_or_else(|| "1".to_owned()),
        description: read(&all, "description", "write a text")?.unwrap_or_default(),
        author: read(&all, "author", "write a text")?.unwrap_or_default(),
        entrypoint,
        modes,
        stays: read(&all, "stays", "write true or false")?.unwrap_or(false),
        max_inflight,
        matchers: matchers_of(&all, wants.iter().any(|w| w == "finished"))?,
        wants,
        settings_schema: fields_of(&all)?,
    })
}

/// The links it takes; there may be none only where `else_useful`.
fn matchers_of(all: &Map<String, Value>, else_useful: bool) -> Result<Matchers, ManifestError> {
    let found: Matchers = read(
        all,
        "matchers",
        "write lists of texts, as {\"domains\": [\"example.com\"]}",
    )?
    .unwrap_or_default();
    let lists = [
        ("matchers.schemes", &found.schemes, "magnet"),
        ("matchers.extensions", &found.extensions, "torrent"),
        ("matchers.domains", &found.domains, "example.com"),
    ];
    if !else_useful && lists.iter().all(|(_, list, _)| list.is_empty()) {
        return Err(wrong(
            "matchers",
            "write which links it takes, as {\"domains\": [\"example.com\"]}",
        ));
    }
    for (field, list, example) in lists {
        // `https://example.com/` or `.torrent` would match nothing, and nobody would know why.
        let plain = |text: &String| {
            !text.is_empty()
                && !text.starts_with('.')
                && !text.contains(|c: char| c == '/' || c == ':' || c.is_whitespace())
        };
        if !list.iter().all(plain) {
            return Err(wrong(field, format!("write it plainly, as \"{example}\"")));
        }
    }
    Ok(found)
}

fn fields_of(all: &Map<String, Value>) -> Result<Vec<Field>, ManifestError> {
    let given: Vec<Value> = read(all, "settings_schema", "write a list")?.unwrap_or_default();
    let mut fields: Vec<Field> = Vec::with_capacity(given.len());
    for (at, value) in given.iter().enumerate() {
        let place = format!("settings_schema[{at}]");
        let field = Field::deserialize(value)
            .map_err(|e| wrong(&place, format!("write key, type and label ({e})")))?;
        if field.key.is_empty() {
            return Err(wrong(format!("{place}.key"), "write the setting's name"));
        }
        if fields.iter().any(|earlier| earlier.key == field.key) {
            return Err(wrong(
                format!("{place}.key"),
                format!("\"{}\" is there twice; write another", field.key),
            ));
        }
        if field.tag == Tag::Select && field.options.is_empty() {
            return Err(wrong(
                format!("{place}.options"),
                "write what can be chosen, as [{\"value\": \"a\", \"label\": \"A\"}]",
            ));
        }
        if matches!((field.min, field.max), (Some(min), Some(max)) if min > max) {
            return Err(wrong(
                format!("{place}.min"),
                "write a number not above max",
            ));
        }
        if let Some(default) = &field.default {
            if field.tag == Tag::Secret {
                return Err(wrong(
                    format!("{place}.default"),
                    "leave it out: a secret is the person's own",
                ));
            }
            if field.check(default).is_err() {
                return Err(wrong(
                    format!("{place}.default"),
                    "write one that the setting itself allows",
                ));
            }
        }
        fields.push(field);
    }
    Ok(fields)
}

/// Whether `path` names a file inside the connector's own folder on every system: relative, `/`
/// between its parts, no part empty, `.` or `..`, and no `\`, `:` or NUL.
pub fn is_inside(path: &[u8]) -> bool {
    let (mut len, mut dots) = (0usize, 0usize);
    for &b in path {
        match b {
            0 | b'\\' | b':' => return false,
            b'/' => {
                if len == 0 || (len == dots && len <= 2) {
                    return false;
                }
                (len, dots) = (0, 0);
            }
            _ => {
                len += 1;
                dots += usize::from(b == b'.');
            }
        }
    }
    !(len == 0 || (len == dots && len <= 2))
}

/// The same said another way: by looking at each place alone.
#[cfg(kani)]
fn stays_inside(path: &[u8]) -> bool {
    let edge = |at: usize| at >= path.len() || path[at] == b'/';
    if path.is_empty() || path[0] == b'/' {
        return false;
    }
    let mut at = 0;
    while at < path.len() {
        let begins = at == 0 || path[at - 1] == b'/';
        if matches!(path[at], 0 | b'\\' | b':') {
            return false;
        }
        if begins && edge(at) {
            return false;
        }
        if begins && path[at] == b'.' && (edge(at + 1) || (path[at + 1] == b'.' && edge(at + 2))) {
            return false;
        }
        at += 1;
    }
    path[path.len() - 1] != b'/'
}

/// Whether `id` can be a connector's ID, which is also its folder's name: 3 to 64 of `a-z`,
/// `0-9`, `-` and `.`, with a `.` inside and every part beginning and ending in a letter or digit.
pub fn is_id(id: &[u8]) -> bool {
    if id.len() < 3 || id.len() > 64 {
        return false;
    }
    let (mut before, mut dotted) = (b'.', false);
    for &b in id {
        match b {
            b'a'..=b'z' | b'0'..=b'9' => {}
            b'-' if before != b'.' => {}
            b'.' if before != b'.' && before != b'-' => dotted = true,
            _ => return false,
        }
        before = b;
    }
    dotted && before != b'.' && before != b'-'
}

/// Every `.` has a letter or digit at each side.
#[cfg(kani)]
fn dots_are_between(id: &[u8]) -> bool {
    let plain = |at: usize| at < id.len() && id[at].is_ascii_alphanumeric();
    let mut at = 0;
    while at < id.len() {
        if id[at] == b'.' && (at == 0 || !plain(at - 1) || !plain(at + 1)) {
            return false;
        }
        at += 1;
    }
    plain(0) && plain(id.len() - 1)
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(10)]
    fn verify_is_inside() {
        let bytes: [u8; 8] = kani::any();
        let path = kani::slice::any_slice_of_array(&bytes);
        let ok = is_inside(path);
        assert_eq!(ok, stays_inside(path));
        kani::cover!(ok && path.len() == 8, "a long path passes");
        kani::cover!(
            !ok && path.len() > 3 && path[0] == b'a',
            "one begun well is refused"
        );
    }

    #[kani::proof]
    #[kani::unwind(10)]
    fn verify_is_id() {
        let bytes: [u8; 8] = kani::any();
        let id = kani::slice::any_slice_of_array(&bytes);
        let ok = is_id(id);
        assert!(!ok || (stays_inside(id) && dots_are_between(id)));
        kani::cover!(ok && id.len() == 8, "a long ID passes");
        kani::cover!(!ok && id.len() == 8, "a long ID is refused");
    }
}

#[cfg(test)]
mod tests;
