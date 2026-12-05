// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What EDM has done, in figures (gaps row W15): View › Statistics, and a progress window's
//! speed line.

use edm_core::State;
use serde_json::json;

use crate::harness::world::world;

/// View › Statistics opens a window of its own with its figures and headings, the finished
/// download counted by its site and its kind; Close closes it.
#[test]
fn view_statistics_opens_with_its_headings() {
    let world = world();
    let mut h = world.harness();
    h.view(|view| view.backend.add(&world.url("file.zip")).unwrap());
    h.until("it to finish", |h| {
        h.rows().iter().any(|r| r.state == State::Completed)
    });
    h.click("View");
    h.click("Statistics…");
    h.until("Statistics", |h| h.dialog_open("Statistics"));
    for words in [
        "Files finished",
        "Downloaded in all",
        "By day, the last 30 days",
        "By site, the 10 largest",
        "By category",
        "Archives",
    ] {
        h.until(words, |h| h.shows_in_dialog(words));
    }
    assert!(!h.shows("Nothing has finished yet."), "{:?}", h.texts());
    // The rest under them, as a person scrolls to it.
    h.call("ui.scroll", json!({ "text": "By category", "lines": 10 }))
        .unwrap();
    for words in ["Average speed", "Best speed", "Close"] {
        h.until(words, |h| h.shows_in_dialog(words));
    }
    h.click("Close");
    h.until("Statistics to close", |h| !h.dialog_open("Statistics"));
    // Nothing of it was written: the settings know no statistics.
    let settings = std::fs::read_to_string(edm_shell::settings::home().join("settings.json"))
        .unwrap_or_default();
    assert!(!settings.to_lowercase().contains("statistic"), "{settings}");
}

/// A running download's progress window draws its speed over the last five minutes.
#[test]
fn a_progress_window_has_its_speed_line() {
    let world = world();
    let mut h = world.harness();
    h.view(|view| view.backend.add(&world.url("stalled.bin")).unwrap());
    h.until("it to run", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    let id = h.rows()[0].id;
    h.update(|view, cx| view.show_progress(id, cx));
    h.until_shown("Speed over the last 5 minutes");
}

/// The progress window's "?" opens its page of the guide (gaps row E11).
#[test]
fn the_progress_windows_help_opens_its_page_of_the_guide() {
    let world = world();
    let mut h = world.harness();
    h.view(|view| view.backend.add(&world.url("stalled.bin")).unwrap());
    h.until("it to run", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    let id = h.rows()[0].id;
    h.update(|view, cx| view.show_progress(id, cx));
    h.until_shown("Speed over the last 5 minutes");
    let page = edm_shell::settings::home()
        .join("help")
        .join("download-window.html");
    let _ = std::fs::remove_file(&page);
    h.click_as_person("?", 0);
    h.until("the page written", |_| page.exists());
    let html = std::fs::read_to_string(&page).unwrap();
    assert!(html.contains("<h1>"), "{html}");
}

/// The control port's `ui.menu` chooses a menu item by its path, as a person does in the menu
/// bar: on macOS the menus' titles are the system's bar's, which a script's click cannot reach.
#[test]
fn ui_menu_chooses_an_item_by_its_path() {
    let world = world();
    let mut h = world.harness();
    h.call(
        "ui.menu",
        serde_json::json!({ "path": ["View", "Statistics…"] }),
    )
    .unwrap();
    h.until("Statistics", |h| h.dialog_open("Statistics"));
    assert!(
        h.call(
            "ui.menu",
            serde_json::json!({ "path": ["View", "No such item"] })
        )
        .is_err(),
        "an item that is not there is said, not taken for another"
    );
}

/// View › What EDM connected to… lists the servers asked, each with its count, and Close
/// closes it (gaps row H25).
#[test]
fn view_what_edm_connected_to_lists_the_servers_asked() {
    let world = world();
    let mut h = world.harness();
    h.act(|view, cx| {
        view.open_connections_with(
            vec![edm_core::contacted::Contact {
                host: "mirror.example.test".into(),
                requests: 3,
                first: 1,
                last: 2,
            }],
            cx,
        )
    });
    h.until("the window", |h| h.dialog_open("What EDM connected to"));
    h.until("the server", |h| h.shows_in_dialog("mirror.example.test"));
    assert!(h.shows_in_dialog("3"));
    h.click("Close");
    h.until("it to close", |h| !h.dialog_open("What EDM connected to"));
}

/// View › Activity from scripts… lists what scripts and assistants asked, by name, who and
/// when, and Close closes it (gaps row H28).
#[test]
fn view_activity_from_scripts_lists_what_was_asked() {
    use edm_desktop_base::control::activity::Call;
    let world = world();
    let mut h = world.harness();
    let now = edm_core::clock::unix_now() as u64;
    h.act(|view, cx| {
        view.open_activity_with(
            vec![
                Call {
                    at: now,
                    method: "queue.list".into(),
                    assistant: false,
                },
                Call {
                    at: now,
                    method: "downloads.add".into(),
                    assistant: true,
                },
            ],
            cx,
        )
    });
    h.until("the window", |h| h.dialog_open("Activity from scripts"));
    h.until("the request", |h| h.shows_in_dialog("queue.list"));
    assert!(h.shows_in_dialog("downloads.add"));
    assert!(h.shows_in_dialog("Script") && h.shows_in_dialog("Assistant"));
    h.click("Close");
    h.until("it to close", |h| !h.dialog_open("Activity from scripts"));
}
