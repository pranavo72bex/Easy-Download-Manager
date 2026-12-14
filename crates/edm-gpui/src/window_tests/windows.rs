// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Every dialog a window of its own: placed over the main window, its words a dialog's to a
//! script, closed by its close button; two Properties side by side, each with its own Cancel.

use edm_shell::app::commands::Command;

use crate::harness::world::world;
use crate::harness::Harness;

/// The open windows other than the main one, with where each is.
fn dialog_windows(h: &mut Harness) -> Vec<(gpui::AnyWindowHandle, gpui::Bounds<gpui::Pixels>)> {
    let main = h.window;
    h.cx.update(|cx| {
        cx.windows()
            .into_iter()
            .filter(|w| *w != main)
            .filter_map(|w| w.update(cx, |_, window, _| (w, window.bounds())).ok())
            .collect()
    })
}

/// About opens as a window of its own over the main window; a script sees its words as a
/// dialog's; its close button closes it (B42).
#[test]
fn about_opens_in_a_window_of_its_own_over_the_main_window_and_closes_with_its_button() {
    let world = world();
    let mut h = world.harness();
    h.run(Command::About);
    h.until("About", |h| !h.dialogs().is_empty());
    let windows = h.call("ui.windows", serde_json::json!({})).unwrap();
    let title = windows["dialogs"][0]["title"].as_str().unwrap().to_string();
    assert!(title.contains("About"), "{windows}");
    h.until("About's words", |h| {
        h.shows_in_dialog("A free download manager, written in Rust.")
    });
    let main =
        h.cx.update(|cx| h.window.update(cx, |_, window, _| window.bounds()).unwrap());
    let about = dialog_windows(&mut h);
    assert_eq!(about.len(), 1);
    let (handle, at) = about[0];
    // Over the main window's middle.
    let (middle, centre) = (at.center(), main.center());
    assert!(
        (middle.x - centre.x).abs() < gpui::px(2.0),
        "{at:?} over {main:?}"
    );
    // Its close button, as the system closes a window.
    h.cx.update(|cx| {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    });
    h.until("About to close", |h| h.dialogs().is_empty());
}

/// Properties of two downloads open in two windows, not at one place; each Cancel is its own.
#[test]
fn properties_of_two_downloads_open_in_windows_of_their_own() {
    let world = world();
    let mut h = world.harness();
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [world.url("first.bin"), world.url("second.bin")],
                            "later": true }),
    )
    .unwrap();
    h.until("both rows", |h| h.rows().len() == 2);
    for name in ["first.bin", "second.bin"] {
        h.select(name);
        h.run(Command::Properties);
    }
    h.until("two Properties", |h| {
        h.dialogs()
            .iter()
            .filter(|d| *d == "File properties")
            .count()
            == 2
    });
    let places: Vec<_> = dialog_windows(&mut h)
        .into_iter()
        .map(|(_, at)| at.origin)
        .collect();
    assert_eq!(places.len(), 2);
    assert_ne!(places[0], places[1], "both Properties at one place");
    h.click("Cancel");
    h.until("one Properties left", |h| {
        h.dialogs()
            .iter()
            .filter(|d| *d == "File properties")
            .count()
            == 1
    });
}

/// While a download runs, the main window's title says how far the downloads are (and how fast,
/// once measured) before " — EDM", as the port reads it; "EDM" again once nothing runs (gaps row
/// U16).
#[test]
fn the_main_windows_title_says_how_far_the_downloads_are() {
    let world = world();
    let mut h = world.harness();
    let title = |h: &mut Harness| {
        let windows = h.call("ui.windows", serde_json::json!({})).unwrap();
        windows["main_title"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    h.until("the title EDM", |h| title(h) == "EDM");
    // Several connections, each sending its first 64 KiB of 8 MiB and then nothing: under way.
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [world.url("ranges-stall.bin")] }),
    )
    .unwrap();
    if edm_desktop_base::taskbar::TITLE_SAYS_PROGRESS {
        h.until("the title to say how far", |h| {
            let now = title(h);
            now.ends_with(" — EDM") && now.contains("% ")
        });
    } else {
        // Linux and Windows: "EDM" alone while it runs, no percentage or speed.
        h.until("the download under way", |h| {
            h.rows().iter().any(|r| r.state == edm_core::State::Running)
        });
        // A few wakes for the title to follow, as it would to say the figures.
        for _ in 0..5 {
            h.step();
        }
        assert_eq!(title(&mut h), "EDM");
    }
    h.act(|view, cx| {
        view.select_all(cx);
        view.run(Command::StopDownload, cx);
    });
    h.until("the title EDM once nothing runs", |h| title(h) == "EDM");
}

/// Fifty windows opened and closed, About and Add URL alternately (gaps row G6): About opens as
/// a window of its own and closes with its close button, Add URL as a card over EDM's window
/// (gaps row D6) closed with its Cancel, and none is left behind. Open files and
/// threads are not counted here: this process's tests run side by side, so the count would move
/// with them; what the churn costs a desktop is for a person to read in the real window.
#[test]
fn fifty_windows_opened_and_closed_leave_nothing_behind() {
    let world = world();
    let mut h = world.harness();
    for round in 0..50 {
        if round % 2 == 0 {
            h.run(Command::About);
            h.until("About", |h| !h.dialogs().is_empty());
        } else {
            h.click("Add URL");
            h.until("Add URL", |h| h.dialog_open("Add URL"));
            assert!(dialog_windows(&mut h).is_empty(), "round {round}: a window");
            h.click("Cancel");
            h.until("Add URL to close", |h| h.dialogs().is_empty());
            continue;
        }
        let open = dialog_windows(&mut h);
        assert_eq!(open.len(), 1, "round {round}: {open:?}");
        h.cx.update(|cx| {
            let _ = open[0].0.update(cx, |_, window, _| window.remove_window());
        });
        h.until("the window to close", |h| h.dialogs().is_empty());
        assert!(dialog_windows(&mut h).is_empty(), "round {round}");
    }
}
