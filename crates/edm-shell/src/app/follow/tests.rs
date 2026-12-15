// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use edm_core::youtube::{Playlist, PlaylistEntry};

use super::*;

fn video(id: &str) -> PlaylistEntry {
    PlaylistEntry {
        id: id.into(),
        title: format!("Video {id}"),
        seconds: Some(60),
        page: None,
    }
}

fn playlist(ids: &[&str]) -> Playlist {
    Playlist {
        id: "PL1".into(),
        title: "Lessons".into(),
        entries: ids.iter().map(|&id| video(id)).collect(),
        cut_short: false,
    }
}

/// A stand-in playlist followed with two videos gains a third: only the
/// third is added, for later, to the queue chosen, at the quality chosen;
/// a video the person cleared from the list is not added again.
#[test]
fn a_followed_playlist_that_gains_a_video_adds_only_that_one_to_its_queue() {
    let address = "https://www.youtube.com/playlist?list=PL1";
    let follow = following(&playlist(&["a", "b"]), address, 6, "Lessons", "720p", 1000);
    assert_eq!(follow.seen.len(), 2);
    assert_eq!(follow.title, "Lessons");
    let settings = followed(&crate::Settings::default(), follow.clone());
    assert_eq!(settings.follows, std::slice::from_ref(&follow));
    // Not due before its six hours; due after.
    assert!(due_now(&settings, 1000 + 3600).is_none());
    let (due, stamped) = due_now(&settings, 1000 + 6 * 3600).unwrap();
    assert_eq!(due, std::slice::from_ref(&follow));
    assert_eq!(stamped.follows[0].last_run, 1000 + 6 * 3600);

    // Uploads come first: the new one at the top.
    let now = playlist(&["c", "a", "b"]);
    let added = new_items(&follow, &now, &[]);
    assert_eq!(added.len(), 1, "{added:?}");
    let (url, with) = &added[0];
    assert_eq!(url, "https://www.youtube.com/watch?v=c");
    assert!(with.later);
    assert_eq!(with.queue, "Lessons");
    assert_eq!(with.quality.as_deref(), Some("720p"));

    // Followed again at the same address: kept once, not twice.
    let again = followed(
        &settings,
        Follow {
            every_hours: 1,
            ..follow.clone()
        },
    );
    assert_eq!(again.follows.len(), 1);
    assert_eq!(again.follows[0].every_hours, 1);
    assert!(unfollowed(&again, &follow.address).follows.is_empty());
}

/// A queue left empty is the main queue; an interval past a month is a month.
#[test]
fn a_follow_without_a_queue_adds_to_the_main_queue() {
    let follow = following(
        &playlist(&[]),
        "https://e.example/feed.rss",
        10_000,
        "",
        "",
        0,
    );
    assert_eq!(follow.every_hours, crate::lists::MOST_HOURS);
    let added = new_items(&follow, &playlist(&["z"]), &[]);
    assert_eq!(added[0].1.queue, edm_core::MAIN_QUEUE);
    assert_eq!(added[0].1.quality, None);
}
