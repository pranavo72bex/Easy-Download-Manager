// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A connector to test EDM with (`edm_test_support::connector_stand_in`). It answers `hello`, and
//! `resolve` with the link it was given, named as the language it was told, unless a word in that link has it misbehave:
//! `to=` and an address (that one, with the request's number on it, and a header `X-Stand-In`;
//! `three&to=`: three of them),
//! `hang`, `end`, `rubbish`, `long` (a line of 9 MiB) `noise` (1 MiB on standard error first)
//! or `chatty` (30 lines there).
//! It is an engine too (`engine.start` and the rest): a row is two files of 64 bytes, its name (what
//! follows the link's last `=`) over and over, written a little at a time into its folder from
//! where they end. With `halfway` in the link it ends with half written, where it began with none;
//! with `silent` it says no status, with `seldom` one in 1.1 seconds, of 32 bytes more; with `outside` its files are named outside its folder.
//! With `--once`, or as a program named `once`, it is one of the short form. It says `ended` on
//! standard error when its input ends.

use std::collections::BTreeMap;
use std::io::{BufRead as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let named = |a: &String| {
        std::path::Path::new(a)
            .file_stem()
            .is_some_and(|n| n == "once")
    };
    if std::env::args().any(|a| a == "--once" || named(&a)) {
        return once();
    }
    let mut out = std::io::stdout();
    let mut locale = String::new();
    // A crawl it is holding for a stop: its request's number.
    let mut held: Option<u64> = None;
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.contains("\"connector.cancel\"") {
            if let Some(asked) = held.take() {
                if number_of(&line, "id") == Some(asked) {
                    let result = Stop::answer();
                    writeln!(out, r#"{{"jsonrpc":"2.0","id":{asked},"result":{result}}}"#)?;
                }
            }
            continue;
        }
        // No number: not for this program.
        let Some(id) = number(&line) else { continue };
        if line.contains("\"connector.hello\"") {
            text(&line, "locale").clone_into(&mut locale);
            let result = r#"{"protocol":1,"id":"test.stand-in"}"#;
            writeln!(out, r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)?;
            continue;
        }
        if line.contains("\"engine.") {
            let result = engine(&line);
            writeln!(out, r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)?;
            continue;
        }
        if line.contains("\"connector.crawl\"") {
            let page = text(&line, "page").to_owned();
            let pages = format!(r#"{{"id":{id},"pages":1,"files":2}}"#);
            writeln!(
                out,
                r#"{{"jsonrpc":"2.0","method":"connector.pages","params":{pages}}}"#
            )?;
            if page.contains("hold") {
                held = Some(id);
                continue;
            }
            let stopped = page.contains("stopped");
            let files = r#"["https://example.com/a.zip","https://example.com/b.zip"]"#;
            let result = format!(r#"{{"files":{files},"pages":3,"stopped":{stopped}}}"#);
            writeln!(out, r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)?;
            continue;
        }
        if line.contains("\"connector.copy\"") {
            let folder = text(&line, "folder").to_owned();
            let result = format!(
                r#"{{"pages":2,"resources":9,"index":"{folder}/index.html","stopped":false}}"#
            );
            writeln!(out, r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)?;
            continue;
        }
        let url = text(&line, "url");
        if url.contains("hang") {
            continue;
        }
        if url.contains("end") {
            return Ok(());
        }
        if url.contains("rubbish") {
            writeln!(out, "Traceback (most recent call last):")?;
            continue;
        }
        if url.contains("long") {
            writeln!(out, "{}", "a".repeat(9 * 1024 * 1024))?;
            continue;
        }
        if url.contains("noise") {
            let line = "n".repeat(1023);
            for _ in 0..1024 {
                eprintln!("{line}");
            }
        }
        if url.contains("chatty") {
            (0..30).for_each(|line| eprintln!("{line}"));
        }
        let progress = r#""method":"connector.progress","params":{"said":"Looking"}"#;
        writeln!(out, r#"{{"jsonrpc":"2.0",{progress}}}"#)?;
        let quality = text(&line, "quality");
        if url.contains("pick") && quality.is_empty() {
            let choices = format!(
                r#"[{{"id":"small","label":"Small"}},{{"id":"large","label":"Large, ask {id}"}}]"#
            );
            let result = format!(r#"{{"choices":{choices}}}"#);
            writeln!(out, r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)?;
            continue;
        }
        // An address of its own at each ask, as one that expires.
        if let Some((_, to)) = url.split_once("to=") {
            let target = |name: &str| {
                format!(
                    r#"{{"url":"{to}?ask={id}{name}","filename":"found{quality}{name}.bin","headers":{{"X-Stand-In":"yes"}}}}"#
                )
            };
            let names: &[_] = if url.contains("three&") {
                &["", "-2", "-3"]
            } else {
                &[""]
            };
            let targets: Vec<String> = names.iter().map(|name| target(name)).collect();
            let result = format!(r#"{{"targets":[{}]}}"#, targets.join(","));
            writeln!(out, r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)?;
            continue;
        }
        let result = format!(r#"{{"targets":[{{"url":"{url}","filename":"{locale}"}}]}}"#);
        writeln!(out, r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)?;
    }
    eprintln!("ended");
    Ok(())
}

/// The files of a row, and the length of each.
const FILES: [&str; 2] = ["one.bin", "two.bin"];
const LEN: usize = 64;

/// What EDM last asked of a row.
#[derive(Clone, Default)]
struct Row {
    paused: bool,
    /// The files' places to write; empty is all of them.
    only: Vec<usize>,
}

static ROWS: Mutex<BTreeMap<u64, Row>> = Mutex::new(BTreeMap::new());

fn rows() -> MutexGuard<'static, BTreeMap<u64, Row>> {
    ROWS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does what an `engine.` line asks; its answer.
fn engine(line: &str) -> String {
    let Some(row) = number_of(line, "row") else {
        return "{}".into();
    };
    let done = |done: bool| format!(r#"{{"done":{done}}}"#);
    let pause = |to: bool| {
        let mut rows = rows();
        let was = rows
            .get_mut(&row)
            .map(|r| std::mem::replace(&mut r.paused, to));
        done(was == Some(!to))
    };
    if line.contains("\"engine.start\"") {
        let url = text(line, "url").to_owned();
        let name = url.rsplit('=').next().unwrap_or_default().to_owned();
        let dir = PathBuf::from(text(line, "dir").replace(r"\\", r"\"));
        let (paused, only) = (false, places(line));
        rows().insert(row, Row { paused, only });
        let up = if url.contains("outside") { "../" } else { "" };
        let files = FILES.map(|path| format!(r#"{{"path":"{up}{path}","len":{LEN}}}"#));
        let files = files.join(",");
        let started = format!(
            r#"{{"name":"{name}","info_hash":"{row:040}","magnet":"{url}","files":[{files}]}}"#
        );
        std::thread::spawn(move || run(row, &url, name.as_bytes(), &dir));
        return started;
    }
    if line.contains("\"engine.pause\"") {
        return pause(true);
    }
    if line.contains("\"engine.resume\"") {
        return pause(false);
    }
    if line.contains("\"engine.reannounce\"") {
        return done(rows().get(&row).is_some_and(|r| !r.paused));
    }
    if line.contains("\"engine.select_files\"") {
        if let Some(asked) = rows().get_mut(&row) {
            asked.only = places(line);
        }
    }
    if line.contains("\"engine.remove\"") {
        rows().remove(&row);
        // Its files are left whatever is asked: EDM's own staging folder goes with the row.
    }
    "{}".into()
}

/// Writes a row's files until it is removed, saying how it stands at each step.
fn run(row: u64, url: &str, name: &[u8], dir: &Path) {
    let has =
        |file: usize| std::fs::metadata(dir.join(FILES[file])).map_or(0, |m| m.len() as usize);
    let all: Vec<usize> = (0..FILES.len()).collect();
    let (some, pause) = if url.contains("seldom") {
        (32, 1100)
    } else {
        (4, 20)
    };
    let fresh = all.iter().all(|&file| has(file) == 0);
    loop {
        let Some(asked) = rows().get(&row).cloned() else {
            return;
        };
        let wanted = if asked.only.is_empty() {
            &all
        } else {
            &asked.only
        };
        let total = wanted.len() * LEN;
        let next = wanted.iter().find(|&&file| has(file) < LEN);
        if let (Some(&file), false) = (next, asked.paused) {
            let at = has(file);
            let bytes: Vec<u8> = name
                .iter()
                .copied()
                .cycle()
                .skip(at % name.len().max(1))
                .take(some)
                .collect();
            let written = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(dir.join(FILES[file]))
                .and_then(|mut to| to.write_all(&bytes));
            if written.is_err() || bytes.is_empty() {
                return;
            }
        }
        let progress: usize = wanted.iter().map(|&file| has(file)).sum();
        if url.contains("halfway") && fresh && progress * 2 >= total {
            std::process::exit(1);
        }
        let state = if asked.paused { "paused" } else { "live" };
        let finished = progress == total;
        let counts = format!(
            r#""progress_bytes":{progress},"uploaded_bytes":0,"total_bytes":{total},"finished":{finished}"#
        );
        if !url.contains("silent") {
            let params = format!(r#"{{"row":{row},"state":"{state}",{counts}}}"#);
            println!(r#"{{"jsonrpc":"2.0","method":"engine.status","params":{params}}}"#);
        }
        std::thread::sleep(Duration::from_millis(pause));
    }
}

/// The places after `only`; none where it is `null` or not there.
fn places(line: &str) -> Vec<usize> {
    line.split_once("\"only\":[")
        .and_then(|(_, after)| after.split_once(']'))
        .map(|(all, _)| {
            all.split(',')
                .filter_map(|n| n.trim().parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Answers one line. The words here: `hang`, `end`, `error`, `env` (how many of EDM's variables it was
/// given, as the file's name) and `tell` (its line, on standard error).
fn once() -> std::io::Result<()> {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    let url = text(&line, "url");
    if url.contains("hang") {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
    if url.contains("end") {
        return Ok(());
    }
    if url.contains("tell") {
        eprintln!("asked with {line}");
    }
    println!(r#"{{"said":"Looking"}}"#);
    if url.contains("error") {
        println!(r#"{{"error":"Sign in first"}}"#);
        return Ok(());
    }
    let edms = std::env::vars_os().filter(|(name, _)| name.to_string_lossy().starts_with("EDM"));
    let name = edms.count();
    println!(r#"{{"targets":[{{"url":"{url}","filename":"{name}"}}]}}"#);
    println!("this is not read");
    Ok(())
}

/// What a crawl stopped after one page answers.
struct Stop;

impl Stop {
    fn answer() -> &'static str {
        r#"{"files":["https://example.com/partial.zip"],"pages":1,"stopped":true}"#
    }
}

/// The message's own number. Read by hand: this crate has the standard library alone.
fn number(line: &str) -> Option<u64> {
    if line.contains("\"connector.cancel\"") {
        return None;
    }
    number_of(line, "id")
}

/// The number called `name`.
fn number_of(line: &str, name: &str) -> Option<u64> {
    let after = line.split_once(&format!("\"{name}\":"))?.1;
    let end = after.find(|c: char| !c.is_ascii_digit())?;
    after[..end].parse().ok()
}

/// The text called `name`, as it is written in the line; the tests' have nothing escaped.
fn text<'a>(line: &'a str, name: &str) -> &'a str {
    line.split_once(&format!("\"{name}\":\""))
        .and_then(|(_, after)| after.split_once('"'))
        .map_or("", |(value, _)| value)
}
