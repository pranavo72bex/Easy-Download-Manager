// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Writes the catalogs for the program with the English text once instead of in every language:
//! `english.json` is the list of keys, `<language>.json` its translations in the same order.
//! A catalog has one `"English": "translation"` to a line, so no JSON reader is needed here;
//! `every_translation_is_the_catalogs_own` in edm-desktop-base holds the result to the files.

use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// The catalog whose keys the others are written in the order of.
const FIRST: &str = "es";

/// Each line's key and translation, still quoted and escaped. A quote inside either is escaped,
/// so `": "` stands only between the two.
fn pairs(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter_map(|line| {
        let line = line.trim();
        let line = line.strip_suffix(',').unwrap_or(line);
        let at = line.find("\": \"")?;
        Some((&line[..=at], &line[at + 3..]))
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let from = Path::new("../../assets/i18n");
    println!("cargo::rerun-if-changed={}", from.display());
    let to = PathBuf::from(std::env::var("OUT_DIR")?);
    let first = fs::read_to_string(from.join(format!("{FIRST}.json")))?;
    let english: Vec<&str> = pairs(&first).map(|(key, _)| key).collect();
    fs::write(to.join("english.json"), format!("[{}]", english.join(",")))?;
    for entry in fs::read_dir(from)? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        let said: HashMap<&str, &str> = pairs(&text).collect();
        // One not translated is empty, and reads in English.
        let list: Vec<&str> = english
            .iter()
            .map(|key| said.get(key).copied().unwrap_or("\"\""))
            .collect();
        let name = path.file_name().ok_or("a catalog has a name")?;
        fs::write(to.join(name), format!("[{}]", list.join(",")))?;
    }
    Ok(())
}
