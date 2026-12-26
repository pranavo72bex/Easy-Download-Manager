// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a download no longer asks about (the maintainer, 2026-12-16): the name the server
//! sent, a web page where a file was asked for, the same file again; a 404 asks nothing.

use edm_core::State;

use crate::harness::world::world;
use crate::harness::Harness;

fn finished(h: &mut Harness) -> bool {
    h.rows().iter().any(|r| r.state == State::Completed)
}

/// The name the server sent is used, nothing asked (B39).
#[test]
fn a_name_the_server_sent_is_used_without_asking() {
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("named"), "Start now");
    h.until("it to finish", finished);
    assert_eq!(h.rows()[0].filename, "report-2026.pdf");
    assert!(h.dialogs().is_empty(), "{:?}", h.dialogs());
}

/// A web page where a file was asked for fails the row, nothing asked (B40).
#[test]
fn a_web_page_for_a_file_fails_without_asking() {
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("pagefile.zip"), "Start now");
    h.until("the row to fail", |h| {
        h.rows()
            .first()
            .is_some_and(|r| matches!(r.state, State::Failed(_)))
    });
    assert!(h.dialogs().is_empty(), "{:?}", h.dialogs());
}

#[test]
fn a_404_opens_no_window() {
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("missing.bin"), "Start now");
    h.until("the row to fail", |h| {
        h.rows()
            .first()
            .is_some_and(|r| matches!(r.state, State::Failed(_)))
    });
    for _ in 0..20 {
        h.until("a wake", |_| true);
    }
    assert!(!h.shows("HTTP/1.1 404 Not Found"), "{:?}", h.texts());
    assert!(h.dialogs().is_empty(), "{:?}", h.dialogs());
}

/// The same file from a second address (B73) is fetched beside the first, nothing asked.
#[test]
fn the_same_file_from_another_address_is_fetched_beside_the_first() {
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("file.zip"), "Start now");
    h.until("the first copy to finish", finished);
    h.add_url(&world.url("file.zip?mirror=2"), "Start now");
    h.until("both copies to finish", |h| {
        let rows = h.rows();
        rows.len() == 2 && rows.iter().all(|r| r.state == State::Completed)
    });
    assert!(h.rows().iter().any(|r| r.path.ends_with("file (1).zip")));
}

/// A question is shown while "Download complete", a window EDM opened by itself, has the
/// keys: the main window is brought in front for it. Asked for once as the question came, the
/// keys could still go to "Download complete" after (as Download details closed), and "The
/// same file is already here" waited unseen until the main window was clicked (contract row
/// B73, the QA run of 2026-11-28).
#[test]
fn a_question_is_shown_with_download_complete_in_front() {
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("file.zip"), "Start now");
    h.until("the first copy to finish", finished);
    let first = h.rows()[0].id;
    let list = h.update(|view, cx| {
        view.windows.complete.insert(first);
        cx.entity().downgrade()
    });
    h.cx.update(|cx| {
        crate::dialogs::complete::open(list.clone(), cx, move |handle, cx| {
            let _ = list.update(cx, |view, _| view.windows.complete_window = Some(handle));
        })
    });
    h.until("Download complete", |h| h.dialog_open("Download complete"));
    let complete = h.view(|view| view.windows.complete_window);
    let complete = complete.expect("Download complete");
    let in_front = |h: &mut Harness, window| h.cx.update(|cx| cx.active_window()) == Some(window);
    h.cx.update(|cx| {
        complete
            .update(cx, |_, window, _| window.activate_window())
            .unwrap()
    });
    h.until("Download complete in front", |h| in_front(h, complete));
    // The question comes, and the keys go to "Download complete" after its own call for the
    // main window.
    h.update(|view, cx| {
        let asked = crate::dialogs::question::Asked {
            title: "A question".into(),
            lines: vec!["Asked while Download complete is in front.".into()],
            named: None,
            detail: None,
            toggle: None,
            ticked: false,
            buttons: vec!["OK".into()],
            default: 0,
            escape: 0,
            destroys: None,
        };
        view.sheet(asked, None, None, Box::new(|_, _, _| {}), cx);
        cx.defer(move |cx| {
            let _ = complete.update(cx, |_, window, _| window.activate_window());
        });
    });
    h.until_shown("Asked while Download complete is in front.");
    h.click("OK");
}
