// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The shape a row takes in `queue.json` and over the control protocol's
//! `queue.list`.
//!
//! The check scripts and anything driving EDM from outside read these by name
//! — `state.kind`, `state.reason`, `progress.eta.secs`. Nothing checks those
//! spellings at compile time, so the format is pinned here, where changing it
//! fails a test instead of quietly breaking whatever reads it.

use std::time::Duration;

use edm_core::{Entry, Progress, State};

fn entry(state: State) -> Entry {
    Entry {
        id: 7,
        url: "https://example.com/f.bin".into(),
        state,
        progress: Progress {
            downloaded: 512,
            total: Some(2048),
            speed: 1024.5,
            eta: Some(Duration::from_secs(90)),
            estimated: false,
        },
        filename: "f.bin".into(),
        finished_at: None,
        category: None,
        checksum: None,
        verified: false,
        disguised: None,
        kept_sha256: None,
        mirrors: 0,
        path: String::new(),
        referrer: String::new(),
        paused_by_schedule: false,
        description: String::new(),
        queue: String::new(),
        save_dir: None,
        save_name: None,
        accept_page: false,
        validator: None,
        quality: None,
        parts_dir: String::new(),
        began_in: String::new(),
        cookies: String::new(),
        cookies_once: false,
        headers: Vec::new(),
        replaces: None,
        speed_limit: 0,
        slices: 0,
        stalled: String::new(),
        fresh_link: false,
        title_hint: None,
        torrent_files: Default::default(),
        said: String::new(),
        magnet: None,
        trackers: Vec::new(),
        server: None,
        round_trip_ms: 0,
        post: None,
        posted: false,
        fail_kind: None,
        sound: None,
        span: None,
        shape: None,
        mp3: false,
        gif: false,
        delete_after: None,
        keep_no_record: false,
        accept_same: false,
        unpack: false,
    }
}

#[test]
fn a_row_carries_the_names_the_window_reads() {
    let json = serde_json::to_value(entry(State::Running)).unwrap();

    assert_eq!(json["id"], 7);
    assert_eq!(json["filename"], "f.bin");
    assert_eq!(json["url"], "https://example.com/f.bin");
    assert_eq!(json["progress"]["downloaded"], 512);
    assert_eq!(json["progress"]["total"], 2048);
}

#[test]
fn a_state_is_a_tagged_object_not_a_bare_string() {
    // Readers switch on `state.kind`; a bare string would make every such
    // comparison fail silently.
    let json = serde_json::to_value(entry(State::Running)).unwrap();
    assert_eq!(json["state"]["kind"], "running");
}

#[test]
fn a_failure_carries_its_reason_where_the_window_looks() {
    let json =
        serde_json::to_value(entry(State::Failed("the server answered 404".into()))).unwrap();

    assert_eq!(json["state"]["kind"], "failed");
    assert_eq!(json["state"]["reason"], "the server answered 404");
}

#[test]
fn every_state_spells_its_kind_in_lower_case() {
    // Readers compare against lower-case literals.
    for (state, expected) in [
        (State::Queued, "queued"),
        (State::Running, "running"),
        (State::Paused, "paused"),
        (State::Completed, "completed"),
        (State::Cancelled, "cancelled"),
    ] {
        let json = serde_json::to_value(entry(state)).unwrap();
        assert_eq!(json["state"]["kind"], expected);
    }
}

#[test]
fn an_eta_arrives_as_seconds_the_window_can_read() {
    // serde renders a Duration as { secs, nanos }; readers take `.secs`.
    let json = serde_json::to_value(entry(State::Running)).unwrap();
    assert_eq!(json["progress"]["eta"]["secs"], 90);
}

#[test]
fn an_unknown_total_or_eta_is_null_rather_than_zero() {
    /* The difference matters: zero would claim to know a total of nothing
     * where the total is not known at all. */
    let mut row = entry(State::Running);
    row.progress.total = None;
    row.progress.eta = None;

    let json = serde_json::to_value(row).unwrap();
    assert!(json["progress"]["total"].is_null());
    assert!(json["progress"]["eta"].is_null());
}
