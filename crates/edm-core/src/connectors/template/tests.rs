// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::super::rpc::{Hello, Network, Resolve, Resolved, PROTOCOL};
use super::super::{found, Chosen, Connectors, Trouble};
use super::*;

#[tokio::test]
async fn a_new_one_answers_a_link() {
    let home = tempfile::tempdir().unwrap();
    let typed = "https://www.Example.org/some/page";
    let folder = begin(" My \"site\" ", typed, home.path()).unwrap();
    assert_eq!(folder, home.path().join("connectors/my.my-site"));
    let program = fs::read_to_string(folder.join("connector.py")).unwrap();
    assert!(program.starts_with("import "), "{program}");

    let mut all = found(&[], &home.path().join(CONNECTORS));
    assert_eq!(all.len(), 1);
    let found = all.remove(0);
    assert_eq!(found.id, "my.my-site");
    assert_eq!(found.manifest.as_ref().unwrap().name, "My \"site\"");

    let hello = Hello {
        protocol: PROTOCOL,
        edm: "0".into(),
        locale: "en".into(),
        data_dir: String::new(),
        network: Network::default(),
    };
    let said = tokio::sync::mpsc::unbounded_channel().0;
    let connectors = Connectors::new(home.path().to_owned(), hello, said);
    connectors.set(vec![Chosen {
        found,
        enabled: true,
        cookies: false,
        settings: Vec::new(),
        place: None,
    }]);
    let url = "https://example.org/files/42/";
    assert_eq!(connectors.route(url).as_deref(), Some("my.my-site"));
    let link = Resolve {
        url: url.into(),
        settings: Default::default(),
        quality: None,
        cookies: None,
        page: false,
    };
    let say = tokio::sync::mpsc::unbounded_channel().0;
    let answer = match connectors.call("my.my-site", link, say).await {
        Err(Trouble::Needs(_)) => return, // There is no Python here.
        answer => answer.unwrap(),
    };
    let Resolved::Targets(targets) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(targets[0].url, "https://files.example.org/42.zip");
}

#[test]
fn a_second_of_the_name_is_apart() {
    let home = tempfile::tempdir().unwrap();
    let own = home.path().join(CONNECTORS);
    let begin = |name: &str| begin(name, "example.com", home.path()).unwrap();
    assert_eq!(begin("My site"), own.join("my.my-site"));
    fs::write(own.join("my.my-site/connector.py"), "mine").unwrap();
    assert_eq!(begin("My site"), own.join("my.my-site-2"));
    assert_eq!(begin("my SITE!"), own.join("my.my-site-3"));
    let kept = fs::read_to_string(own.join("my.my-site/connector.py")).unwrap();
    assert_eq!(kept, "mine");

    assert_eq!(begin("私のサイト"), own.join("my.connector"));
    assert_eq!(
        begin(&"a".repeat(200)),
        own.join(format!("my.{}", "a".repeat(48)))
    );
    assert_eq!(
        found(&[], &own)
            .iter()
            .filter(|f| f.manifest.is_err())
            .count(),
        0
    );
}

#[test]
fn what_is_no_site_is_refused() {
    let home = tempfile::tempdir().unwrap();
    for (name, site) in [
        ("", "example.com"),
        ("A", ""),
        ("A", "two words"),
        ("A", "a\"+b+\".com"),
        ("A", "[::1]"),
    ] {
        assert!(begin(name, site, home.path()).is_err(), "{name:?} {site:?}");
    }
    assert!(!home.path().join(CONNECTORS).exists());
}
