// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use serde_json::json;

fn file(url: &str) -> Candidate<'_> {
    Candidate {
        url,
        ..Default::default()
    }
}

#[test]
fn every_request_carries_the_version_and_reads_back() {
    for request in [
        Request::Hello(Default::default()),
        Request::Settings,
        Request::Start(Start {
            id: "b7".into(),
            url: "https://e.com/f.zip".into(),
            referrer: "https://e.com/".into(),
            caught: true,
            cookies: "session=1; theme=dark".into(),
            ..Start::default()
        }),
        Request::Start(Start {
            id: "m1".into(),
            url: "https://e.com/f.zip".into(),
            ..Default::default()
        }),
    ] {
        let frame = request.to_frame();
        assert_eq!(frame["protocolVersion"], request.needs());
        assert_eq!(Request::from_frame(&frame), Ok(request));
    }
}

#[test]
fn the_wire_names_are_the_ones_the_host_has_always_used() {
    // An extension and a host of different builds meet in the field; the
    // strings are the contract, not the Rust names.
    assert_eq!(
        Request::Hello(Default::default()).to_frame()["type"],
        kind::HELLO
    );
    assert_eq!(Request::Settings.to_frame()["type"], kind::SETTINGS);
    let start = Request::Start(Start::default()).to_frame();
    assert_eq!(start["type"], kind::START);
    assert_eq!(
        Reply::Started {
            id: "a".into(),
            shown: false,
            notice: None,
        }
        .to_frame()["type"],
        kind::STARTED
    );
    let failed = Reply::failed("a", "no").to_frame();
    assert_eq!(failed["type"], kind::FAILED);
    assert_eq!(failed["failure"]["message"], "no");
    let hello = Reply::Hello(Hello {
        engine_version: "1.2".into(),
        protocol: None,
        rules: None,
        renews: false,
        features: Vec::new(),
        ..Hello::default()
    })
    .to_frame();
    assert_eq!(hello["engineVersion"], "1.2");
    assert!(hello.get("renews").is_none(), "said only when true");
    assert!(
        hello.get("features").is_none(),
        "said only when there are some"
    );
}

/// An app that takes renewals says so; an older one, saying nothing, does not, and the
/// extension sends it none (it would add each as another download).
#[test]
fn a_hello_says_whether_the_app_takes_renewed_addresses() {
    let old: Hello =
        serde_json::from_str(r#"{ "engineVersion": "0.8.7", "protocol": 2 }"#).unwrap();
    assert!(!old.renews);
    let new: Hello =
        serde_json::from_str(r#"{ "engineVersion": "0.8.8", "protocol": 2, "renews": true }"#)
            .unwrap();
    assert!(new.renews);
    let start = Start {
        id: "r".into(),
        url: "https://cdn.example/v.mp4?sig=new".into(),
        renews: true,
        ..Start::default()
    };
    let frame = crate::Request::Start(start.clone()).to_frame();
    assert_eq!(frame["renews"], true);
    let plain = crate::Request::Start(Start {
        renews: false,
        ..start
    })
    .to_frame();
    assert!(plain.get("renews").is_none());
}

#[test]
fn a_frame_of_another_version_is_not_read() {
    let frame = json!({ "protocolVersion": 3, "type": "engine.hello" });
    assert_eq!(
        Request::from_frame(&frame),
        Err(Unreadable::Version(Some(3)))
    );
    let frame = json!({ "protocolVersion": 0, "type": "engine.hello" });
    assert_eq!(
        Request::from_frame(&frame),
        Err(Unreadable::Version(Some(0)))
    );
    let frame = json!({ "type": "engine.hello" });
    assert_eq!(Request::from_frame(&frame), Err(Unreadable::Version(None)));
}

#[test]
fn an_older_extensions_extra_keys_are_ignored_and_an_unknown_type_refused() {
    let frame = json!({
        "protocolVersion": 1, "type": "download.start", "id": "x",
        "url": "https://e.com/f", "filename": "f", "connections": 8, "via": "auto",
    });
    assert!(
        matches!(Request::from_frame(&frame), Ok(Request::Start(s)) if s.url == "https://e.com/f")
    );
    let Ok(Request::Start(older)) = Request::from_frame(&frame) else {
        unreachable!()
    };
    assert!(
        !older.caught,
        "an older extension's hand-off is not checked"
    );
    let pause = json!({ "protocolVersion": 1, "type": "download.pause", "id": "x" });
    assert!(matches!(
        Request::from_frame(&pause),
        Err(Unreadable::Shape(_))
    ));
}

#[test]
fn a_caught_download_goes_out_at_the_version_that_judges_pages() {
    // Version 1 hosts answer only version 1 frames, and ignore `mime`:
    // a download the browser holds is sent where one cannot take it.
    let caught = Request::Start(Start {
        id: "b1".into(),
        url: "https://e.com/f.zip".into(),
        caught: true,
        held: true,
        mime: "application/zip".into(),
        ..Start::default()
    });
    assert_eq!(caught.to_frame()["protocolVersion"], JUDGES_PAGES_SINCE);
    // A file asked for from a menu or the panel is checked too, but the
    // browser holds nothing: a version-1 host must still answer it.
    let chosen = Request::Start(Start {
        id: "m1".into(),
        url: "https://e.com/f.zip".into(),
        caught: true,
        ..Start::default()
    });
    assert_eq!(chosen.to_frame()["protocolVersion"], 1);
    // Everything an older host reads correctly still reaches it.
    for old in [
        Request::Hello(Default::default()),
        Request::Settings,
        Request::Show,
        Request::Start(Start {
            id: "m1".into(),
            url: "https://e.com/watch".into(),
            ..Start::default()
        }),
    ] {
        assert_eq!(old.to_frame()["protocolVersion"], 1);
    }
    // Both versions are read here, and replies go out at 1, which an
    // older extension reads.
    for v in [1, 2] {
        let frame = json!({ "protocolVersion": v, "type": "engine.hello" });
        assert_eq!(
            Request::from_frame(&frame),
            Ok(Request::Hello(Default::default()))
        );
    }
    let hello = Reply::Hello(Hello {
        protocol: Some(PROTOCOL_VERSION),
        ..Hello::default()
    })
    .to_frame();
    assert_eq!(hello["protocolVersion"], 1);
    assert_eq!(hello["protocol"], PROTOCOL_VERSION);
}

#[test]
fn an_app_that_does_not_say_its_protocol_does_not_judge_pages() {
    let old = json!({ "protocolVersion": 1, "type": "engine.hello", "engineVersion": "2.0.0" });
    let Ok(Reply::Hello(hello)) = Reply::from_frame(&old) else {
        panic!("not read")
    };
    assert_eq!(hello.protocol(), 1);
    assert!(!hello.judges_pages());
    let new = json!({ "protocolVersion": 1, "type": "engine.hello", "protocol": 2 });
    let Ok(Reply::Hello(hello)) = Reply::from_frame(&new) else {
        panic!("not read")
    };
    assert!(hello.judges_pages());
}

#[test]
fn a_hello_from_an_older_host_with_a_field_no_longer_read_is_still_read() {
    let frame = json!({ "protocolVersion": 1, "type": "engine.hello", "engineVersion": "0.1", "old": true });
    let Ok(Reply::Hello(hello)) = Reply::from_frame(&frame) else {
        panic!("not read")
    };
    assert_eq!(hello.engine_version, "0.1");
}

/// Rules of a later format (an `exclude` of another type) leave the rest of the hello read:
/// the rules are none, and the app is still there.
#[test]
fn a_hello_whose_rules_cannot_be_read_is_still_read_without_them() {
    let frame = json!({
        "protocolVersion": 1,
        "type": "engine.hello",
        "engineVersion": "0.11",
        "renews": true,
        "rules": { "format": 3, "exclude": "every advert, said another way" }
    });
    let Ok(Reply::Hello(hello)) = Reply::from_frame(&frame) else {
        panic!("the hello was dropped with its rules")
    };
    assert_eq!(hello.engine_version, "0.11");
    assert!(hello.renews);
    assert!(hello.rules.is_none());
    // Rules it can read are still read.
    let readable = json!({
        "protocolVersion": 1,
        "type": "engine.hello",
        "engineVersion": "0.11",
        "rules": serde_json::to_value(Rules::default()).unwrap()
    });
    let Ok(Reply::Hello(hello)) = Reply::from_frame(&readable) else {
        panic!("not read")
    };
    assert!(hello.rules.is_some());
}

#[test]
fn the_rules_cross_as_written_and_read_from_either_spelling() {
    let reply = Reply::Settings(SettingsReply {
        rules: CatchRules {
            enabled: false,
            extensions: vec!["zip".into()],
            defaults_version: 1,
            min_size_kb: 5,
            skip_hosts: vec!["e.com".into()],
            keep_key: "ctrl".into(),
            take_key: String::new(),
            once_hosts: Vec::new(),
            video_panel: false,
            sign_in_everywhere: true,
            off_browsers: vec!["Brave".into()],
            hidden_menus: vec!["edm-media".into()],
            link_schemes: Some(vec!["magnet".into()]),
            link_extensions: Some(Vec::new()),
            panel_off_hosts: vec!["youtube.com".into()],
        },
    });
    let frame = reply.to_frame();
    assert_eq!(frame["catch"]["videoPanel"], false);
    assert_eq!(frame["catch"]["linkSchemes"], json!(["magnet"]));
    assert_eq!(frame["catch"]["linkExtensions"], json!([]));
    assert_eq!(frame["catch"]["panelOffHosts"], json!(["youtube.com"]));
    assert_eq!(frame["catch"]["signInEverywhere"], true);
    assert_eq!(frame["catch"]["minSizeKb"], 5);
    assert_eq!(frame["catch"]["keepKey"], "ctrl");
    assert_eq!(frame["catch"]["takeKey"], "");
    assert_eq!(frame["catch"]["skipHosts"][0], "e.com");
    assert_eq!(Reply::from_frame(&frame), Ok(reply));

    // A hand-edited settings file may well use the file's own spelling.
    let typed: CatchRules =
        serde_json::from_value(json!({ "min_size_kb": 3, "skip_hosts": ["a.b"] })).unwrap();
    assert_eq!(typed.min_size_kb, 3);
    assert_eq!(typed.skip_hosts, vec!["a.b".to_string()]);
    assert!(typed.enabled, "a missing field takes its default");
    assert!(
        typed.video_panel,
        "rules from an older EDM keep the panel showing"
    );
    assert!(
        !typed.sign_in_everywhere,
        "a sign-in goes only where chosen"
    );
    assert!(typed.extensions.is_empty(), "no list chosen is every type");
}

/// An app from before the connectors names none of what they take, and that is not "nothing".
#[test]
fn an_old_reply_still_reads() {
    let mut frame = Reply::Settings(SettingsReply::default()).to_frame();
    assert_eq!(frame["catch"].get("linkSchemes"), None);
    assert_eq!(frame["catch"].get("linkExtensions"), None);
    frame["catch"]["minSizeKb"] = json!(7);
    let Ok(Reply::Settings(SettingsReply { rules })) = Reply::from_frame(&frame) else {
        panic!("not read")
    };
    assert_eq!(rules.min_size_kb, 7);
    assert_eq!((rules.link_schemes, rules.link_extensions), (None, None));
}

/// An extension from before them reads the rest: `Old` is what it knows of the rules.
#[test]
fn an_old_extension_still_reads_it() {
    #[derive(serde::Deserialize)]
    #[serde(default, rename_all = "camelCase")]
    #[derive(Default)]
    struct Old {
        enabled: bool,
        #[serde(alias = "skip_hosts")]
        skip_hosts: Vec<String>,
    }
    let rules = CatchRules {
        skip_hosts: vec!["e.com".into()],
        link_schemes: Some(vec!["magnet".into()]),
        link_extensions: Some(vec!["torrent".into()]),
        ..CatchRules::default()
    };
    let frame = Reply::Settings(SettingsReply { rules }).to_frame();
    assert!(frame["protocolVersion"].as_u64().unwrap() <= 2);
    let old: Old = serde_json::from_value(frame["catch"].clone()).unwrap();
    assert!(old.enabled);
    assert_eq!(old.skip_hosts, ["e.com"]);
}

#[test]
fn a_chosen_list_of_types_catches_files_not_pages() {
    let rules = CatchRules {
        extensions: DEFAULT_EXTENSIONS.iter().map(|s| s.to_string()).collect(),
        ..CatchRules::default()
    };
    for caught in [
        "https://e.com/setup.exe",
        "https://e.com/a/b/archive.ZIP?token=1",
        "https://e.com/film.mkv#t=3",
        "https://e.com/book.pdf",
        "https://e.com/linux.iso",
        "https://e.com/x.torrent",
    ] {
        assert_eq!(rules.catches(&file(caught)), Ok(()), "{caught}");
    }
    for left in [
        "https://e.com/",
        "https://e.com/page.html",
        "https://e.com/notes.txt",
        "https://e.com/data.json",
        "https://e.com/download?id=5",
    ] {
        assert_eq!(
            rules.catches(&file(left)),
            Err(Left::NotAFileType),
            "{left}"
        );
    }
}

#[test]
fn the_browsers_name_and_the_servers_type_count_as_well_as_the_url() {
    let rules = CatchRules::default();
    let named = Candidate {
        url: "https://e.com/download?id=5",
        filename: "/Users/x/Downloads/report.pdf",
        ..Default::default()
    };
    assert_eq!(rules.catches(&named), Ok(()));
    let typed = Candidate {
        url: "https://e.com/download?id=5",
        mime: "application/zip; charset=binary",
        ..Default::default()
    };
    assert_eq!(rules.catches(&typed), Ok(()));
    let windows = Candidate {
        url: "https://e.com/get",
        filename: "C:\\Users\\x\\Downloads\\tool.msi",
        ..Default::default()
    };
    assert_eq!(rules.catches(&windows), Ok(()));
}

#[test]
fn a_list_written_by_hand_is_read_generously() {
    let rules = CatchRules {
        extensions: vec![".BIN".into(), " Zip ".into(), String::new()],
        ..Default::default()
    };
    assert_eq!(rules.catches(&file("https://e.com/f.bin")), Ok(()));
    assert_eq!(rules.catches(&file("https://e.com/f.zip")), Ok(()));
    assert_eq!(
        rules.catches(&file("https://e.com/f.exe")),
        Err(Left::NotAFileType)
    );
}

/// Each browser is named as Options lists it, from the brands a Chromium
/// browser gives (with the generic ones beside), and one left unticked is
/// taken from no more.
#[test]
fn a_browser_is_named_from_its_brands_and_one_unticked_is_not_taken_from() {
    let brands = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        browser_named(
            &brands(&["Not)A;Brand", "Microsoft Edge", "Chromium"]),
            false
        ),
        "Microsoft Edge"
    );
    assert_eq!(
        browser_named(&brands(&["Chromium", "Google Chrome"]), false),
        "Google Chrome"
    );
    assert_eq!(
        browser_named(&brands(&["Opera GX", "Chromium"]), false),
        "Opera"
    );
    assert_eq!(browser_named(&brands(&["Chromium"]), false), "Chromium");
    assert_eq!(browser_named(&[], true), "Firefox");
    let rules = CatchRules {
        off_browsers: vec!["google chrome".into()],
        ..Default::default()
    };
    assert!(!rules.takes_from("Google Chrome"));
    assert!(rules.takes_from("Microsoft Edge"));
    assert!(CatchRules::default().takes_from("Firefox"));
    // The menu items chosen off are not made; the rest are.
    let menus = CatchRules {
        hidden_menus: vec!["edm-all-links".into()],
        ..Default::default()
    };
    assert!(!menus.shows_menu("edm-all-links"));
    assert!(menus.shows_menu("edm-link"));
    assert!(MENU_ITEMS
        .iter()
        .all(|(id, _)| CatchRules::default().shows_menu(id)));
}

#[test]
fn an_empty_list_catches_every_type() {
    let rules = CatchRules {
        extensions: vec![],
        ..Default::default()
    };
    assert_eq!(rules.catches(&file("https://e.com/anything")), Ok(()));
}

#[test]
fn turned_off_catches_nothing() {
    let rules = CatchRules {
        enabled: false,
        ..Default::default()
    };
    assert_eq!(rules.catches(&file("https://e.com/f.zip")), Err(Left::Off));
}

#[test]
fn a_site_whose_links_work_once_is_known_by_its_host_or_the_page() {
    let rules = CatchRules {
        once_hosts: vec!["*.files.example".into(), "Once.example".into()],
        ..CatchRules::default()
    };
    assert!(rules.works_once("https://dl.files.example/a.zip", ""));
    assert!(rules.works_once("https://cdn.other/a.zip", "https://once.example/page"));
    assert!(!rules.works_once("https://notfiles.example/a.zip", ""));
    assert!(!CatchRules::default().works_once("https://once.example/a", ""));
    // An older settings file without the list still reads.
    let old: CatchRules = serde_json::from_value(serde_json::json!({ "enabled": true })).unwrap();
    assert!(old.once_hosts.is_empty());
}

#[test]
fn a_skipped_host_covers_its_subdomains_and_nothing_that_merely_ends_alike() {
    let rules = CatchRules {
        skip_hosts: vec!["Example.com".into(), "*.cdn.net".into()],
        ..Default::default()
    };
    let signed_in = format!(
        "https://user:{}@EXAMPLE.com:8443/f.zip",
        test_secrets::secret("password")
    );
    for left in [
        "https://example.com/f.zip",
        "https://dl.example.com/f.zip",
        signed_in.as_str(),
        "https://a.cdn.net/f.zip",
    ] {
        assert_eq!(rules.catches(&file(left)), Err(Left::SkippedHost), "{left}");
    }
    for caught in ["https://notexample.com/f.zip", "https://example.org/f.zip"] {
        assert_eq!(rules.catches(&file(caught)), Ok(()), "{caught}");
    }
    // An address saved whole, as one pasted in before Options cut it
    // down to its host.
    let pasted = CatchRules {
        skip_hosts: vec!["https://Ads.Example.com/path".into()],
        ..Default::default()
    };
    assert_eq!(
        pasted.catches(&file("https://ads.example.com/f.zip")),
        Err(Left::SkippedHost)
    );
}

#[test]
fn a_size_floor_leaves_small_files_but_not_unknown_ones() {
    let rules = CatchRules {
        min_size_kb: 100,
        ..Default::default()
    };
    let sized = |size| Candidate {
        url: "https://e.com/f.zip",
        size,
        ..Default::default()
    };
    assert_eq!(rules.catches(&sized(Some(99 * 1024))), Err(Left::TooSmall));
    assert_eq!(rules.catches(&sized(Some(100 * 1024))), Ok(()));
    assert_eq!(rules.catches(&sized(None)), Ok(()));
}

#[test]
fn hosts_are_read_out_of_every_shape_of_url() {
    assert_eq!(host_of("https://A.B.com/x"), "a.b.com");
    assert_eq!(host_of(concat!("http://u:", "p", "@h.com:80?x")), "h.com");
    assert_eq!(host_of("http://[::1]:8080/x"), "::1");
    assert_eq!(host_of("https://h.com./"), "h.com");
    assert_eq!(host_of("not a url"), "");
}

/* Chrome names an unpacked extension that carries a `key` by the key:
 * the first 32 hex digits of its SHA-256, each digit moved into a–p. The
 * host registration assumes that id, so a key replaced without the
 * constant would leave the unpacked extension talking to nothing. */
#[test]
fn the_manifest_key_yields_the_id_the_host_is_registered_for() {
    use sha2::{Digest, Sha256};

    let manifest: Value =
        serde_json::from_str(include_str!("../../../extension/manifest.json")).unwrap();
    let key = manifest["key"].as_str().expect("the manifest has no key");

    let mut bits = 0u32;
    let mut held = 0;
    let mut der = Vec::new();
    for c in key.bytes().filter(|c| *c != b'=') {
        let six = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            other => panic!("{} is not base64", other as char),
        };
        bits = (bits << 6) | six as u32;
        held += 6;
        if held >= 8 {
            held -= 8;
            der.push((bits >> held) as u8);
        }
    }

    let id: String = Sha256::digest(&der)[..16]
        .iter()
        .flat_map(|b| [b >> 4, b & 0xf])
        .map(|n| (b'a' + n) as char)
        .collect();
    assert_eq!(id, CHROME_EXTENSION_ID);
}

#[test]
fn a_site_on_the_skip_list_keeps_downloads_served_from_elsewhere_and_its_pages() {
    let rules = CatchRules {
        skip_hosts: vec!["github.com".into()],
        ..Default::default()
    };
    // Asked for on the site, redirected to its file host.
    let redirected = Candidate {
        url: "https://objects.githubusercontent.com/f.zip",
        asked_url: "https://github.com/o/r/releases/download/v1/f.zip",
        ..Default::default()
    };
    assert_eq!(rules.catches(&redirected), Err(Left::SkippedHost));
    // Started from one of the site's pages.
    let from_page = Candidate {
        url: "https://cdn.example/f.zip",
        referrer: "https://github.com/o/r/releases",
        ..Default::default()
    };
    assert_eq!(rules.catches(&from_page), Err(Left::SkippedHost));
    let elsewhere = Candidate {
        url: "https://cdn.example/f.zip",
        asked_url: "https://cdn.example/f.zip",
        referrer: "https://example.org/",
        ..Default::default()
    };
    assert_eq!(rules.catches(&elsewhere), Ok(()));
}

#[test]
fn taking_every_download_from_a_site_overrides_type_and_size_only() {
    let page = Candidate {
        url: "https://e.com/notes.txt",
        size: Some(10),
        ..Default::default()
    };
    let rules = CatchRules {
        min_size_kb: 100,
        ..Default::default()
    };
    assert!(rules.catches(&page).is_err());
    assert_eq!(rules.takes(&page, true), Ok(()));
    // The app's own master switch and skip list still stand.
    let off = CatchRules {
        enabled: false,
        ..Default::default()
    };
    assert_eq!(off.takes(&page, true), Err(Left::Off));
    let skipping = CatchRules {
        skip_hosts: vec!["e.com".into()],
        ..Default::default()
    };
    assert_eq!(skipping.takes(&page, true), Err(Left::SkippedHost));
}

#[test]
fn a_page_served_to_edm_for_a_file_served_to_the_browser_is_told_apart() {
    let html = "text/html; charset=utf-8";
    // The browser was getting a zip; EDM, without its cookies, a login page.
    assert!(page_instead_of_file(
        "application/zip",
        "https://e.com/get?id=1",
        html
    ));
    assert!(page_instead_of_file(
        "",
        "https://e.com/files/report.pdf",
        html
    ));
    assert!(page_instead_of_file(
        "application/octet-stream",
        "https://e.com/x",
        "application/xhtml+xml"
    ));
    // A page the browser was saving as a page, the same thing to EDM.
    assert!(!page_instead_of_file(
        "text/html",
        "https://e.com/f.zip",
        html
    ));
    // Nothing said and nothing in the name: no way to tell, so taken.
    assert!(!page_instead_of_file(
        "",
        "https://e.com/download?id=5",
        html
    ));
    assert!(!page_instead_of_file(
        "",
        "https://e.com/get.php?id=5",
        html
    ));
    // A file served as a file.
    assert!(!page_instead_of_file(
        "application/zip",
        "https://e.com/f.zip",
        "application/zip"
    ));
    assert!(!page_instead_of_file("", "https://e.com/f.zip", ""));
}

#[test]
fn a_hand_off_is_given_only_the_time_the_extension_still_waits() {
    // An older extension says nothing: the probe's own limit.
    assert_eq!(time_left(5_000, None), Some(PROBE_WITHIN_MS));
    // Plenty left: the probe's limit, no more.
    assert_eq!(time_left(0, Some(60_000)), Some(PROBE_WITHIN_MS));
    // Little left: what remains short of the margin.
    assert_eq!(time_left(10_000, Some(15_000)), Some(3_000));
    // Within the margin or past it: too late to take.
    assert_eq!(time_left(10_000, Some(10_000 + ANSWER_MARGIN_MS)), None);
    assert_eq!(time_left(30_000, Some(20_000)), None);
}

#[test]
fn a_hand_offs_type_and_deadline_cross_and_an_older_one_has_neither() {
    let start = Request::Start(Start {
        id: "b1".into(),
        url: "https://e.com/f".into(),
        mime: "application/zip".into(),
        deadline: Some(1_700_000_000_000),
        ..Start::default()
    });
    let frame = start.to_frame();
    assert_eq!(frame["mime"], "application/zip");
    assert_eq!(frame["deadline"], 1_700_000_000_000u64);
    assert_eq!(Request::from_frame(&frame), Ok(start));
    let older = json!({ "protocolVersion": 1, "type": "download.start", "id": "x", "url": "u" });
    let Ok(Request::Start(older)) = Request::from_frame(&older) else {
        panic!("not read")
    };
    assert_eq!((older.mime.as_str(), older.deadline), ("", None));
}

#[test]
fn a_dot_in_a_directory_or_a_hidden_file_is_not_a_type() {
    assert_eq!(extension_of("archive.tar.gz"), Some("gz".into()));
    assert_eq!(extension_of(".bashrc"), None);
    assert_eq!(extension_of("v1.0"), Some("0".into()));
    assert_eq!(extension_of("noext"), None);
    assert_eq!(extension_of("weird.a-b"), None);
    assert_eq!(
        CatchRules {
            extensions: DEFAULT_EXTENSIONS.iter().map(|s| s.to_string()).collect(),
            ..CatchRules::default()
        }
        .catches(&file("https://e.com/v1.2/download")),
        Err(Left::NotAFileType)
    );
}

#[test]
fn out_of_the_box_every_type_is_caught() {
    let rules = CatchRules::default();
    for any in [
        "https://e.com/notes.txt",
        "https://e.com/a.zip",
        "https://e.com/data.json",
        "https://e.com/download?id=5",
        "https://e.com/page.html",
        "https://e.com/odd.xyz123",
    ] {
        assert_eq!(rules.catches(&file(any)), Ok(()), "{any}");
    }
}

#[test]
fn an_unchosen_list_from_an_earlier_edition_becomes_every_type_and_a_chosen_one_stays() {
    let old = |extensions: Vec<String>, defaults_version| CatchRules {
        extensions,
        defaults_version,
        ..CatchRules::default()
    };
    let defaults = || {
        DEFAULT_EXTENSIONS
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
    };
    // Still the old defaults, from either edition.
    for version in [0, 1] {
        let mut rules = old(defaults(), version);
        rules.bring_up_to_date();
        assert!(rules.extensions.is_empty(), "version {version}");
        assert_eq!(rules.defaults_version, CATCH_DEFAULTS_VERSION);
    }
    // One the person changed keeps their choice, and a version-0 list still
    // gains the types added since.
    let mut mine = old(defaults(), 1);
    mine.extensions.retain(|e| e != "zip");
    mine.bring_up_to_date();
    assert!(!mine.extensions.is_empty() && !mine.extensions.contains(&"zip".to_string()));
    let mut short = old(vec!["zip".into(), "pdf".into()], 1);
    short.bring_up_to_date();
    assert_eq!(short.extensions, ["zip", "pdf"]);
    // Brought up once.
    let mut again = old(vec!["zip".into()], CATCH_DEFAULTS_VERSION);
    again.bring_up_to_date();
    assert_eq!(again.extensions, ["zip"]);
}

#[test]
fn a_start_carries_the_part_of_a_video_and_an_older_one_has_none() {
    let start = Start {
        id: "p".into(),
        url: "https://e.com/v".into(),
        from: "1:30".into(),
        to: "90".into(),
        ..Start::default()
    };
    let text = serde_json::to_string(&start).unwrap();
    let back: Start = serde_json::from_str(&text).unwrap();
    assert_eq!((back.from.as_str(), back.to.as_str()), ("1:30", "90"));
    let plain = serde_json::to_string(&Start::default()).unwrap();
    assert!(
        !plain.contains("from") && !plain.contains("\"to\""),
        "{plain}"
    );
    let old: Start = serde_json::from_str(r#"{"id":"x","url":"https://e.com/v"}"#).unwrap();
    assert!(old.from.is_empty() && old.to.is_empty());
}

/// What the extension's log says of a frame it could not read: the version
/// it came with, or that it had none, or why its shape did not read.
#[test]
fn an_unreadable_frame_is_said_in_words() {
    let future = Request::from_frame(&json!({"protocolVersion": 99, "type": "hello"})).unwrap_err();
    assert_eq!(future, Unreadable::Version(Some(99)));
    assert!(
        future.to_string().contains("protocol version 99"),
        "{future}"
    );
    let none = Reply::from_frame(&json!({"type": "hello"})).unwrap_err();
    assert_eq!(none.to_string(), "a frame with no protocol version");
    let odd = Request::from_frame(&json!({"protocolVersion": OLDEST_PROTOCOL, "type": "dance"}))
        .unwrap_err();
    assert!(matches!(odd, Unreadable::Shape(_)));
    assert!(
        odd.to_string()
            .starts_with("a frame that could not be read: "),
        "{odd}"
    );
}

/// Each reason a download is left with the browser has its words.
#[test]
fn each_reason_a_download_is_left_is_said() {
    let said = [
        Left::Off,
        Left::SkippedHost,
        Left::TooSmall,
        Left::NotAFileType,
        Left::NothingTakesIt,
    ]
    .map(Left::reason);
    for (reason, word) in said.iter().zip([
        "turned off",
        "leave alone",
        "minimum size",
        "file types",
        "connector",
    ]) {
        assert!(reason.contains(word), "{reason}");
    }
}

/// A form's contents are never written into a log: only their sizes.
#[test]
fn a_posted_form_is_logged_by_its_size_alone() {
    let form = format!("user=me&pass={}", test_secrets::secret("form_password"));
    let posted = Posted {
        form: form.clone(),
        raw: String::new(),
        content_type: "application/x-www-form-urlencoded".into(),
    };
    let logged = format!("{posted:?}");
    assert!(
        !logged.contains(&form) && !logged.contains("pass="),
        "{logged}"
    );
    assert!(
        logged.contains(&format!("{} bytes", form.len())),
        "{logged}"
    );
    assert!(logged.contains("raw: 0 bytes"), "{logged}");
    assert!(
        logged.contains("application/x-www-form-urlencoded"),
        "{logged}"
    );
}

/* ------------------------------------------- what the app drives (A22) */

#[test]
fn every_new_frame_goes_out_at_the_version_every_app_reads_and_by_its_type() {
    let requests = [
        (Request::Judge(Judge::default()), kind::JUDGE),
        (
            Request::MenuClicked(MenuClicked::default()),
            kind::MENU_CLICKED,
        ),
        (Request::Streams(StreamsAsked::default()), kind::STREAMS),
        (Request::Downloads, kind::DOWNLOADS),
        (
            Request::Act(Act {
                does: act_does::OPEN.into(),
                id: Some(7),
            }),
            kind::ACT,
        ),
    ];
    for (request, name) in requests {
        assert_eq!(request.needs(), OLDEST_PROTOCOL, "{name}");
        let frame = request.to_frame();
        assert_eq!(frame["type"], name);
        assert_eq!(Request::from_frame(&frame), Ok(request));
    }
    let replies = [
        (
            Reply::Judged {
                id: "j".into(),
                take: false,
                reason: Some("why".into()),
            },
            kind::JUDGED,
        ),
        (
            Reply::Streams {
                streams: Vec::new(),
            },
            kind::STREAMS,
        ),
        (
            Reply::Downloads {
                downloads: vec![Going {
                    name: "a.zip".into(),
                    percent: Some(40),
                    speed: 1_000,
                    id: Some(4),
                }],
                running: 3,
                failed: Some(LastFailure {
                    name: "b.iso".into(),
                    why: "the server refused it".into(),
                }),
                recent: vec![Recent {
                    id: 9,
                    name: "c.pdf".into(),
                    state: recent_state::FINISHED.into(),
                }],
            },
            kind::DOWNLOADS,
        ),
        (
            Reply::Acted {
                reason: Some("no such download".into()),
            },
            kind::ACTED,
        ),
        (Reply::started("s", true), kind::STARTED),
    ];
    for (reply, name) in replies {
        let frame = reply.to_frame();
        assert_eq!(frame["type"], name);
        assert_eq!(frame["protocolVersion"], OLDEST_PROTOCOL);
        assert_eq!(Reply::from_frame(&frame), Ok(reply));
    }
    // Words not sent are not on the wire: an extension of 3.4.0 reads the frame it always did.
    let started = Reply::started("s", false).to_frame();
    assert!(started.get("notice").is_none() && started.get("shown").is_none());
    let failed = Reply::failed("f", "no").to_frame();
    assert!(failed.get("notice").is_none());
    let hello = Reply::Hello(Hello::default()).to_frame();
    assert!(hello.get("menus").is_none() && hello.get("status").is_none());
}

#[test]
fn an_app_that_serves_an_empty_menu_says_so_and_one_that_serves_none_does_not() {
    let empty = Hello {
        menus: Some(Vec::new()),
        ..Hello::default()
    };
    let frame = Reply::Hello(empty).to_frame();
    assert_eq!(frame["menus"], json!([]));
    let Ok(Reply::Hello(read)) = Reply::from_frame(&frame) else {
        panic!("not read")
    };
    assert_eq!(read.menus, Some(Vec::new()));
    let none: Hello = serde_json::from_value(json!({ "engineVersion": "0.10.0" })).unwrap();
    assert_eq!(none.menus, None);
}

#[test]
fn every_menu_item_hidden_serves_an_empty_menu_and_each_names_a_known_mechanism() {
    let rules = CatchRules {
        hidden_menus: MENU_ITEMS.iter().map(|(id, _)| format!(" {id} ")).collect(),
        ..CatchRules::default()
    };
    assert!(served_menus(&rules).is_empty());
    for item in served_menus(&CatchRules::default()) {
        assert!(menu_does::ALL.contains(&item.does.as_str()), "{item:?}");
        assert!(!item.contexts.is_empty() && !item.title.is_empty());
    }
    assert_eq!(menu_does::ALL.len(), 5);
}

#[test]
fn the_judge_reads_the_download_as_the_rules_do() {
    let judge = Judge {
        url: "https://e.com/a.zip".into(),
        asked_url: "https://e.com/get".into(),
        referrer: "https://e.com/".into(),
        filename: "a.zip".into(),
        mime: "application/zip".into(),
        size: Some(3),
        ..Judge::default()
    };
    let c = judge.candidate();
    assert_eq!(
        (c.url, c.asked_url, c.referrer),
        ("https://e.com/a.zip", "https://e.com/get", "https://e.com/")
    );
    assert_eq!(
        (c.filename, c.mime, c.size),
        ("a.zip", "application/zip", Some(3))
    );
    // No browser named: the browser's tick does not count.
    let rules = CatchRules {
        off_browsers: vec!["Firefox".into()],
        ..CatchRules::default()
    };
    assert_eq!(judge.judged_by(&rules), Ok(()));
    // A type not on the list.
    let rules = CatchRules {
        extensions: vec!["iso".into()],
        ..CatchRules::default()
    };
    assert!(judge.judged_by(&rules).unwrap_err().contains("file types"));
    let off = CatchRules {
        enabled: false,
        ..CatchRules::default()
    };
    assert!(Judge {
        every_type: true,
        ..judge
    }
    .judged_by(&off)
    .unwrap_err()
    .contains("turned off"));
}

#[test]
fn a_list_from_the_first_edition_gets_the_types_added_since_then_becomes_every_type() {
    let mut first = CatchRules {
        extensions: vec!["zip".into(), "exe".into()],
        defaults_version: 0,
        ..CatchRules::default()
    };
    first.bring_up_to_date();
    assert!(
        first.extensions.is_empty(),
        "the old defaults, never chosen, are every type"
    );
    let mut chosen = CatchRules {
        extensions: vec!["zip".into(), "mine".into()],
        defaults_version: 0,
        ..CatchRules::default()
    };
    chosen.bring_up_to_date();
    assert!(
        chosen.extensions.contains(&"pdf".to_string())
            && chosen.extensions.contains(&"mine".to_string())
    );
    assert_eq!(chosen.defaults_version, CATCH_DEFAULTS_VERSION);
}

/// A list of nothing running reads back as nothing, from an app that leaves out what it has not.
#[test]
fn a_downloads_list_of_nothing_reads_back_as_nothing() {
    let frame = serde_json::json!({ "type": kind::DOWNLOADS, "protocolVersion": 1 });
    assert_eq!(
        Reply::from_frame(&frame),
        Ok(Reply::Downloads {
            downloads: Vec::new(),
            running: 0,
            failed: None,
            recent: Vec::new(),
        })
    );
    let unknown = serde_json::json!({ "name": "c.bin" });
    assert_eq!(
        serde_json::from_value::<Going>(unknown).unwrap(),
        Going {
            name: "c.bin".into(),
            percent: None,
            speed: 0,
            id: None,
        }
    );
}

/* ------------------------------------------- the popup's recent downloads (C12) */

/// An app from before C12 sends its list without rows or recent downloads: this extension reads
/// it, with no recent section and no buttons.
#[test]
fn an_older_apps_list_reads_with_nothing_recent_and_no_rows() {
    let frame = json!({
        "type": kind::DOWNLOADS,
        "protocolVersion": 1,
        "downloads": [{ "name": "a.zip", "percent": 10, "speed": 5 }],
        "running": 1,
    });
    let Ok(Reply::Downloads {
        downloads, recent, ..
    }) = Reply::from_frame(&frame)
    else {
        panic!("not read")
    };
    assert!(recent.is_empty());
    assert_eq!(downloads[0].id, None);
    // Nothing recent and no row: the frame an older extension always read.
    let quiet = Reply::Downloads {
        downloads: vec![Going {
            name: "a.zip".into(),
            percent: None,
            speed: 0,
            id: None,
        }],
        running: 1,
        failed: None,
        recent: Vec::new(),
    }
    .to_frame();
    assert!(quiet.get("recent").is_none());
    assert!(quiet["downloads"][0].get("id").is_none());
}

/// This app's list, read by an extension from before C12: the fields it knows are as they were,
/// and what it does not know is passed by.
#[test]
fn an_older_extension_reads_this_apps_list_as_before() {
    #[derive(Deserialize, Debug, PartialEq)]
    struct OldGoing {
        name: String,
        #[serde(default)]
        percent: Option<u8>,
        speed: u64,
    }
    #[derive(Deserialize, Debug)]
    #[serde(tag = "type")]
    enum OldReply {
        #[serde(rename = "downloads.list")]
        Downloads {
            #[serde(default)]
            downloads: Vec<OldGoing>,
            #[serde(default)]
            running: usize,
        },
    }
    let frame = Reply::Downloads {
        downloads: vec![Going {
            name: "a.zip".into(),
            percent: Some(50),
            speed: 9,
            id: Some(3),
        }],
        running: 1,
        failed: None,
        recent: vec![Recent {
            id: 2,
            name: "b.iso".into(),
            state: recent_state::STOPPED.into(),
        }],
    }
    .to_frame();
    let OldReply::Downloads { downloads, running } = serde_json::from_value(frame).unwrap();
    assert_eq!(running, 1);
    assert_eq!(
        downloads,
        [OldGoing {
            name: "a.zip".into(),
            percent: Some(50),
            speed: 9,
        }]
    );
    // An older app does not read the new request: it answers nothing, as to any it does not know.
    #[derive(Deserialize, Debug)]
    #[serde(tag = "type")]
    enum OldRequest {
        #[serde(rename = "downloads.list")]
        Downloads,
    }
    let act = Request::Act(Act {
        does: act_does::CLEAR_FINISHED.into(),
        id: None,
    })
    .to_frame();
    assert!(serde_json::from_value::<OldRequest>(act).is_err());
}

/// A recent download in a state a later app names is read, so the rest of the list stands.
#[test]
fn a_recent_state_this_side_does_not_know_is_read_all_the_same() {
    let frame = json!({
        "type": kind::DOWNLOADS,
        "protocolVersion": 1,
        "recent": [{ "id": 1, "name": "x", "state": "seeding" }, { "id": 2, "name": "y" }],
    });
    let Ok(Reply::Downloads { recent, .. }) = Reply::from_frame(&frame) else {
        panic!("not read")
    };
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].state, "seeding");
    assert_eq!(recent[1].state, "");
}

#[test]
fn an_act_is_known_only_with_a_row_where_it_needs_one() {
    let act = |does: &str, id: Option<u64>| Act {
        does: does.into(),
        id,
    };
    for does in [
        act_does::OPEN,
        act_does::FOLDER,
        act_does::RESUME,
        act_does::STOP,
    ] {
        assert!(act(does, Some(1)).is_known(), "{does}");
        assert!(!act(does, None).is_known(), "{does}");
    }
    assert!(act(act_does::CLEAR_FINISHED, None).is_known());
    assert!(!act(act_does::CLEAR_FINISHED, Some(1)).is_known());
    assert!(!act("delete-file", Some(1)).is_known());
    // Read from a frame that leaves the row out.
    let frame = json!({ "type": kind::ACT, "protocolVersion": 1, "does": "clear-finished" });
    assert_eq!(
        Request::from_frame(&frame),
        Ok(Request::Act(act(act_does::CLEAR_FINISHED, None)))
    );
}

#[test]
fn what_a_server_says_it_sends_names_the_usual_file_type() {
    for (mime, kind) in [
        ("application/zip", "zip"),
        ("application/x-rar-compressed", "rar"),
        ("application/x-7z-compressed", "7z"),
        ("application/gzip", "gz"),
        ("application/x-tar", "tar"),
        ("application/x-bzip2", "bz2"),
        ("application/x-xz", "xz"),
        ("application/zstd", "zst"),
        ("Application/PDF; charset=binary", "pdf"),
        ("application/epub+zip", "epub"),
        ("application/x-msdownload", "exe"),
        ("application/x-msi", "msi"),
        ("application/x-apple-diskimage", "dmg"),
        ("application/vnd.debian.binary-package", "deb"),
        ("application/x-rpm", "rpm"),
        ("application/vnd.android.package-archive", "apk"),
        ("application/x-iso9660-image", "iso"),
        ("application/x-bittorrent", "torrent"),
        ("video/mp4", "mp4"),
        ("video/x-matroska", "mkv"),
        ("video/webm", "webm"),
        ("video/quicktime", "mov"),
        ("video/x-msvideo", "avi"),
        ("audio/mpeg", "mp3"),
        ("audio/flac", "flac"),
        ("audio/x-wav", "wav"),
        ("audio/x-m4a", "m4a"),
        ("audio/ogg", "ogg"),
    ] {
        assert_eq!(crate::extension_for_mime(mime), Some(kind), "{mime}");
    }
    assert_eq!(crate::extension_for_mime("text/html"), None);
}

#[test]
fn magnets_and_torrents_are_left_where_no_connector_takes_them() {
    let taking = |schemes: Option<&[&str]>, kinds: Option<&[&str]>| {
        let owned = |list: &[&str]| list.iter().map(|one| one.to_string()).collect();
        CatchRules {
            link_schemes: schemes.map(owned),
            link_extensions: kinds.map(owned),
            ..CatchRules::default()
        }
    };
    let torrent = file("https://e.com/x.torrent");
    // An older app says nothing of either, and takes both.
    let older = taking(None, None);
    assert_eq!(older.takes_magnets(), Ok(()));
    assert_eq!(older.catches(&torrent), Ok(()));
    let on = taking(Some(&["magnet"]), Some(&["torrent"]));
    assert_eq!(on.takes_magnets(), Ok(()));
    assert_eq!(on.catches(&torrent), Ok(()));
    let off = taking(Some(&[]), Some(&[]));
    assert_eq!(off.takes_magnets(), Err(Left::NothingTakesIt));
    assert_eq!(off.takes(&torrent, true), Err(Left::NothingTakesIt));
    assert_eq!(off.catches(&file("https://e.com/x.zip")), Ok(()));
}
