// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! EDM's own checks, run as `cargo xtask <job>` from the repository's root.
//!
//! - `scorecard` writes `docs/scorecard.md`: what is done, partial and
//!   missing, counted from the parity matrix, the server zoo and the fuzz
//!   tests.
//! - `layers` holds the crates to the shape they are meant to have: the
//!   engine knows no window, the extension has no sockets, nothing leans on
//!   the window; and no file or function grows past its size (`sizes.rs`), which
//!   `size-baseline` lowers the baselines to as they shrink, and no crate comes in more
//!   versions than `doubles-baseline.txt` lists (`doubles.rs`), which `doubles-baseline`
//!   shortens it to as they fall.
//! - `privacy` holds EDM to being free and private: no analytics or crash
//!   reporting crate anywhere in the build, and no address in shipped code
//!   but the project's own release page, which is fetched only when asked.
//!
//! - `headers` holds every source file of EDM's own to its copyright and
//!   licence header (`headers.rs`); `headers fix` writes the missing ones.
//!
//! Each is also a test, so `cargo test --workspace` runs them.
//!
//! - `check` runs everything that needs no window, the app's and the extension's, in one command
//!   (`check.rs`): formatting, lints, licences, the tests (and through them the checks above).
//! - `i18n` says, per language, which strings its catalog lacks and which no native speaker
//!   has read yet (`i18n.rs`, `docs/guide/translating.md`); `i18n --issue <code>` writes the
//!   issue a reader of that language takes.
//! - `crates-list`, `sign-release` and `verify-release` say what a release is built from and
//!   sign the digest of each of its files, so anyone can check one (`release.rs`, gaps row W21).
//! - `help-check` fails where a sentence a person can see (a row's note, a failure the engine
//!   says, a word of Options) has no entry in the help (`help.rs`, `docs/guide/`).
//! - `package` makes this system's installers with cargo-packager, run where its settings are
//!   (`package.rs`); it and the others work from the repository's root too
//!   (`.cargo/config.toml` there).
//! - `build`, `test` and `qa` build EDM and its extension, run the tests and run
//!   `scripts/human-qa.py`, the same on every system, as `package` makes the installers
//!   (`tasks.rs`, gaps row X7).

mod android_manifest;
#[cfg(test)]
mod baseline;
mod check;
mod doubles;
mod env_check;
mod hardening;
mod headers;
mod help;
mod i18n;
mod layers;
mod package;
mod privacy;
mod release;
mod scorecard;
mod sizes;
mod tasks;
mod update_key;
mod vendor;
mod vendor_marks;
mod words;
mod workspace;

use std::path::{Path, PathBuf};

fn main() {
    let job = std::env::args().nth(1).unwrap_or_default();
    let result = match job.as_str() {
        "check" => check::run(&root()),
        "hardening-check" => hardening::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "android-manifest" => android_manifest::run(&root(), std::env::args().nth(2).as_deref()),
        "help-check" => help::run(&root()),
        "i18n" => i18n::run(&root(), &std::env::args().skip(2).collect::<Vec<_>>()),
        "words" => words::run(&root(), &std::env::args().skip(2).collect::<Vec<_>>()),
        "package" => package::run(&root(), &std::env::args().skip(2).collect::<Vec<_>>()),
        "build" => tasks::build(&root(), &std::env::args().skip(2).collect::<Vec<_>>()),
        "test" => tasks::test(&root(), &std::env::args().skip(2).collect::<Vec<_>>()),
        "qa" => tasks::qa(&root(), &std::env::args().skip(2).collect::<Vec<_>>()),
        "vendor" => vendor::run(&root(), &std::env::args().skip(2).collect::<Vec<_>>()),
        "scorecard" => scorecard::write_scorecard(),
        "layers" => {
            layers::layers().map(|()| "the crates are layered as they should be".to_string())
        }
        "size-baseline" => sizes::lower(&root()),
        "doubles-baseline" => {
            doubles::rewrite(&root(), &std::env::args().skip(2).collect::<Vec<_>>())
        }
        "privacy" => privacy::privacy().map(|()| "nothing phones home".to_string()),
        "parity" => scorecard::parity_evidence()
            .map(|()| "every test docs/parity.md cites exists".to_string()),
        "secrets" => {
            privacy::secrets().map(|()| "no credential is written into a tracked file".to_string())
        }
        "update-key" => update_key::update_key(),
        "sign-manifest" => update_key::sign_manifest(&root(), std::env::args().nth(2).as_deref()),
        "crates-list" => release::write_crates_list(&root(), std::env::args().nth(2).as_deref()),
        "sign-release" => release::sign_release(&root(), std::env::args().nth(2).as_deref()),
        "verify-release" => release::verify_release(&root(), std::env::args().nth(2).as_deref()),
        "headers" if std::env::args().nth(2).as_deref() == Some("fix") => headers::fix(&root())
            .map(|n| format!("a copyright and licence header written into {n} files")),
        "headers" => {
            licence_headers().map(|()| "every source file carries its licence header".to_string())
        }
        _ => Err(tasks::USAGE.to_string()),
    };
    match result {
        Ok(said) => println!("{said}"),
        Err(why) => {
            eprintln!("{why}");
            std::process::exit(1);
        }
    }
}

/// Every source file of EDM's own carries the copyright and licence header
/// (`headers.rs`), so a copy of any one of them says whose it is and on what terms.
fn licence_headers() -> Result<(), String> {
    let missing = headers::missing(&root())?;
    if missing.is_empty() {
        return Ok(());
    }
    let names: Vec<_> = missing.iter().map(|(n, _)| n.as_str()).collect();
    Err(format!(
        "{} source files have no copyright and licence header (run `cargo xtask headers fix` from the repository's root):\n{}",
        names.len(),
        names.join("\n")
    ))
}

/// The repository root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("../.."))
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether a file is a test file of its own: `tests.rs`, or `<what>_tests.rs` beside it.
fn is_test_file(file: &Path) -> bool {
    file.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == "tests.rs" || n.ends_with("_tests.rs"))
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                // The built WebAssembly glue is generated, not written.
                if path.file_name().is_some_and(|n| n == "pkg") {
                    continue;
                }
                found.extend(walk(&path));
            } else if path
                .extension()
                .is_some_and(|e| e == "rs" || e == "js" || e == "json" || e == "html")
            {
                found.push(path);
            }
        }
    }
    found
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;

    /// The app's and the extension's tables of YouTube's picture formats name the same formats
    /// at the same heights (gaps row Y14): the panel's label and the download agree.
    #[test]
    fn the_youtube_format_tables_agree() {
        use std::collections::BTreeMap;
        let app =
            std::fs::read_to_string(root().join("crates/edm-core/src/youtube/itags.rs")).unwrap();
        let mut ours = BTreeMap::new();
        for line in app.lines() {
            let line = line.trim();
            if let Some((itag, rest)) = line.split_once(" => video(") {
                let height = rest.split(',').next().unwrap().trim();
                ours.insert(
                    itag.trim().parse::<u32>().unwrap(),
                    height.parse::<u32>().unwrap(),
                );
            }
        }
        let extension =
            std::fs::read_to_string(root().join("crates/edm-catcher/src/decide/streams.rs"))
                .unwrap();
        let table = extension
            .split("fn itag_height")
            .nth(1)
            .and_then(|rest| rest.split("_ => return None").next())
            .unwrap();
        let mut theirs = BTreeMap::new();
        for line in table.lines() {
            let Some((itags, height)) = line.trim().split_once(" => ") else {
                continue;
            };
            let Ok(height) = height.trim_end_matches(',').trim().parse::<u32>() else {
                continue;
            };
            for itag in itags.split('|') {
                if let Ok(itag) = itag.trim().parse::<u32>() {
                    if height > 0 {
                        theirs.insert(itag, height);
                    }
                }
            }
        }
        assert!(!ours.is_empty() && !theirs.is_empty());
        assert_eq!(ours, theirs, "the two tables of picture formats differ");
    }

    #[test]
    fn every_source_file_carries_its_licence_header() {
        if let Err(why) = licence_headers() {
            panic!("{why}");
        }
    }

    /// A folder of its own under the system's temporary one, removed when
    /// dropped (xtask has no crate for it).
    pub(crate) struct Scratch(pub(crate) PathBuf);

    impl Scratch {
        pub(crate) fn new(what: &str) -> Scratch {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let dir =
                std::env::temp_dir().join(format!("xtask-{what}-{}-{nanos}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_walk_finds_source_files_and_passes_over_built_glue() {
        let dir = Scratch::new("walk");
        let root = &dir.0;
        std::fs::create_dir_all(root.join("pkg")).unwrap();
        std::fs::create_dir_all(root.join("sub")).unwrap();
        for file in [
            "a.rs",
            "b.txt",
            "pkg/glue.js",
            "sub/c.json",
            "sub/d.html",
            "sub/e.md",
        ] {
            std::fs::write(root.join(file), "").unwrap();
        }
        let mut found: Vec<String> = walk(root)
            .iter()
            .map(|p| {
                // Windows names them with `\`.
                let rel = p.strip_prefix(root).unwrap();
                rel.iter()
                    .map(|part| part.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .collect();
        found.sort();
        assert_eq!(found, ["a.rs", "sub/c.json", "sub/d.html"]);
        assert!(walk(&root.join("not there")).is_empty());
    }
}
