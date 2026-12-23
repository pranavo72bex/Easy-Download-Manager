// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector EDM's tests use, by itself.

use std::io::Write as _;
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
