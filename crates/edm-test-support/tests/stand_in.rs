// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector EDM's tests use, by itself.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Command, Stdio};

/// What it writes when it is sent `lines` and its input is closed.
fn told(lines: &str) -> String {
    let mut child = Command::new(edm_test_support::connector_stand_in())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(lines.as_bytes()).unwrap();
    drop(input);
    String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
}

#[test]
fn it_answers_hello() {
    assert_eq!(
        told("{\"id\":1,\"jsonrpc\":\"2.0\",\"method\":\"connector.hello\",\"params\":{}}\n"),
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocol\":1,\"id\":\"test.stand-in\"}}\n"
    );
}

#[test]
fn it_answers_with_the_link() {
    let ask = r#"{"id":2,"method":"connector.resolve","params":{"url":"http://a/b"}}"#;
    let said = told(&format!("{ask}\n"));
    let answer = r#""id":2,"result":{"targets":[{"url":"http://a/b","filename":""}]}}"#;
    assert!(said.ends_with(&format!("{answer}\n")));
    assert_eq!(told(&format!("{}\n", ask.replace("/b", "/end"))), "");
}

#[test]
fn it_runs_pauses_and_goes_on() {
    let dir = std::env::temp_dir().join(format!("edm-stand-in-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = Command::new(edm_test_support::connector_stand_in())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut ask = |method: &str, more: &str| {
        let params = format!(r#"{{"row":7{more}}}"#);
        writeln!(
            input,
            r#"{{"id":1,"method":"engine.{method}","params":{params}}}"#
        )
        .unwrap();
    };
    let mut until = |word: &str| {
        lines
            .find(|l| l.as_ref().unwrap().contains(word))
            .unwrap()
            .unwrap()
    };
    let to = dir.display().to_string().replace('\\', r"\\");
    let start = format!(r#","source":{{"url":"magnet:?dn=abc"}},"dir":"{to}","only":[1]"#);
    ask("start", &start);
    assert!(until("\"files\"").contains(r#""name":"abc""#));
    ask("pause", "");
    assert!(until("\"done\"").contains("true"));
    let paused = until("\"paused\"");
    assert_eq!(until("\"paused\""), paused, "it wrote while paused");
    ask("resume", "");
    assert!(until("\"finished\":true").contains(r#""progress_bytes":64"#));
    ask("select_files", r#","only":null"#);
    assert!(until("\"progress_bytes\":128").contains("\"finished\":true"));
    ask("remove", r#","delete_files":false"#);
    until("\"result\":{}");
    assert!(std::fs::read(dir.join("one.bin"))
        .unwrap()
        .starts_with(b"abcabc"));
    drop(input);
    assert!(child.wait().unwrap().success());
    std::fs::remove_dir_all(&dir).unwrap();
}
