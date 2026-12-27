// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use serde_json::{json, Value};

fn answer(id: &str, json: Value) -> Result<Resolved, String> {
    answer_to("https://example.com/item/7", id, json)
}

fn answer_to(link: &str, id: &str, json: Value) -> Result<Resolved, String> {
    checked(id, link, serde_json::from_value(json).unwrap()).map_err(|e| e.words("My site"))
}

#[test]
fn a_public_link_does_not_lead_into_the_home_network() {
    let of = |link: &str, target: Value| answer_to(link, "my.site", json!({ "targets": [target] }));
    let public = "https://example.com/item/7";
    for inside in [
        "http://192.168.1.1/f",
        "http://localhost/f",
        "ftp://[::1]/f",
    ] {
        assert!(of(public, json!({ "url": inside })).is_err(), "{inside}");
        let sound = json!({"url": "https://cdn.example/f", "audio_track_url": inside});
        assert!(of(public, sound).is_err(), "{inside}");
        for link in ["http://192.168.1.9/item", "magnet:?xt=urn:btih:1"] {
            assert!(
                of(link, json!({ "url": inside })).is_ok(),
                "{link} {inside}"
            );
        }
    }
}

fn target(json: Value) -> Result<Target, String> {
    match answer("my.site", json!({ "targets": [json] }))? {
        Resolved::Targets(mut all) => Ok(all.remove(0)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_file_address_is_refused() {
    for url in ["http://a/1", "https://a/1", "ftp://a/1", "HTTPS://a/1"] {
        assert_eq!(target(json!({ "url": url })).unwrap().url, url);
    }
    let words = "My site wrote a line EDM does not understand: \
                 an address that is not http, https or ftp";
    for url in [
        "file:///etc/passwd",
        "FILE:///etc/passwd",
        " file:///etc/passwd",
        "magnet:?xt=1",
        "data:text/plain,a",
        "/etc/passwd",
        "",
    ] {
        assert_eq!(target(json!({ "url": url })).unwrap_err(), words, "{url}");
        let sound = json!({"url": "http://a/1", "audio_track_url": url});
        assert_eq!(target(sound).unwrap_err(), words, "{url}");
    }
}

#[test]
fn a_name_cannot_leave_its_folder() {
    let name = |name: &str| {
        let one = json!({"url": "http://a/1", "filename": name});
        target(one).unwrap().filename
    };
    assert_eq!(name("a film.mkv").as_deref(), Some("a film.mkv"));
    assert_eq!(name("../../.ssh/config").as_deref(), Some("config"));
    assert_eq!(name("C:\\Windows\\a.dll").as_deref(), Some("a.dll"));
    assert_eq!(name(".."), None);
    assert_eq!(name("a/"), None);
}

#[test]
fn a_header_cannot_bring_another() {
    let with = |headers: Value| target(json!({"url": "http://a/1", "headers": headers}));
    assert!(with(json!({"Referer": "http://a/"})).is_ok());
    assert!(with(json!({"Referer": "a\r\nCookie: b"})).is_err());
    assert!(with(json!({"A: b\nCookie": "c"})).is_err());
}

#[test]
fn how_much_and_from_whom() {
    let of = |n: usize| json!({"targets": vec![json!({"url": "http://a/1"}); n]});
    assert!(answer("my.site", of(5_000)).is_ok());
    assert!(answer("my.site", of(5_001)).is_err());
    assert!(answer("my.site", of(0)).is_err());
    assert!(answer("my.site", json!({"choices": []})).is_err());
    assert!(answer(
        "my.site",
        json!({"choices": [{"id": "1", "label": "Small"}]})
    )
    .is_ok());
    assert!(answer("edm.video", json!({"reading": "{}"})).is_ok());
    assert!(answer("my.site", json!({"reading": "{}"})).is_err());
    let card = json!({"card": {"title": "A", "site": "b", "thumbnail": "file:///etc/hosts"}});
    let Ok(Resolved::Card(checked)) = answer("edm.video", card.clone()) else {
        panic!("not a card");
    };
    assert_eq!(checked.thumbnail, None);
    assert!(answer("my.site", card).is_err());
}
