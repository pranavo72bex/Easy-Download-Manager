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

/// In the tray the window itself is let go, for its memory (macOS and Windows; a Linux window is
/// hidden and kept): the browser is answered meanwhile, and the window that comes back has the
/// place, the search and the row chosen that the closed one had, and takes keys and clicks.
#[test]
fn the_window_let_go_in_the_tray_comes_back_with_its_place_search_and_choice() {
    use crate::platform::tray::Asked;
    use serde_json::json;
    let world = world();
    let mut h = world.harness();
    let add = |h: &mut crate::harness::Harness, names: [&str; 2]| {
        let urls = names.map(|name| world.url(name));
        h.call("downloads.add", json!({ "urls": urls, "later": true }))
            .unwrap();
    };
    add(&mut h, ["alpha.zip", "beta.zip"]);
    h.until("two rows", |h| h.rows().len() == 2);
    h.call("ui.place", json!({ "place": "queue:Main queue" }))
        .unwrap();
    h.select_by_port("alpha.zip");
    h.command("downloads.find");
    h.type_text("alp");
    let left = |h: &mut crate::harness::Harness| {
        h.view(|v| {
            (
                v.list.place.clone(),
                v.list.selected.clone(),
                v.list.filter_text.clone(),
                v.list.shown.len(),
            )
        })
    };
    let before = left(&mut h);
    assert_eq!((before.2.as_str(), before.3), ("alp", 1));
    let first = h.window;
    for _ in 0..2 {
        let was = h.window;
        assert!(!h.close_window());
        let open = h.cx.update(|cx| cx.windows());
        let goes = cfg!(any(target_os = "macos", windows));
        assert_eq!(!open.contains(&was), goes, "the window in the tray");
        assert_eq!(open.len(), 1, "EDM has one window to go on in");
        // The harness holds the list too, which in EDM only its window does.
        let holds = open[0].downcast::<crate::window::list::StandIn>();
        assert_eq!(holds.is_some(), goes, "the list held while away");
        // It goes on with its work, and refuses what no one would see.
        h.call("ui.inspect", json!({})).unwrap();
        assert!(h.call("ui.click", json!({ "text": "Add URL" })).is_err());
        h.tray(Asked::Show);
        assert_eq!(h.cx.update(|cx| cx.windows()).len(), 1);
        assert_eq!(left(&mut h), before);
    }
    if cfg!(any(target_os = "macos", windows)) {
        assert_ne!(h.window, first);
    }
    // The box holds the words, and narrows by what is typed after them.
    h.command("downloads.find");
    h.type_text("beta");
    assert_eq!(left(&mut h).2, "beta");
    h.click("Add URL");
    assert!(h.dialog_open("Add URL"));
    h.key("escape", &[]);
    // The close button of the window that came back is heard too.
    assert!(!h.close_window());
    assert!(h.view(|v| v.system.hidden));
    // What the browser hands over while EDM is in the tray opens the window for its question.
    h.act(|_, cx| {
        let view = cx.entity().downgrade();
        cx.defer(move |cx| {
            crate::window::overlay::open_card(view, "A card".into(), 300.0, cx, |_, _, cx| {
                gpui::AppContext::new(cx, |_| gpui::EmptyView)
            })
        });
    });
    if cfg!(any(target_os = "macos", windows)) {
        assert!(!h.view(|v| v.system.hidden), "a card opened out of sight");
    }
}

/// A window with a dialog of EDM's open beside it is hidden and kept, the dialog being its own;
/// it is let go once the dialog is closed.
#[test]
#[cfg(any(target_os = "macos", windows))]
fn a_window_in_the_tray_is_kept_while_a_dialog_is_open() {
    let world = world();
    let mut h = world.harness();
    h.command("downloads.options");
    h.until("Options", |h| h.dialogs().len() == 1);
    let main = h.window;
    assert!(!h.close_window());
    assert!(h.cx.update(|cx| cx.windows()).contains(&main));
    h.close_dialogs();
    h.until("the window to go", |h| {
        !h.cx.update(|cx| cx.windows()).contains(&main)
    });
}

/// A single click on the tray icon while a download runs and the compact
/// progress window is on opens that window for the running download; the
/// main window stays put away.
#[test]
fn a_single_click_on_the_tray_icon_opens_the_compact_progress_window_for_a_running_download() {
    use crate::platform::tray::Asked;
    let world = world();
    let mut h = world.harness();
    h.settings_to(|s| s.general.compact_progress = true);
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    h.until("it to run", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    h.until("the automatically opened progress window", |h| {
        h.dialogs().iter().any(|d| d.contains("Download progress"))
    });
    assert!(!h.close_window());
    assert!(h.view(|v| v.system.hidden));
    // A single click must reopen the window.
    h.close_dialogs();
    assert!(h.dialogs().is_empty());
    // A single click: the compact progress window opens.
    h.tray(Asked::ShowCompact);
    h.until("the compact progress window", |h| {
        h.dialogs().iter().any(|d| d.contains("Download progress"))
    });
    assert!(h.view(|v| v.system.hidden), "the main window came back");
}

#[test]
fn a_single_click_shows_the_main_window_when_compact_progress_is_off() {
    use crate::platform::tray::Asked;
    let world = world();
    let mut h = world.harness();
    h.settings_to(|s| s.general.compact_progress = false);
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    h.until("it to run", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    assert!(!h.close_window());
    assert!(h.view(|v| v.system.hidden));
    h.tray(Asked::ShowCompact);
    assert!(!h.view(|v| v.system.hidden));
    assert!(h.dialogs().is_empty());
}

/// A double click on the tray icon brings the main window back, even while
/// a download runs and the compact progress window is on.
#[test]
fn a_double_click_on_the_tray_icon_brings_the_main_window_back() {
    use crate::platform::tray::Asked;
    let world = world();
    let mut h = world.harness();
    h.settings_to(|s| s.general.compact_progress = true);
    h.add_url(&world.url("ranges-stall.bin"), "Start now");
    h.until("it to run", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    assert!(!h.close_window());
    assert!(h.view(|v| v.system.hidden));
    // A double click: the main window comes back.
    h.tray(Asked::Show);
    assert!(
        !h.view(|v| v.system.hidden),
        "the main window did not come back"
    );
}

/// With no download running, a single click on the tray icon shows the
/// main window, not a progress window that has nothing to show.
#[test]
fn a_single_click_on_the_tray_icon_with_no_download_shows_the_main_window() {
    use crate::platform::tray::Asked;
    let world = world();
    let mut h = world.harness();
    h.settings_to(|s| s.general.compact_progress = true);
    assert!(!h.close_window());
    assert!(h.view(|v| v.system.hidden));
    h.tray(Asked::ShowCompact);
    assert!(
        !h.view(|v| v.system.hidden),
        "the main window did not come back"
    );
    assert!(
        h.dialogs().is_empty(),
        "a progress window opened for nothing: {:?}",
        h.dialogs()
    );
}
