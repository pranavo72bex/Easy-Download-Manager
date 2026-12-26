// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A person's own connector begun: the two files of `template/`, which take a site's links.

use super::manifest::is_id;
use crate::category::host_of;
use crate::paths::CONNECTORS;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The longest a name's part of an ID may be; a number still fits after it.
const LONGEST: usize = 48;

/// Makes a connector called `name` for the links of `site`, a host or any link of it, among those
/// in EDM's `home`: its folder, or in words why there is none.
pub fn begin(name: &str, site: &str, home: &Path) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("write a name".into());
    }
    let site = plain_host(site).ok_or("write a site, as example.com")?;
    let manifest = include_str!("template/manifest.json")
        .replace("example.com", &site)
        .replace("\"My site\"", &serde_json::Value::from(name).to_string());
    // The copy is the person's own, so EDM's licence, the lines above the first empty one, stays out.
    let program = include_str!("template/connector.py");
    let program = program.split_once("\n\n").map_or(program, |(_, own)| own);
    let program = program.replace("example.com", &site);

    let folder = new_folder(name, &home.join(CONNECTORS))?;
    let write = |file: &str, text: String| {
        let path = folder.join(file);
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    };
    write("manifest.json", manifest)?;
    write("connector.py", program)?;
    Ok(folder)
}

/// The host in what was typed for a site, without its `www.`. What is not plain is refused, as it
/// is written into a program.
fn plain_host(typed: &str) -> Option<String> {
    let typed = typed.trim();
    let host = Some(host_of(typed))
        .filter(|host| !host.is_empty())
        .unwrap_or_else(|| host_of(&format!("https://{typed}")));
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    (!host.is_empty() && host.chars().all(plain)).then(|| host.to_owned())
}

/// A folder `my.<name>` made in `own`, with a number after it where there is one already.
fn new_folder(name: &str, own: &Path) -> Result<PathBuf, String> {
    let say = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
    fs::create_dir_all(own).map_err(|e| say(own, e))?;
    let base = id_of(name);
    for number in 1..1000 {
        let id = match number {
            1 => base.clone(),
            _ => format!("{base}-{number}"),
        };
        let folder = own.join(id);
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(say(&folder, e)),
        }
    }
    Err(format!("{base} is there already; remove it first"))
}

/// `my.` and the letters and digits of `name`; a name with none of `a-z0-9` is `my.connector`.
fn id_of(name: &str) -> String {
    let lower = name.to_lowercase();
    let words = lower.split(|c: char| !c.is_ascii_alphanumeric());
    let mut slug = words
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    slug.truncate(LONGEST);
    let id = format!("my.{}", slug.trim_end_matches('-'));
    if is_id(id.as_bytes()) {
        id
    } else {
        "my.connector".into()
    }
}

#[cfg(test)]
mod tests;
