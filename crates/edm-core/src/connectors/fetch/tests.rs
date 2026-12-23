// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use crate::download::tests::options_in;

fn target(url: &str, headers: &[(&str, &str)]) -> Target {
    let headers = headers.iter().map(|(n, v)| ((*n).into(), (*v).into()));
    Target {
        url: url.into(),
        filename: Some("film.mp4".into()),
        headers: Hidden(headers.collect()),
        audio_track_url: Some("https://cdn.example/sound".into()),
        size: None,
    }
}

#[test]
fn a_targets_headers_go_to_its_own_server() {
    let options = options_in(std::path::Path::new("a"));
    let headers = [
        ("referer", "https://a.example/"),
        ("Cookie", "k=v"),
        ("X-Key", "1"),
    ];
    let (url, got) = instead(target("https://cdn.example/film", &headers), &options);
    assert_eq!(url, "https://cdn.example/film");
    assert_eq!(got.referrer.as_deref(), Some("https://a.example/"));
    assert_eq!(got.sound.as_deref(), Some("https://cdn.example/sound"));
    assert_eq!(got.save_name.as_deref(), Some("film.mp4"));
    let sent = got.sign_in.unwrap();
    assert_eq!(sent.for_url(&url), Some("k=v"));
    assert_eq!(
        sent.headers_for(&url),
        [("X-Key".to_owned(), "1".to_owned())]
    );
    assert_eq!(sent.for_url("https://a.example/"), None);
}

#[test]
fn the_rows_cookies_stay_with_its_server_and_its_name_stays() {
    let mut options = options_in(std::path::Path::new("a"));
    options.save_name = Some("mine.mp4".into());
    options.sign_in = SignIn::new("https://a.example/watch", "row=1");
    let (_, away) = instead(target("https://cdn.example/film", &[]), &options);
    assert!(away.sign_in.is_none(), "sent to another server");
    assert_eq!(away.save_name.as_deref(), Some("mine.mp4"));
    let (url, same) = instead(target("https://a.example/film", &[]), &options);
    assert_eq!(same.sign_in.unwrap().for_url(&url), Some("row=1"));
}
