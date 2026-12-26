// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Packs what the program carries as text (gzip), as it is a third of the size so.
//!
//! The catalogs, with the English text once instead of in every language: `english.json` is the
//! list of keys, `<language>.json` its translations in the same order.
//! A catalog has one `"English": "translation"` to a line, so no JSON reader is needed here;
//! `every_translation_is_the_catalogs_own` in edm-desktop-base holds the result to the files.
//!
//! The guide's pages that EDM shows offline ([`PAGES`]), as the list `guide.rs`.

use std::collections::HashMap;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// The catalog whose keys the others are written in the order of.
const FIRST: &str = "es";

/// The guide's pages EDM carries, by name, in the order a search gives them.
const PAGES: &[&str] = &[
    "download-details",
    "scheduler",
    "options",
    "options-general",
    "options-downloads",
    "options-folders",
    "options-advanced",
    "options-browser",
    "properties",
    "grabber",
    "speed-limiter",
    "add-url",
    "failures",
    "first-download",
    "browser-downloads",
    "overnight-downloads",
    "download-a-video",
    "resuming",
    "speed-limits",
    "usb-stick",
    // The smaller dialogs' own pages, for the "?" every dialog has at its foot.
    "numbered-series",
    "statistics",
    "connections",
    "activity",
    "move-to-queue",
    "move-rename",
    "update-link",
    "add-trackers",
];

/// Writes `text` packed.
fn pack(to: &Path, text: &str) -> Result<(), Box<dyn Error>> {
    let mut gz = flate2::write::GzEncoder::new(fs::File::create(to)?, flate2::Compression::best());
    gz.write_all(text.as_bytes())?;
    gz.finish()?;
    Ok(())
}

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
    pack(
        &to.join("english.json.gz"),
        &format!("[{}]", english.join(",")),
    )?;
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
        let name = path
            .file_stem()
            .and_then(|n| n.to_str())
            .ok_or("a catalog has a name")?;
        pack(
            &to.join(format!("{name}.json.gz")),
            &format!("[{}]", list.join(",")),
        )?;
    }

    let from = Path::new("../../docs/guide");
    let mut guide = String::from("&[");
    for page in PAGES {
        let file = from.join(format!("{page}.md"));
        println!("cargo::rerun-if-changed={}", file.display());
        pack(
            &to.join(format!("{page}.md.gz")),
            &fs::read_to_string(&file)?,
        )?;
        write!(
            guide,
            "({page:?}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{page}.md.gz\"))),"
        )?;
    }
    guide.push(']');
    fs::write(to.join("guide.rs"), guide)?;
    Ok(())
}
