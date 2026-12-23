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
//! With `--once`, or as a program named `once`, it is one of the short form. It says `ended` on
//! standard error when its input ends.

use std::io::{BufRead as _, Write as _};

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
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        // No number: connector.cancel, or not for this program.
        let Some(id) = number(&line) else { continue };
        if line.contains("\"connector.hello\"") {
            text(&line, "locale").clone_into(&mut locale);
            let result = r#"{"protocol":1,"id":"test.stand-in"}"#;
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

/// The message's own number. Read by hand: this crate has the standard library alone.
fn number(line: &str) -> Option<u64> {
    if line.contains("\"connector.cancel\"") {
        return None;
    }
    let after = line.split_once("\"id\":")?.1;
    let end = after.find(|c: char| !c.is_ascii_digit())?;
    after[..end].parse().ok()
}

/// The text called `name`, as it is written in the line; the tests' have nothing escaped.
fn text<'a>(line: &'a str, name: &str) -> &'a str {
    line.split_once(&format!("\"{name}\":\""))
        .and_then(|(_, after)| after.split_once('"'))
        .map_or("", |(value, _)| value)
}
