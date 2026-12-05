// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Where a download's server is (gaps row C11e, contract row B85): the progress window's
//! "Server" line, from the offline table of countries.

use std::net::IpAddr;
use std::sync::Arc;

use edm_core::State;

use crate::dialogs::progress::server_words;
use crate::harness::world::world;

fn table() -> edm_core::geo::GeoTable {
    edm_core::geo::GeoTable::from_gz(edm_assets::GEO_COUNTRY).expect("the shipped table reads")
}

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap()
}

/// A public address is said as its country and the farthest its round trip allows; a private
/// or loopback one, or one no country holds, says nothing; no time measured gives the country
/// alone.
#[test]
fn the_progress_window_says_the_servers_country_and_distance() {
    let table = table();
    assert_eq!(
        server_words(&table, ip("87.186.0.1"), 9).as_deref(),
        Some("Germany, within about 900 km")
    );
    assert_eq!(
        server_words(&table, ip("17.253.144.10"), 1).as_deref(),
        Some("United States, within about 100 km")
    );
    assert_eq!(
        server_words(&table, ip("87.186.0.1"), 0).as_deref(),
        Some("Germany")
    );
    for said_nothing in ["127.0.0.1", "10.0.0.8", "192.168.1.20", "::1", "fe80::1"] {
        assert_eq!(server_words(&table, ip(said_nothing), 5), None);
    }

    // In the window: a finished download whose server was seen at a German address shows the
    // line; one seen on this computer shows none.
    let world = world();
    let mut h = world.harness();
    h.view(|view| view.backend.add(&world.url("file.zip")).unwrap());
    h.until("it to finish", |h| {
        h.rows().iter().any(|r| r.state == State::Completed)
    });
    let id = h.rows()[0].id;
    h.view(|view| {
        for row in &mut view.rows {
            let entry = Arc::make_mut(row);
            entry.server = Some(ip("87.186.0.1"));
            entry.round_trip_ms = 9;
        }
    });
    h.update(|view, cx| view.show_progress(id, cx));
    h.until_shown("Germany, within about 900 km");
}
