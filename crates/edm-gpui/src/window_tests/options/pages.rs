// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' list of pages, shut and opened.

use super::*;

/// Options' list of pages shuts to a rail of its pages' pictures and opens again, as the main
/// window's side panel does; a page is chosen from the rail, and shut it stays shut.
#[test]
fn the_list_of_pages_is_shut_to_a_rail_and_opened() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    let shut = |h: &mut Harness| h.dialog(|o: &mut Options, _, _| o.pages_shut);
    open_options(&mut h);
    let open_at = h.bounds_of("Language").left();
    h.click("Collapse sidebar");
    h.until("the rail", |h| shut(h) && h.shows("Expand sidebar"));
    assert!(
        h.bounds_of("Language").left() < open_at,
        "the page has the room"
    );
    tab(&mut h, "Downloads");
    h.until_shown("Connections per file");
    ok(&mut h);
    assert!(saved_settings()["options_pages_shut"] == true, "kept");
    open_options(&mut h);
    assert!(shut(&mut h), "shut at the next opening");
    h.click("Expand sidebar");
    h.until("the list", |h| !shut(h) && h.shows("Collapse sidebar"));
    ok(&mut h);
    assert!(
        saved_settings()["options_pages_shut"] == false,
        "Done kept the old look"
    );
}
