// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use crate::connectors::rpc::{Fault, FAILED};

fn said(code: i64, message: &str) -> Error {
    let message = message.to_owned();
    as_error(&Trouble::Said(Fault { code, message }), "Video pages")
}

#[test]
fn what_went_wrong_in_the_connector_keeps_its_kind() {
    let refused = Error::Refused {
        status: 403,
        url: "https://e.com/a for b".into(),
        body: "no — really".into(),
        retry_after: None,
    };
    let words = refused.to_string();
    let back = said(FAILED, &words);
    assert_eq!(back.to_string(), words);
    assert!(matches!(back, Error::Refused { status: 403, .. }));
    let dropped = said(TRY_LATER, "network: it broke off");
    assert_eq!(dropped.to_string(), "network: it broke off");
    assert!(crate::retry::transient(&dropped));
    let private = said(FAILED, "This video is private");
    assert_eq!(private.to_string(), "This video is private");
    assert!(!crate::retry::transient(&private));
}

#[test]
fn a_quality_is_worded_as_it_is_read_back() {
    let word = worded(Quality::UpTo(720), None, Some(60), Some(298), None);
    assert_eq!(Quality::named(&word), Quality::UpTo(720));
    assert_eq!(Quality::container_of(&word), None);
    assert_eq!(Quality::frame_rate_of(&word), Some(60));
    assert_eq!(Quality::format_of(&word), Some(298));
    let word = worded(Quality::Audio, Some("m4a"), None, Some(140), None);
    assert_eq!(Quality::named(&word), Quality::Audio);
    assert_eq!(Quality::container_of(&word).as_deref(), Some("m4a"));
    assert_eq!(Quality::frame_rate_of(&word), None);
    assert_eq!(Quality::format_of(&word), Some(140));
    let caption = ("pt-BR".to_owned(), true);
    let word = worded(Quality::Best, Some("ttml"), None, None, Some(&caption));
    assert_eq!(Quality::caption_of(&word), Some(caption));
}

#[tokio::test]
async fn off_says_so_in_words() {
    use crate::connectors::rpc::{Hello, Network, PROTOCOL};
    use crate::connectors::{found, manifest::WITH_EDM, Chosen, Connectors};
    let home = tempfile::tempdir().unwrap();
    let hello = Hello {
        protocol: PROTOCOL,
        edm: "0".into(),
        locale: "en".into(),
        data_dir: String::new(),
        network: Network::default(),
    };
    let statuses = tokio::sync::mpsc::unbounded_channel().0;
    let all = std::sync::Arc::new(Connectors::new(home.path().into(), hello, statuses));
    let chosen = |found| Chosen {
        found,
        enabled: false,
        cookies: true,
        settings: Vec::new(),
        place: None,
    };
    let shipped = found(WITH_EDM, &home.path().join("connectors"));
    all.set(shipped.into_iter().map(chosen).collect());
    all.put_in_force();
    let url = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";
    let read = read(None, url, Quality::Best, None, false, None, home.path()).await;
    let why = read.unwrap_err();
    assert!(!crate::retry::transient(&why));
    assert_eq!(why.to_string(), "Video pages is switched off");
}
