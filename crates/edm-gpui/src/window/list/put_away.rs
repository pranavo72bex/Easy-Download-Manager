// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The main window let go while EDM is in the tray, and made again as it is shown: a hidden
//! window keeps its layers, its fonts and its glyphs, 21 of the 52 MB EDM held there. The list
//! (`Downloads`) stays, with its place, its rows chosen and its search.
//!
//! What runs in the main window (the read of the queue, the tray's choices) needs a window to
//! run in, and GPUI ends a program with none (Windows): a stand-in, a point wide and never
//! shown, is the main window meanwhile.

use super::*;

/// Where a window can be opened unseen, as the stand-in is: GPUI shows a Linux window however
/// it is asked for, so there the main window is hidden and kept.
const LETS_GO: bool = cfg!(any(target_os = "macos", windows));

/// What the stand-in holds: the list, which only the window it is drawn in keeps alive.
pub(crate) struct StandIn {
    _list: gpui::Entity<Downloads>,
}

impl gpui::Render for StandIn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        gpui::Empty
    }
}

impl Downloads {
    /// Lets the main window go after the update that asks, where it is hidden and nothing else
    /// of EDM's is open: a dialog may belong to it. Asked at each wake too (`wake`), so a login
    /// launch's window goes, and one kept for a dialog goes once that is closed.
    pub(crate) fn let_go_later(&self, cx: &mut Context<Self>) {
        if LETS_GO && self.system.hidden && !self.system.away {
            let view = cx.entity();
            cx.defer(move |cx| let_go(&view, cx));
        }
    }

    /// The main window's frame while it is let go, which the stand-in does not have.
    pub(crate) fn frame_away(&self) -> Option<gpui::Bounds<gpui::Pixels>> {
        self.system.away.then(|| self.windows.frame.get_bounds())
    }
}

fn let_go(view: &gpui::Entity<Downloads>, cx: &mut gpui::App) {
    let this = view.read(cx);
    let main = this.questions.main;
    let beside = this.windows.drop_window;
    if !this.system.hidden
        || this.system.away
        || this.questions.sheet_open
        || !this.questions.sheets.is_empty()
        || cx
            .windows()
            .iter()
            .any(|w| *w != main && Some(*w) != beside)
        || !crate::window::screen::Screens::overlays(cx).is_empty()
    {
        return;
    }
    let options = gpui::WindowOptions {
        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
            gpui::point(gpui::px(0.0), gpui::px(0.0)),
            gpui::size(gpui::px(1.0), gpui::px(1.0)),
        ))),
        titlebar: None,
        focus: false,
        show: false,
        ..Default::default()
    };
    let stand_in = match cx.open_window(options, |_, cx| {
        cx.new(|_| StandIn {
            _list: view.clone(),
        })
    }) {
        Ok(window) => window.into(),
        // Hidden and kept, then.
        Err(e) => {
            edm_core::note!(error, "edm-gpui: the window in the tray was kept: {e}");
            return;
        }
    };
    view.update(cx, |this, cx| {
        this.system.away = true;
        this.questions.main = stand_in;
        crate::window::screen::Screens::register(stand_in, this.screen.clone(), false, cx);
    });
    let _ = main.update(cx, |_, window, _| window.remove_window());
}

/// The main window made again, shown, where it was let go: as large as it was and where it was,
/// if that is still on a display. Not from inside an update of the view or of the main window.
pub(crate) fn bring_back(view: &gpui::Entity<Downloads>, cx: &mut gpui::App) {
    let this = view.read(cx);
    if !this.system.away {
        return;
    }
    let stand_in = this.questions.main;
    let kept = (this.windows.frame, this.windows.display);
    let options = crate::main_options(Some(kept), true, cx);
    let list = view.clone();
    let opened = crate::window::screen::open_main_window(cx, options, |window, cx| {
        crate::window::screen::set_title(window, edm_desktop_base::taskbar::MAIN_TITLE, cx);
        list.update(cx, |this, cx| {
            this.system.away = false;
            this.system.hidden = false;
            this.system.taskbar.new_window();
            this.questions.main = window.window_handle();
            this.list.filter = state::search_box(&this.list.filter_text, window, cx);
            opening::in_window(this, window, cx);
        });
        cx.new(|cx| gpui_component::Root::new(list, window, cx))
    });
    if let Err(e) = opened {
        edm_core::note!(error, "edm-gpui: the window could not be opened again: {e}");
        view.update(cx, |this, _| {
            this.system.hidden = true;
            this.say_failed(e.to_string());
        });
        return;
    }
    let _ = stand_in.update(cx, |_, window, _| window.remove_window());
    // What waited for the main window to be in front.
    view.update(cx, |this, cx| this.show_sheets(cx));
}
