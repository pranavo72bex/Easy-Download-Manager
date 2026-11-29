// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The window's close button and the tray: kept running in the background by default, asked or
//! quit as Options › General says, and brought back or quit from the tray (contract row B81).

use edm_core::State;

use crate::harness::world::world;

/// The close button keeps EDM running in the background by default (the maintainer,
/// 2026-11-29: "keep default behavior to tray option. even if the app tray option doesnot see
/// user can keep it running in backgroud"): nothing is asked, the window is put away and EDM
/// goes on. The window's tests make no tray, so this is the case of a desktop that shows none.
/// Opening EDM again brings the window back.
#[test]
fn closing_the_window_keeps_edm_running_in_the_background_even_with_no_tray() {
    let world = world();
    let mut h = world.harness();
    assert_eq!(h.view(|v| v.backend.settings().general.on_close), "tray");
    assert!(
        h.view(|v| v.system.tray.is_none()),
        "the window's tests have no tray"
    );
    assert!(
        !h.close_window(),
        "the window closed itself instead of being put away"
    );
    assert!(h.view(|v| v.system.hidden), "the window was not put away");
    assert!(!crate::dialogs::question::is_quitting(), "EDM quit");
    assert!(!h.shows("Keep running in the tray?"), "it asked");
    assert!(
        h.dialogs().is_empty(),
        "a question opened: {:?}",
        h.dialogs()
    );
    // A second launch asks the running EDM for its window (`take_show_asked`).
    h.act(|view, cx| view.show_main(cx));
    assert!(!h.view(|v| v.system.hidden), "the window did not come back");
}

/// Kept in the tray, then the tray's Show EDM (or a click on its icon): the window is back as it
/// was, and EDM never quit.
#[test]
fn the_tray_brings_the_window_back_after_it_was_closed_to_the_tray() {
    use crate::platform::tray::Asked;
    let world = world();
    let mut h = world.harness();
    assert!(!h.close_window());
    assert!(
        h.view(|v| v.system.hidden),
        "closing did not keep EDM in the tray"
    );
    h.tray(Asked::Show);
    assert!(
        !h.view(|v| v.system.hidden),
        "Show EDM did not bring the window back"
    );
    assert!(!crate::dialogs::question::is_quitting(), "EDM quit");
    // Closed and shown again, as often as a person likes.
    assert!(!h.close_window());
    assert!(h.view(|v| v.system.hidden));
    h.tray(Asked::Show);
    assert!(!h.view(|v| v.system.hidden));
}

/// Kept in the tray with nothing downloading, then the tray's Exit EDM: EDM quits.
#[test]
fn exit_in_the_tray_quits_edm() {
    use crate::platform::tray::Asked;
    let world = world();
    let mut h = world.harness();
    assert!(!h.close_window());
    assert!(h.view(|v| v.system.hidden));
    assert!(!crate::dialogs::question::is_quitting());
    h.tray(Asked::Quit);
    h.until("Exit EDM in the tray to quit", |_| {
        crate::dialogs::question::is_quitting()
    });
}

/// Kept in the tray while a download runs, then the tray's Exit EDM: the window is shown and
/// asks first ("Exit EDM?", the download counted), as Exit in the window does; nothing quits
/// until it is answered.
#[test]
fn exit_in_the_tray_while_a_download_runs_asks_first() {
    use crate::platform::tray::Asked;
    let world = world();
    let mut h = world.harness();
    let url = world.url("stalled.bin");
    h.view(|view| view.backend.add(&url)).unwrap();
    h.until("the download to run", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    assert!(!h.close_window());
    assert!(
        h.view(|v| v.system.hidden),
        "closing did not keep EDM in the tray"
    );
    assert!(
        h.rows().iter().any(|r| r.state == State::Running),
        "the download stopped when the window was closed"
    );
    h.tray(Asked::Quit);
    h.until("the Exit question", |h| h.dialog_open("Exit EDM?"));
    assert!(
        !h.view(|v| v.system.hidden),
        "the window was not shown for the question"
    );
    assert!(h.shows_part("1 download is still running."));
    assert!(
        !crate::dialogs::question::is_quitting(),
        "EDM quit before it was answered"
    );
}

/// With "Exit EDM" chosen in Options › General, the close button quits, as before.
#[test]
fn closing_the_window_quits_where_exit_is_chosen() {
    let world = world();
    let mut h = world.harness();
    h.settings_to(|s| s.general.on_close = "exit".into());
    assert!(!h.close_window());
    h.until("the close button to quit", |_| {
        crate::dialogs::question::is_quitting()
    });
    assert!(!h.view(|v| v.system.hidden));
}

/// With "Ask me" chosen, the close button asks once whether EDM keeps running in the tray, and
/// what is chosen is kept: Keep running goes to the tray, Exit quits, and neither is asked again.
#[test]
fn the_close_question_is_asked_once_and_the_answer_is_kept() {
    let world = world();
    let mut h = world.harness();
    h.settings_to(|s| s.general.on_close = "ask".into());
    let question = "Keep running in the tray?";
    assert!(!h.close_window());
    h.until_shown(question);
    h.click("Keep running");
    h.until("the window sent to the tray", |h| {
        h.view(|v| v.system.hidden)
    });
    assert!(!h.shows(question));
    assert_eq!(h.view(|v| v.backend.settings().general.on_close), "tray");

    // The other answer, from a fresh question.
    h.act(|view, cx| view.show_main(cx));
    h.settings_to(|s| s.general.on_close = "ask".into());
    h.act(|view, cx| view.ask_close(cx));
    h.until_shown(question);
    h.click("Exit");
    h.until("Exit to quit", |_| crate::dialogs::question::is_quitting());
    assert_eq!(h.view(|v| v.backend.settings().general.on_close), "exit");
}
