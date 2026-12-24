// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use crate::rpc::read_short;

const FULL: &str = r#"{
  "manifest": 1,
  "id": "community.torbox",
  "name": "TorBox",
  "version": "1.0.0",
  "description": "Magnets through your TorBox account",
  "author": "You",
  "entrypoint": "torbox.py",
  "modes": ["resolve"],
  "max_inflight": 1,
  "matchers": { "schemes": ["magnet"], "extensions": [], "domains": [], "priority": 50 },
  "wants": [],
  "settings_schema": [
    { "key": "api_key", "type": "secret", "label": "API key", "description": "From TorBox › Settings" }
  ]
}"#;

#[test]
fn the_example_is_read() {
    let read = validate_manifest(FULL, "community.torbox").unwrap();
    assert_eq!(read.name, "TorBox");
    assert_eq!(read.entrypoint.file(true), "torbox.py");
    assert_eq!(read.modes, [Mode::Resolve]);
    assert_eq!(read.matchers.schemes, ["magnet"]);
    assert_eq!(read.settings_schema[0].tag, Tag::Secret);
}

#[test]
fn three_fields_are_enough() {
    let text = r#"{ "name": "My site", "entrypoint": "connector.py",
        "matchers": { "domains": ["example.com"] }, "not known": 1 }"#;
    let read = validate_manifest(text, "my.site").unwrap();
    assert_eq!(read.id, "my.site");
    assert_eq!(read.version, "1");
    assert_eq!(read.modes, [Mode::Resolve]);
    assert_eq!(read.max_inflight, 1);
    assert_eq!(read.matchers.priority, 50);
    assert!(!read.stays && read.wants.is_empty() && read.settings_schema.is_empty());
}

#[test]
fn one_told_of_finished_downloads_may_take_no_links() {
    let text =
        |wants: &str| format!(r#"{{"name": "a", "entrypoint": "a.py", "wants": [{wants}]}}"#);
    let read = validate_manifest(&text("\"finished\""), "my.site").unwrap();
    assert!(read.wants_finished() && !read.wants_cookies());
    assert!(read.matchers.domains.is_empty());
    let why = validate_manifest(&text("\"cookies\""), "my.site").unwrap_err();
    assert_eq!(why.field, "matchers");
}

#[test]
fn a_program_may_be_another_file_on_windows() {
    let text = r#"{ "name": "a", "entrypoint": {"windows": "tool.exe", "other": "tool"},
        "matchers": { "schemes": ["magnet"] } }"#;
    let read = validate_manifest(text, "my.site").unwrap();
    assert_eq!(read.entrypoint.file(true), "tool.exe");
    assert_eq!(read.entrypoint.file(false), "tool");
}

/// `FULL` with `field` made `value`, or taken out where there is none.
fn with(field: &str, value: Option<Value>) -> String {
    let mut all: Map<String, Value> = serde_json::from_str(FULL).unwrap();
    match value {
        Some(value) => all.insert(field.to_owned(), value),
        None => all.remove(field),
    };
    serde_json::to_string(&all).unwrap()
}

#[test]
fn a_bad_manifest_is_refused() {
    use serde_json::json;
    let key = |more: Value| {
        let mut field = json!({"key": "a", "type": "string", "label": "A"});
        for (name, value) in more.as_object().unwrap() {
            field[name] = value.clone();
        }
        field
    };
    let table: Vec<(&str, Option<Value>, &str)> = vec![
        ("entrypoint", Some(json!("../x")), "entrypoint"),
        ("entrypoint", Some(json!("/x")), "entrypoint"),
        ("entrypoint", Some(json!("a\\b")), "entrypoint"),
        ("entrypoint", Some(json!("a\0b")), "entrypoint"),
        ("entrypoint", Some(json!("C:x")), "entrypoint"),
        (
            "entrypoint",
            Some(json!({"windows": "../x", "other": "x"})),
            "entrypoint",
        ),
        (
            "entrypoint",
            Some(json!({"windows": "x", "other": "../x"})),
            "entrypoint",
        ),
        ("entrypoint", None, "entrypoint"),
        ("name", None, "name"),
        ("name", Some(json!(" ")), "name"),
        ("id", Some(json!("community.other")), "id"),
        ("id", Some(json!("../torbox")), "id"),
        ("manifest", Some(json!(2)), "manifest"),
        ("modes", Some(json!([])), "modes"),
        ("modes", Some(json!(["other"])), "modes"),
        ("max_inflight", Some(json!(0)), "max_inflight"),
        ("matchers", None, "matchers"),
        (
            "matchers",
            Some(json!({"domains": ["https://example.com"]})),
            "matchers.domains",
        ),
        (
            "matchers",
            Some(json!({"extensions": [".torrent"]})),
            "matchers.extensions",
        ),
        (
            "matchers",
            Some(json!({"schemes": [""]})),
            "matchers.schemes",
        ),
        (
            "settings_schema",
            Some(json!([key(json!({})), key(json!({}))])),
            "settings_schema[1].key",
        ),
        (
            "settings_schema",
            Some(json!([key(json!({"type": "secret", "default": "x"}))])),
            "settings_schema[0].default",
        ),
        (
            "settings_schema",
            Some(json!([key(json!({"type": "int", "max": 3, "default": 4}))])),
            "settings_schema[0].default",
        ),
        (
            "settings_schema",
            Some(json!([key(json!({"type": "int", "min": 4, "max": 3}))])),
            "settings_schema[0].min",
        ),
        (
            "settings_schema",
            Some(json!([key(json!({"type": "select"}))])),
            "settings_schema[0].options",
        ),
        (
            "settings_schema",
            Some(json!([{"key": "a"}])),
            "settings_schema[0]",
        ),
    ];
    for (field, value, named) in table {
        let said = format!("{field}: {value:?}");
        let error = validate_manifest(&with(field, value), "community.torbox").expect_err(&said);
        assert_eq!(error.field, named, "{said}");
        assert!(error.to_string().contains(named), "{said}");
    }
}

#[test]
fn what_is_no_manifest_is_refused() {
    for text in ["", "[]", "{", "null"] {
        assert_eq!(validate_manifest(text, "my.site").unwrap_err().field, "");
    }
    let long = format!("{FULL}{}", " ".repeat(LONGEST));
    assert!(validate_manifest(&long, "community.torbox").is_err());
}

#[test]
fn the_guides_manifests_are_valid() {
    let guide = include_str!("../../../../docs/connectors.md");
    let manifests: Vec<&str> = guide
        .split("```json\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next())
        .collect();
    let folders = ["my.site", "community.torbox"];
    assert_eq!(manifests.len(), folders.len());
    for (text, folder) in manifests.iter().zip(folders) {
        validate_manifest(text, folder).unwrap();
    }
}

#[test]
fn the_readmes_prompt_says_what_edm_reads() {
    let readme = include_str!("../../../../README.md");
    let prompt = readme.split("````").nth(1).unwrap();
    let manifest = prompt
        .lines()
        .find(|l| l.starts_with("{ \"name\""))
        .unwrap();
    validate_manifest(manifest, "my.site").unwrap();

    // The first object of each line; the words after it are for the reader.
    let answers = prompt.lines().filter_map(|l| l.strip_prefix("  {"));
    let read = answers.filter(|l| !l.starts_with("\"url\"")).map(|l| {
        let text = format!("{{{l}");
        let mut all = serde_json::Deserializer::from_str(&text).into_iter::<Value>();
        let answer = all.next().unwrap().unwrap();
        read_short(answer.to_string().as_bytes()).unwrap()
    });
    assert_eq!(read.count(), 4);
}
