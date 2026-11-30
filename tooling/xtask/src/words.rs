// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! `cargo xtask words`: how long the window's words are, and that they do not grow (gaps row V6).
//!
//! Counts the English strings over 60 and over 120 characters, and the translations over 1.4
//! times the length of their English (for an English of 12 characters or more, where a few
//! letters' difference is not a ratio), and the short labels in Title Case ("Stop All"; words in
//! capitals such as "EDM" do not count). The counts are kept in `docs/words-baseline.json`; the
//! command fails when a count is above it, so a new long string or a translation that runs long
//! is caught and the old ones are cut over time. `--write` keeps the present counts as the
//! baseline, once they have fallen.

use std::path::Path;

const TEMPLATE: &str = "assets/i18n/template/catalog.json";
const DIR: &str = "assets/i18n";
const BASELINE: &str = "docs/words-baseline.json";
const USAGE: &str = "usage: cargo xtask words [--write]";
/// A string over this many characters is long, and over `VERY_LONG` too long for a phone.
const LONG: usize = 60;
const VERY_LONG: usize = 120;
/// A translation over this times its English is cut off or wraps where the English fits.
const RATIO: f64 = 1.4;
/// An English shorter than this has no ratio worth reading.
const RATIO_FROM: usize = 12;

/// What was counted.
#[derive(Debug, PartialEq, Eq)]
pub struct Counts {
    pub long: usize,
    pub very_long: usize,
    pub translations_over_ratio: usize,
    pub title_case: usize,
}

fn chars(s: &str) -> usize {
    s.chars().count()
}

/// Whether `s` is a short label in Title Case: two or more words that are not all capitals
/// ("EDM", "URL") and every one of them starts with a capital.
fn is_title_case(s: &str) -> bool {
    if chars(s) > 40 || s.contains(['.', '?', '!', ':', '{', '}']) {
        return false;
    }
    let words: Vec<&str> = s
        .split_whitespace()
        .filter(|w| w.chars().next().is_some_and(char::is_alphabetic))
        .filter(|w| w.chars().any(char::is_lowercase))
        .collect();
    words.len() >= 2 && words.iter().all(|w| w.starts_with(char::is_uppercase))
}

/// The counts for the English `english` and the catalogs `catalogs` (English to translation).
pub fn count(english: &[String], catalogs: &[Vec<(String, String)>]) -> Counts {
    let over = |n: usize| english.iter().filter(|s| chars(s) > n).count();
    let translations_over_ratio = catalogs
        .iter()
        .flatten()
        .filter(|(en, tr)| {
            let (e, t) = (chars(en), chars(tr));
            e >= RATIO_FROM && t > 0 && t as f64 > RATIO * e as f64
        })
        .count();
    Counts {
        long: over(LONG),
        very_long: over(VERY_LONG),
        translations_over_ratio,
        title_case: english.iter().filter(|s| is_title_case(s)).count(),
    }
}

/// The fields of `now` that are above `kept`, each as a sentence.
pub fn rises(now: &Counts, kept: &Counts) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |what: &str, a: usize, b: usize| {
        if a > b {
            out.push(format!("{what}: {a}, was {b}"));
        }
    };
    check("strings over 60 characters", now.long, kept.long);
    check("strings over 120 characters", now.very_long, kept.very_long);
    check("labels in Title Case", now.title_case, kept.title_case);
    check(
        "translations over 1.4 times their English",
        now.translations_over_ratio,
        kept.translations_over_ratio,
    );
    out
}

fn read_object(path: &Path) -> Result<Vec<(String, String)>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let object = value
        .as_object()
        .ok_or_else(|| format!("{}: not an object", path.display()))?;
    Ok(object
        .iter()
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
        .collect())
}

fn read_baseline(path: &Path) -> Result<Counts, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let field = |name: &str| {
        v[name]
            .as_u64()
            .map(|n| n as usize)
            .ok_or_else(|| format!("{}: no number named {name}", path.display()))
    };
    Ok(Counts {
        long: field("long")?,
        very_long: field("very_long")?,
        translations_over_ratio: field("translations_over_ratio")?,
        title_case: field("title_case")?,
    })
}

/// `cargo xtask words [--write]`.
pub fn run(root: &Path, args: &[String]) -> Result<String, String> {
    let write = match args {
        [] => false,
        [flag] if flag == "--write" => true,
        _ => return Err(USAGE.to_string()),
    };
    let english: Vec<String> = read_object(&root.join(TEMPLATE))?
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    let mut catalogs = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(root.join(DIR))
        .map_err(|e| format!("{DIR}: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    for file in files {
        catalogs.push(read_object(&file)?);
    }
    let now = count(&english, &catalogs);
    let said = format!(
        "{} strings over {LONG} characters, {} over {VERY_LONG}; {} translations over {RATIO} times their English; {} labels in Title Case",
        now.long, now.very_long, now.translations_over_ratio, now.title_case
    );
    let path = root.join(BASELINE);
    if write {
        let json = format!(
            "{{\n  \"long\": {},\n  \"very_long\": {},\n  \"translations_over_ratio\": {},\n  \"title_case\": {}\n}}\n",
            now.long, now.very_long, now.translations_over_ratio, now.title_case
        );
        std::fs::write(&path, json).map_err(|e| format!("{BASELINE}: {e}"))?;
        return Ok(format!("{said}; kept in {BASELINE}"));
    }
    let problems = rises(&now, &read_baseline(&path)?);
    if problems.is_empty() {
        Ok(said)
    } else {
        Err(format!(
            "{said}\nmore than {BASELINE} allows (cut the words, or --write once they have fallen):\n  {}",
            problems.join("\n  ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_strings_and_long_translations_are_counted() {
        let english = vec!["Stop".to_string(), "x".repeat(61), "y".repeat(121)];
        let catalog = vec![
            ("Stop all downloads".to_string(), "a".repeat(26)),
            ("Stop all downloads".to_string(), "a".repeat(25)),
            ("Stop".to_string(), "a".repeat(20)),
        ];
        let now = count(&english, &[catalog]);
        assert_eq!(
            now,
            Counts {
                long: 2,
                very_long: 1,
                translations_over_ratio: 1,
                title_case: 0
            }
        );
    }

    #[test]
    fn title_case_is_found_in_short_labels_and_not_in_names_or_sentences() {
        assert!(is_title_case("Hide Others"));
        assert!(is_title_case("Dial Up / VPN"));
        assert!(!is_title_case("Hide others"));
        assert!(!is_title_case("Add URL"));
        assert!(!is_title_case("About EDM"));
        assert!(!is_title_case("Stop"));
        assert!(!is_title_case("Is This Done? Yes"));
    }

    #[test]
    fn only_a_count_above_its_baseline_is_a_problem() {
        let kept = Counts {
            long: 5,
            very_long: 2,
            translations_over_ratio: 3,
            title_case: 1,
        };
        let fewer = Counts {
            long: 4,
            very_long: 2,
            translations_over_ratio: 3,
            title_case: 1,
        };
        let more = Counts {
            long: 5,
            very_long: 3,
            translations_over_ratio: 3,
            title_case: 1,
        };
        assert!(rises(&fewer, &kept).is_empty());
        assert_eq!(rises(&more, &kept).len(), 1);
    }
}
