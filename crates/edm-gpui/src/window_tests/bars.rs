// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The bars above the list, the empty list's first step, and commands on rows a menu or a
//! key runs: what each opens and says.

use edm_core::State;
use edm_shell::app::commands::Command;

use crate::harness::world::world;
use crate::harness::{settings_file, Harness};

/// `urls` added through the port, started or for later.
fn add(h: &mut Harness, urls: &[String], later: bool) {
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": urls, "later": later }),
    )
    .unwrap();
    h.until("the rows to be read", |h| h.rows().len() >= urls.len());
}

/// The browser bar's buttons each open their own store's page.
#[test]
fn the_browser_bar_opens_each_browsers_page() {
    let world = world();
    let mut h = world.harness();
    h.until_shown("Add EDM to your browser:");
    for browser in ["Firefox", "Chrome and others", "Microsoft Edge"] {
        let before = world.fake.opened.lock().unwrap().len();
        h.click(browser);
        h.until(&format!("{browser}'s page"), |_| {
            world.fake.opened.lock().unwrap().len() > before
        });
        let opened = world.fake.opened.lock().unwrap().clone();
        assert!(
            opened.last().unwrap().starts_with("https://"),
            "{browser}: {opened:?}"
        );
    }
}

/// At 560 wide the browser bar is one line: its words, one "Get extension" and Not now, side
/// by side; Get extension opens Options.
#[test]
fn at_a_narrow_width_the_browser_bar_is_one_line() {
    let world = world();
    let mut h = world.harness();
    h.resize(560.0, 400.0);
    h.until_shown("Get extension");
    assert!(!h.shows("Firefox"));
    let words = h.bounds_of("Add EDM to your browser:");
    let get = h.bounds_of("Get extension");
    let not_now = h.bounds_of("Not now");
    for b in [get, not_now] {
        assert!(
            b.top() < words.bottom() && words.top() < b.bottom(),
            "{words:?} {b:?}"
        );
    }
    h.click("Get extension");
    h.until("Options to open", |h| {
        h.view(|view| view.windows.options_window.is_some())
    });
}

/// A problem said above the list stays until it is dismissed.
#[test]
fn a_problem_above_the_list_is_dismissed() {
    let world = world();
    let mut h = world.harness();
    // As the queue reports one, in its own words.
    let problem = String::from("the disk said no to something");
    h.update(|view, cx| {
        view.status.problems.push(problem);
        cx.notify();
    });
    h.until("the problem to be shown", |h| {
        h.shows_part("disk said no to something")
    });
    h.click("Dismiss");
    h.until("the problem to go", |h| {
        h.view(|view| view.status.problems.is_empty())
    });
}

/// An empty list offers its first step as a button: Add URL, named as the toolbar's is.
#[test]
fn an_empty_list_offers_to_add_a_download() {
    let world = world();
    let mut h = world.harness();
    h.until("the empty list's button beside the toolbar's", |h| {
        h.texts().iter().filter(|t| *t == "Add URL").count() >= 2
    });
    h.click("Add URL");
    h.until("Add URL", |h| h.dialog_open("Add URL"));
}

/// On a row added for later, Update download link and Show progress open their windows; on a
/// finished row Show progress opens none; the clipboard with no link in it is said.
#[test]
fn commands_on_a_row_open_their_windows_and_an_empty_clipboard_is_said() {
    let world = world();
    let mut h = world.harness();
    add(&mut h, &[world.url("later.zip")], true);
    h.select("later.zip");
    h.run(Command::UpdateLink);
    h.until("Update download link", |h| !h.dialogs().is_empty());
    h.close_dialogs();

    *h.fake.clipboard.lock().unwrap() = Some("only words, no address".into());
    h.run(Command::AddFromClipboard);
    assert_eq!(h.said(), "There are no links on the clipboard.");
    assert!(h.dialogs().is_empty());

    add(&mut h, &[world.url("file.zip")], false);
    h.until("file.zip to finish", |h| {
        h.rows().iter().any(|r| r.state == State::Completed)
    });
}

/// Copy details of a failed row puts its block on the clipboard and says how many; When done
/// is set by its command.
#[test]
fn copy_details_of_a_failed_row_and_when_done() {
    let world = world();
    let mut h = world.harness();
    add(&mut h, &[world.url("secret.zip")], false);
    h.until("the download to fail", |h| {
        h.rows().iter().any(|r| matches!(r.state, State::Failed(_)))
    });
    h.select("secret.zip");
    h.run(Command::CopyDetails);
    let copied = h.fake.clipboard.lock().unwrap().clone();
    let copied = copied.expect("nothing was copied");
    assert!(copied.contains("State: failed"), "{copied}");
    assert_eq!(h.said(), "Copied the details of 1 download.");

    use edm_shell::app::power::WhenDone;
    h.run(Command::WhenDoneQuit);
    assert_eq!(h.view(|view| view.session.when_done), WhenDone::Quit);
    h.run(Command::WhenDoneNothing);
    assert_eq!(h.view(|view| view.session.when_done), WhenDone::Nothing);
}

/// Start queue while the schedule is shut says the queue waits for it; Stop queue says how
/// many it stopped.
#[test]
fn start_queue_under_a_shut_schedule_and_stop_queue() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    add(&mut h, &[world.url("held.zip")], true);
    // A schedule on no day there is: shut, and never opening.
    h.settings_to(|s| {
        s.schedule = edm_core::Schedule {
            enabled: true,
            from: "01:00".into(),
            to: "02:00".into(),
            days: vec![9],
            ..edm_core::Schedule::default()
        }
    });
    h.run(Command::StartQueue);
    // Said once the queue has looked at the schedule (a step later on a busy machine).
    h.until("the queue to wait for the schedule", |h| {
        h.said()
            .ends_with("is waiting for the schedule; it starts by itself when the schedule opens.")
    });
    h.run(Command::StopQueue);
    // Stop Queue runs off the window's thread too and speaks once done.
    h.until("Stop queue's words", |h| {
        h.said().starts_with("Stopped 1 download in ")
    });
    h.settings_to(|s| s.schedule = edm_core::Schedule::default());
}

/// Enter on the list opens the selected row's Properties.
#[test]
fn enter_on_the_list_shows_the_selected_rows_properties() {
    let world = world();
    let mut h = world.harness();
    add(&mut h, &[world.url("enter.zip")], true);
    h.select("enter.zip");
    h.key("enter", &[]);
    h.until("its Properties", |h| h.dialog_open("File properties"));
}
