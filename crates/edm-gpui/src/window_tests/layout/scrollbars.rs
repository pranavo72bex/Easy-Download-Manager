// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The list's up-and-down scroll bar dragged (gaps row U43). The sideways one along its foot has
//! nothing to move since V10: the columns left out until the rest fit, the list is never wider
//! than its window.

use gpui::{point, px};
use gpui_base::ScrollbarHandle;

use super::{add_later, in_main};
use crate::harness::world::world;
use crate::harness::Harness;

/// The list's up-and-down offset (zero at the top, negative below it) and the room it has.
fn vertical(h: &mut Harness) -> (f32, f32) {
    h.view(|view| {
        let handle = &view.list.scroll;
        (
            f32::from(ScrollbarHandle::offset(handle).y),
            f32::from(ScrollbarHandle::content_size(handle).height)
                - f32::from(ScrollbarHandle::viewport_bounds(handle).size.height),
        )
    })
}

/// More rows than a short window shows: the thumb at the top of the bar at the list's right
/// edge is taken down and the rows move with it, and taken up again they come back.
#[test]
fn the_lists_up_and_down_bar_is_dragged() {
    let world = world();
    let mut h = world.harness();
    h.resize(960.0, 420.0);
    let names = vec!["file.zip"; 16];
    add_later(&mut h, &world, &names);
    h.until("the rows drawn", |h| h.shows("file.zip"));
    let (top, room) = vertical(&mut h);
    assert_eq!(top, 0.0, "the list starts at its top");
    assert!(
        room > 100.0,
        "16 rows should run past a 420-point window: {room}"
    );

    let heading = in_main(&mut h, "File name").expect("the File name heading");
    // The bar is `Scrollbar::width()` wide at the window's right edge, below the headings; its
    // thumb is at the bar's top while the list is at its top.
    let width = f32::from(gpui_base::Scrollbar::width());
    let x = px(960.0 - width / 2.0);
    // The bar starts a header's height below the list's top; its thumb, a share of the bar as
    // long as the share of the rows in sight, is under a point 40 below the heading's foot.
    let y = heading.bottom() + px(40.0);
    // The thumb dragged 40 points moves the rows by the room they have over the room it has.
    h.drag(point(x, y), point(x, y + px(40.0)), true);
    let (down, _) = vertical(&mut h);
    assert!(down < -50.0, "a drag down moved the rows to {down}");
    // And dragged back up by as much (the thumb is under the pointer where it was let go).
    let y = y + px(40.0);
    h.drag(point(x, y), point(x, y - px(40.0)), true);
    let (up, _) = vertical(&mut h);
    assert!(
        up > down + 50.0,
        "a drag up took the rows from {down} to {up}"
    );
}
