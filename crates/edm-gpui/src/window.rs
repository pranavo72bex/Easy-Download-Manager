// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The main window: the list and its table, the bars around it, its menus, and what each wake does.

pub(crate) mod actions;
pub(crate) mod bars;
pub(crate) mod decorations;
pub(crate) mod frame;
pub(crate) mod list;
pub(crate) mod lock;
pub(crate) mod menus;
pub(crate) mod mirror;
pub(crate) mod narrow;
pub(crate) mod overlay;
pub(crate) mod placemenu;
pub(crate) mod reach;
pub(crate) mod rowmenu;
pub(crate) mod safe;
pub(crate) mod screen;
pub(crate) mod sidebar;
pub(crate) mod sizes;
pub(crate) mod statusbar;
pub(crate) mod table;
pub(crate) mod theme;
pub(crate) mod tick;
pub(crate) mod titlebar;
pub(crate) mod toolbar;
pub(crate) mod viewmenu;
pub(crate) mod zoom;

/// Moves nothing that is not needed where the system asks for less motion, asked
/// once at start, before the first window.
pub(crate) fn follow_motion(cx: &mut gpui::App) {
    apply_motion(cx, edm_desktop_base::motion::reduced());
}

/// The same, asked again whenever the window comes in front or the look changes, so a change made
/// while EDM runs is followed. The question may wait on the desktop's settings tool (`gsettings`,
/// `kreadconfig6`), so it is asked off the window's thread and the answer applied when it is in.
pub(crate) fn follow_motion_later(cx: &mut gpui::App) {
    use gpui::AppContext as _;
    let asked = cx.background_spawn(async { edm_desktop_base::motion::reduced() });
    cx.spawn(async move |cx| {
        let still = asked.await;
        cx.update(|cx| apply_motion(cx, still));
    })
    .detach();
}

fn apply_motion(cx: &mut gpui::App, still: bool) {
    cx.set_reduce_motion(still);
    table::set_still(still);
}
