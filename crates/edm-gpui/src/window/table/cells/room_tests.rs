// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

fn row(state: State) -> Entry {
    serde_json::from_value(serde_json::json!({
        "id": 1,
        "url": "http://e.com/f",
        "state": serde_json::to_value(state).unwrap(),
        "progress": {
            "downloaded": 80, "total": 1000, "speed": 785_000.0,
            "eta": {"secs": 58, "nanos": 0},
        },
        "filename": "f",
    }))
    .unwrap()
}

/// A waiting, stopped or failed row's Time left and Transfer rate say nothing, so its Status
/// words may use their room ("Waiting for Start qu…" was cut beside two empty cells); a running
/// row's cells are full, so it borrows none (ui-design rule 7).
#[test]
fn status_borrows_only_the_empty_cells_after_it() {
    let columns = [
        Column::Name,
        Column::Size,
        Column::Status,
        Column::TimeLeft,
        Column::Rate,
    ];
    let (widths, whens) = (Widths::new(), format::Whens::default());
    let room = |state| room_after_status(&columns, &row(state), &widths, &whens);
    let both =
        width_of(Column::TimeLeft, &widths).unwrap() + width_of(Column::Rate, &widths).unwrap();
    assert_eq!(room(State::Queued), both);
    assert_eq!(room(State::Paused), both);
    assert_eq!(room(State::Failed("x".into())), both);
    assert_eq!(room(State::Running), 0.0);
}

/// Which states borrow room is decided in one place; every state is on one side of it.
#[test]
fn status_borrows_room_for_exactly_the_states_that_say_nothing_beside_it() {
    for (state, borrows) in [
        (State::Queued, true),
        (State::Paused, true),
        (State::Cancelled, true),
        (State::Failed("x".into()), true),
        (State::Running, false),
        (State::Completed, false),
    ] {
        assert_eq!(borrows_room(&state), borrows, "{state:?}");
    }
}
