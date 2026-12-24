// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The clipboard: links picked from it, its watcher and its bar.

use super::*;

#[test]
fn links_on_the_clipboard_are_picked_and_put_in_the_main_queue() {
    let world = world();
    let mut h = world.harness();
    let text = format!(
        "see {} and {} and not this",
        world.url("file.zip"),
        world.url("clip.bin")
    );
    clip(&mut h, &text);
    h.command("program.add_from_clipboard");
    h.until("Links on the clipboard", |h| {
        h.dialog_open("Links on the clipboard")
    });
    assert!(h.shows("Found 2 links; 2 ticked."), "{:?}", h.texts());
    assert!(h.shows_part("file.zip") && h.shows_part("clip.bin"));
    h.click("Add for later");
    h.until("both rows", |h| h.rows().len() == 2);
    assert!(h
        .rows()
        .iter()
        .all(|r| r.queue == edm_core::MAIN_QUEUE && r.state == State::Paused));
}

/// Paste on the list starts the one link copied at once, and not twice; several open their list.
#[test]
fn a_link_pasted_on_the_list_starts_at_once_and_several_are_picked() {
    let world = world();
    let mut h = world.harness();
    let link = world.url("file.zip");
    clip(&mut h, &format!(" {link}\n"));
    h.key("v", &["cmd"]);
    h.until("the row done", |h| {
        h.rows().iter().any(|r| r.state == State::Completed)
    });
    assert!(!h.dialog_open("Links on the clipboard"));
    h.close_dialogs();
    h.key("v", &["cmd"]);
    assert_eq!(h.rows().len(), 1, "added twice");
    h.close_dialogs();
    clip(&mut h, &format!("{link} {}", world.url("other.pdf")));
    h.key("v", &["cmd"]);
    h.until("Links on the clipboard", |h| {
        h.dialog_open("Links on the clipboard")
    });
    assert_eq!(h.rows().len(), 1);
}

/// Add links from clipboard offers an address already in the list unticked and says so.
#[test]
fn a_clipboard_link_already_listed_is_offered_unticked() {
    let world = world();
    let mut h = world.harness();
    h.add_url(&world.url("file.zip"), "Add for later");
    h.until("the row", |h| !h.rows().is_empty());
    let text = format!("{} {}", world.url("file.zip"), world.url("other.pdf"));
    clip(&mut h, &text);
    h.command("program.add_from_clipboard");
    h.until("Links on the clipboard", |h| {
        h.dialog_open("Links on the clipboard")
    });
    assert!(h.shows("Found 2 links; 1 ticked."), "{:?}", h.texts());
    assert!(h.shows_part("(already in the list)"));
    // Only the new one is added.
    h.click("Add for later");
    h.until("the new row", |h| h.rows().len() == 2);
    assert_eq!(
        h.rows()
            .iter()
            .filter(|r| r.url == world.url("file.zip"))
            .count(),
        1
    );
}

#[test]
fn the_clipboard_watcher_offers_only_new_links_and_only_when_on() {
    let world = world();
    *world.fake.clipboard.lock().unwrap() = Some(world.url("old.iso"));
    let mut h = world.harness();
    let offer = "Link on your clipboard:";
    // Each look is a second apart: two wakes a second apart look twice.
    let looked = |h: &mut Harness| {
        let at = std::time::Instant::now();
        h.until("a look at the clipboard", |_| {
            at.elapsed() > crate::platform::clipwatch::EVERY * 2
        });
    };
    clip(&mut h, &world.url("new.iso"));
    looked(&mut h);
    assert!(!h.shows(offer), "offered while off");

    // By its command: on macOS a new EDM has no toolbar Options (the app menu's Settings…).
    h.command("downloads.options");
    h.until("Options", |h| h.dialog_open("Options"));
    let watch = "Offer to download links I copy";
    // Lower on General than the window shows: scrolled to, as a person scrolls, as far as it
    // takes (Windows' General has more above it).
    h.reveal(watch);
    h.click(watch);
    h.click("Done");
    h.until("the watch on", |h| {
        h.view(|v| v.backend.settings().general.watch_clipboard)
    });
    looked(&mut h);
    assert!(!h.shows(offer), "offered what was there before");

    clip(&mut h, "just some words");
    looked(&mut h);
    assert!(!h.shows(offer));
    let fresh = world.url("fresh.iso");
    clip(&mut h, &fresh);
    h.until_shown(offer);
    assert!(h.shows_part("fresh.iso"));
    h.click("Dismiss");
    clip(&mut h, "elsewhere");
    looked(&mut h);
    clip(&mut h, &fresh);
    looked(&mut h);
    assert!(!h.shows(offer), "a dismissed link came back");
}

/// Links on the clipboard can be started at once, or not at all.
#[test]
fn links_on_the_clipboard_can_start_now_or_be_cancelled() {
    let world = world();
    let mut h = world.harness();
    clip(&mut h, &world.url("file.zip"));
    h.command("program.add_from_clipboard");
    h.until("Links on the clipboard", |h| {
        h.dialog_open("Links on the clipboard")
    });
    h.click("Cancel");
    h.until("it to close", |h| h.dialogs().is_empty());
    assert!(h.rows().is_empty());
    h.command("program.add_from_clipboard");
    h.until("Links on the clipboard", |h| {
        h.dialog_open("Links on the clipboard")
    });
    h.click("Start now");
    h.until("it to finish", finished);
}

/// Several links copied at once are all offered, through the dialog that lists them; only the
/// first was, and the rest dropped.
#[test]
fn the_clipboard_watcher_offers_every_link_copied_together() {
    let world = world();
    *world.fake.clipboard.lock().unwrap() = Some("old".into());
    let mut h = world.harness();
    h.settings_to(|s| s.general.watch_clipboard = true);
    let links = [
        world.url("file.zip"),
        world.url("other.pdf"),
        world.url("deep.pdf"),
    ];
    clip(&mut h, &links.join("\n"));
    h.until_shown("Links on your clipboard: 3");
    h.click("Download…");
    h.until("Links on the clipboard", |h| {
        h.dialog_open("Links on the clipboard")
    });
    assert!(h.shows("Found 3 links; 3 ticked."), "{:?}", h.texts());
    for name in ["file.zip", "other.pdf", "deep.pdf"] {
        assert!(h.shows_part(name), "{name} is not offered");
    }
}

/// A long link on the clipboard is cut short, and its Download and Dismiss stay in the window.
#[test]
fn the_clipboard_bar_keeps_its_buttons_in_the_window() {
    let world = world();
    *world.fake.clipboard.lock().unwrap() = Some("old".into());
    let mut h = world.harness();
    h.settings_to(|s| s.general.watch_clipboard = true);
    let long = world.url(&format!("{}.zip", "a-very-long-name".repeat(8)));
    clip(&mut h, &long);
    h.until_shown("Dismiss");
    let windows = h.call("ui.windows", serde_json::Value::Null).unwrap();
    let main = windows["main"].as_array().unwrap();
    let width = main[2].as_f64().unwrap() - main[0].as_f64().unwrap();
    let texts = h.call("ui.texts", serde_json::Value::Null).unwrap();
    for name in ["Download", "Dismiss"] {
        let right = texts["texts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["text"] == name)
            .map(|t| t["rect"][2].as_f64().unwrap())
            .unwrap_or_else(|| panic!("no {name}"));
        assert!(right <= width, "{name} ends at {right}, past {width}");
    }
}

/// At a phone's width the link copied is shown at least 90 points wide, Download and Dismiss
/// under the words (on one line it was cut to "…"); at a desktop's width all is on one line.
#[test]
fn at_a_phones_width_the_clipboard_bar_shows_the_link_with_its_buttons_under_it() {
    let world = world();
    *world.fake.clipboard.lock().unwrap() = Some("old".into());
    let mut h = world.harness();
    h.settings_to(|s| s.general.watch_clipboard = true);
    let link = world.url("fresh.iso");
    clip(&mut h, &link);
    h.until_shown("Dismiss");
    let shown = edm_desktop_base::format::shown_url(&link);
    let one_line = |h: &mut Harness| {
        let label = h.bounds_of("Link on your clipboard:");
        let button = h.bounds_of("Dismiss");
        (
            button.origin.y < label.origin.y + label.size.height,
            label,
            button,
        )
    };
    let (together, ..) = one_line(&mut h);
    assert!(
        together,
        "a desktop's window put the buttons under the link"
    );
    h.resize(412.0, 915.0);
    h.until("the phone's layout", |h| !one_line(h).0);
    let (_, _, button) = one_line(&mut h);
    let link_at = h.bounds_of(&shown);
    assert!(
        f32::from(link_at.size.width) >= 90.0,
        "the link is {:?} wide: {:?}",
        link_at.size.width,
        h.texts()
    );
    // On its words' line where the type leaves it room (macOS), else on the buttons' line under
    // them (Linux's and Windows' wider type, beside "+1 message"): never below the buttons.
    assert!(
        link_at.origin.y < button.origin.y + button.size.height,
        "the link {link_at:?} is under the buttons {button:?}"
    );
}

/// With "Take a copied link at once" on, a link copied opens its Download details with no bar
/// first, as reference A's switch does; off, it is offered as before.
#[test]
fn a_copied_link_is_taken_at_once_where_that_is_on() {
    let world = world();
    *world.fake.clipboard.lock().unwrap() = Some("nothing yet".into());
    let mut h = world.harness();
    h.settings_to(|s| {
        s.general.watch_clipboard = true;
        s.start_copied = true;
    });
    let copied = world.url("taken.iso");
    clip(&mut h, &copied);
    h.until("Download details for it", |h| {
        h.dialog_open("Download details")
    });
    assert!(h.shows_part("taken.iso"));
    assert!(!h.shows("Link on your clipboard:"), "offered, not taken");
    h.close_dialogs();
    // Copied again, it is not taken twice.
    clip(&mut h, "other words");
    let at = std::time::Instant::now();
    h.until("a look", |_| {
        at.elapsed() > crate::platform::clipwatch::EVERY * 2
    });
    clip(&mut h, &copied);
    let at = std::time::Instant::now();
    h.until("a look", |_| {
        at.elapsed() > crate::platform::clipwatch::EVERY * 2
    });
    assert!(!h.dialog_open("Download details"), "taken twice");
    // Off again: offered in the bar, as before.
    h.settings_to(|s| s.start_copied = false);
    clip(&mut h, &world.url("offered.iso"));
    h.until_shown("Link on your clipboard:");
    assert!(h.shows_part("offered.iso"));
}

/// Another app's share of several links (a phone's) offers them to tick first, adding nothing
/// unasked; one shared link is added at once.
#[test]
fn several_shared_links_are_offered_one_is_added() {
    let world = world();
    let mut h = world.harness();
    crate::platform::drops::SHARES_OFFERED.with(|s| s.set(true));
    let two = format!("{}\n{}", world.url("a.zip"), world.url("b.zip"));
    edm_desktop_base::drops::arrived(edm_desktop_base::drops::Dropped::Text(two));
    h.act(|view, cx| view.take_dropped_links(cx));
    h.until("Links shared with EDM", |h| {
        h.dialog_open("Links shared with EDM")
    });
    assert!(h.rows().is_empty(), "the shared links were added unasked");
    h.close_dialogs();
    edm_desktop_base::drops::arrived(edm_desktop_base::drops::Dropped::Text(world.url("c.zip")));
    h.act(|view, cx| view.take_dropped_links(cx));
    h.until("the one shared link added", |h| h.rows().len() == 1);
    crate::platform::drops::SHARES_OFFERED.with(|s| s.set(false));
}

/// A phone's share of a YouTube playlist opens the Playlist dialog, and of a video watched in a
/// playlist asks This video or The whole playlist, as Add URL does (B82); nothing is fetched as
/// a web page.
#[test]
fn a_shared_playlist_opens_the_playlist_dialog_or_asks() {
    let world = world();
    let mut h = world.harness();
    crate::platform::drops::SHARES_OFFERED.with(|s| s.set(true));
    let video = "https://www.youtube.com/watch?v=jNQXAC9IVRw&list=PLabc-_123&si=x1";
    edm_desktop_base::drops::arrived(edm_desktop_base::drops::Dropped::Text(video.into()));
    h.act(|view, cx| view.take_dropped_links(cx));
    h.until_shown("This video is in a playlist");
    assert!(h.rows().is_empty(), "added before it was asked");
    h.click("This video");
    h.until("Download details", |h| h.dialog_open("Download details"));
    assert!(h.rows().is_empty());
    crate::platform::drops::SHARES_OFFERED.with(|s| s.set(false));
}
