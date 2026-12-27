// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::super::manifest::validate_manifest;
use super::super::rpc::{Hidden, Network, PROTOCOL};
use super::*;

/// Connectors in `home`, of which the one is a program that is not there.
fn with(home: &std::path::Path, enabled: bool) -> Connectors {
    let text = r#"{"name":"A","entrypoint":"gone","matchers":{"domains":["a.example"]}}"#;
    let hello = Hello {
        protocol: PROTOCOL,
        edm: "0".into(),
        locale: "en".into(),
        data_dir: String::new(),
        network: Network::default(),
    };
    let all = Connectors::new(home.to_owned(), hello);
    all.set(vec![chosen(text, home, enabled)]);
    all
}

fn chosen(text: &str, home: &std::path::Path, enabled: bool) -> Chosen {
    Chosen {
        found: Found {
            id: "my.a".into(),
            folder: Some(home.join("connectors/my.a")),
            manifest: Ok(validate_manifest(text, "my.a").unwrap()),
        },
        enabled,
        cookies: false,
        finished: false,
        settings: Vec::new(),
        place: None,
    }
}

fn link() -> Resolve {
    Resolve {
        url: "http://a.example/1".into(),
        settings: Default::default(),
        quality: None,
        cookies: None,
        page: false,
    }
}

async fn fails(all: &Connectors) -> Trouble {
    let said = mpsc::unbounded_channel().0;
    all.call("my.a", link(), said).await.unwrap_err()
}

#[tokio::test(start_paused = true)]
async fn three_ends_in_a_minute_is_broken() {
    let home = tempfile::tempdir().unwrap();
    let all = with(home.path(), true);
    for _ in 0..2 {
        assert!(matches!(fails(&all).await, Trouble::NotStarted(_)));
    }
    tokio::time::advance(WITHIN).await;
    fails(&all).await;
    fails(&all).await;
    assert_eq!(
        all.standing("my.a"),
        Standing::Active,
        "never three in a minute"
    );
    fails(&all).await;
    assert_eq!(all.standing("my.a"), Standing::Broken);
    tokio::time::advance(WITHIN * 2).await;
    assert_eq!(fails(&all).await, Trouble::NotOn(Standing::Broken));
    all.try_again("my.a");
    assert_eq!(all.standing("my.a"), Standing::Active);
}

#[tokio::test]
async fn one_switched_off_is_never_asked() {
    let home = tempfile::tempdir().unwrap();
    let all = with(home.path(), false);
    assert_eq!(all.route("http://a.example/1"), None);
    assert_eq!(fails(&all).await, Trouble::NotOn(Standing::Disabled));
    assert!(!home.path().join("connector-data").exists());
    assert_eq!(all.standing("my.other"), Standing::Missing);

    let on = with(home.path(), true);
    assert_eq!(on.route("http://a.example/1").as_deref(), Some("my.a"));
}

#[tokio::test]
async fn cookies_go_only_where_they_are_asked_for_and_allowed() {
    let home = tempfile::tempdir().unwrap();
    let all = with(home.path(), true);
    let before = all.slots().get("my.a").unwrap().chosen.clone();
    for (wants, allowed) in [(false, true), (true, false), (true, true)] {
        let mut chosen = before.clone();
        chosen.cookies = allowed;
        if wants {
            chosen.found.manifest.as_mut().unwrap().wants = vec!["cookies".into()];
        }
        all.set(vec![chosen]);
        let mut ask = link();
        ask.cookies = Some(Hidden("a=b".to_owned()));
        all.way("my.a", Fill::Resolve(&mut ask)).unwrap();
        assert_eq!(ask.cookies.is_some(), wants && allowed);
    }
}
