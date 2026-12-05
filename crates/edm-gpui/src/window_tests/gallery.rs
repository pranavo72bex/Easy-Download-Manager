// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The component gallery (gaps row V26) and the controls it shows: the one button bar (V24),
//! the field with its parts (V18) and a pop-up's sheet and its search (V22).

use crate::dialogs::gallery::Gallery;
use crate::harness::world::world;
use crate::harness::{settings_file, Harness};

/// The gallery opened over the main window.
fn gallery(h: &mut Harness) {
    h.update(|_, cx| {
        crate::dialogs::gallery::open(cx);
    });
    h.until_shown("Button bar, wide");
}

/// The button bar is a row at the end where it is wide, and full-width buttons one above the
/// other, the main one lowest, where it is compact (gaps row V24).
#[test]
fn the_button_bar_is_a_row_when_wide_and_a_stack_when_compact() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    gallery(&mut h);
    let (later, cancel, ok) = (
        h.bounds_of("Add for later"),
        h.bounds_of("Cancel"),
        h.bounds_of("OK"),
    );
    assert_eq!(cancel.center().y, ok.center().y, "a row: {cancel:?} {ok:?}");
    assert_eq!(later.center().y, ok.center().y, "{later:?} {ok:?}");
    // Windows puts the default first and Cancel last; macOS, Linux and GNOME the default last.
    if cfg!(windows) {
        assert!(ok.center().x < cancel.center().x, "the default first");
    } else {
        assert!(ok.center().x > cancel.center().x, "the default last");
    }
    assert!(
        cancel.center().x > later.center().x,
        "the other action first"
    );

    let (first, back, next) = (
        h.bounds_of("Later"),
        h.bounds_of("Back"),
        h.bounds_of("Next"),
    );
    // The answers one above the other, the main one lowest, each as wide as the bar: their
    // words centred on one line. The other action keeps its size, above them at the start.
    assert!(first.center().y < back.center().y, "{first:?} {back:?}");
    assert!(back.center().y < next.center().y, "{back:?} {next:?}");
    assert!(first.center().x < next.center().x, "{first:?} {next:?}");
    assert_eq!(back.center().x, next.center().x);
    // A finger's height apart, at least.
    assert!(
        f32::from(next.center().y - back.center().y) >= crate::widgets::native::CONTROL,
        "{back:?} {next:?}"
    );
}

/// A field shows its hint under it, its error under that, and Paste while an address is empty.
#[test]
fn a_field_has_its_hint_its_error_and_paste() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    gallery(&mut h);
    let (label, hint) = (h.bounds_of("Text"), h.bounds_of("Said under the field."));
    assert!(hint.center().y > label.center().y, "{label:?} {hint:?}");
    let (number, error) = (h.bounds_of("Number"), h.bounds_of("Digits only, please."));
    assert!(error.center().y > number.center().y, "{number:?} {error:?}");
    // Paste on the empty address, at its trailing end, inside the field.
    let (empty, paste) = (h.bounds_of("Empty address"), h.bounds_of("Paste"));
    assert!(
        (f32::from(paste.center().y) - f32::from(empty.center().y)).abs() < 30.0,
        "{empty:?} {paste:?}"
    );
    assert!(paste.center().x > empty.center().x);
    // Both themes by the switch.
    let before = h.dialog(|g: &mut Gallery, _, _| g.dark_now());
    h.click("Dark");
    assert_ne!(before, h.dialog(|g: &mut Gallery, _, _| g.dark_now()));
}

/// A finger on a pop-up of more than ten choices opens them as a sheet with a search; what is
/// typed in it narrows the lines (gaps row V22).
#[test]
fn a_fingers_popup_is_a_sheet_with_a_search_over_ten_choices() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    gallery(&mut h);
    assert!(!h.shows("Lima"), "the choices wait in the pop-up");
    let (window, at) = h.finger_down("Alpha");
    h.finger_up(window, at);
    h.until_shown("Lima");
    assert!(h.shows("Bravo"), "{:?}", h.texts());
    h.type_text("ki");
    h.until("the list narrowed", |h| !h.shows("Bravo"));
    assert!(h.shows("Kilo"), "{:?}", h.texts());
}
