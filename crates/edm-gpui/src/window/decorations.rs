// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The main window's frame on Linux, where EDM draws it (gaps row E52, the maintainer,
//! 2026-11-29: "minimize close icon is not in same line as search icon just like in vscode"):
//! EDM's top bar is the window's title bar, as on macOS and Windows, so the desktop draws no
//! bar of its own over it. The desktop then expects the program to draw what its own frame
//! would have: a thin edge, and the edges and corners that resize the window under the pointer.
//! A side tiled against the screen's edge (or the whole window, maximized or full screen) has
//! neither.
//!
//! No shadow and no rounded corners: both need the window's surface to be see-through round
//! it, and where the graphics stack gives no see-through surface that room was drawn white
//! (the maintainer, 2026-11-29: "fix the white border around the window"). The window is drawn
//! to its edges, opaque, on every desktop and renderer; the resize handles are thin bands just
//! inside its edges.
//!
//! Where the desktop keeps its own frame (KDE when it prefers to, an X11 desktop with no
//! compositor), `Window::window_decorations` says `Server` and nothing here is drawn: the
//! desktop's title bar stays, and the top bar is the row under it as before.

use gpui::{
    div, prelude::*, px, AnyElement, CursorStyle, Decorations, MouseButton, ResizeEdge, Tiling,
    Window,
};

use crate::window::theme::Theme;

/// How deep a side's resize handle reaches into the window, in points.
const EDGE: f32 = 5.0;

/// How far a corner's handle reaches along each side, in points: a corner is hard to hit at
/// the edge's depth alone.
const CORNER: f32 = 14.0;

/// Whether EDM draws the window's frame and its buttons (Linux, the desktop agreeing).
pub fn drawn_here(window: &Window) -> bool {
    tiling(window).is_some()
}

/// How the sides of the window are tiled, where EDM draws its frame.
fn tiling(window: &Window) -> Option<Tiling> {
    match window.window_decorations() {
        Decorations::Client { tiling } if cfg!(target_os = "linux") => Some(tiling),
        _ => None,
    }
}

/// `content` in the frame EDM draws (Linux, client-side decorations), else `content` as it is.
pub fn framed(content: impl IntoElement, theme: Theme, window: &mut Window) -> AnyElement {
    let Some(tiling) = tiling(window) else {
        return content.into_any_element();
    };
    // Drawn to the surface's edges: no room outside the window for a shadow.
    window.set_client_inset(px(0.0));
    div()
        .id("window-frame")
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .border_color(theme.separator)
        .when(!tiling.top, |d| d.border_t_1())
        .when(!tiling.bottom, |d| d.border_b_1())
        .when(!tiling.left, |d| d.border_l_1())
        .when(!tiling.right, |d| d.border_r_1())
        .child(content)
        // Over the window's edges, its resize handles: drawn last, so on top of what is under.
        .children(edges(tiling).into_iter().map(handle))
        .into_any_element()
}

/// The resize handles a window tiled so has: a side not tiled, and a corner neither of whose
/// sides is.
pub fn edges(tiling: Tiling) -> Vec<ResizeEdge> {
    let (top, bottom, left, right) = (!tiling.top, !tiling.bottom, !tiling.left, !tiling.right);
    [
        (top, ResizeEdge::Top),
        (bottom, ResizeEdge::Bottom),
        (left, ResizeEdge::Left),
        (right, ResizeEdge::Right),
        (top && left, ResizeEdge::TopLeft),
        (top && right, ResizeEdge::TopRight),
        (bottom && left, ResizeEdge::BottomLeft),
        (bottom && right, ResizeEdge::BottomRight),
    ]
    .into_iter()
    .filter_map(|(free, edge)| free.then_some(edge))
    .collect()
}

/// One resize handle: a band along its side, or a square at its corner, with that edge's
/// arrows; a press resizes the window by it.
fn handle(edge: ResizeEdge) -> gpui::Div {
    let (edge_px, corner_px) = (px(EDGE), px(CORNER));
    let band = div().absolute().occlude();
    let placed = match edge {
        ResizeEdge::Top => band.top_0().left_0().right_0().h(edge_px),
        ResizeEdge::Bottom => band.bottom_0().left_0().right_0().h(edge_px),
        ResizeEdge::Left => band.left_0().top_0().bottom_0().w(edge_px),
        ResizeEdge::Right => band.right_0().top_0().bottom_0().w(edge_px),
        ResizeEdge::TopLeft => band.top_0().left_0().size(corner_px),
        ResizeEdge::TopRight => band.top_0().right_0().size(corner_px),
        ResizeEdge::BottomLeft => band.bottom_0().left_0().size(corner_px),
        ResizeEdge::BottomRight => band.bottom_0().right_0().size(corner_px),
    };
    placed
        .cursor(cursor_of(edge))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            window.start_window_resize(edge);
        })
}

/// The resize arrows for `edge`.
fn cursor_of(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A free window resizes by every side and corner; a side tiled against the screen has no
    /// handle, nor a corner on it; a maximized window has none.
    #[test]
    fn the_window_resizes_by_its_free_edges_and_corners() {
        assert_eq!(edges(Tiling::default()).len(), 8);
        assert!(edges(Tiling::tiled()).is_empty());
        let left_tiled = Tiling {
            left: true,
            ..Tiling::default()
        };
        assert_eq!(
            edges(left_tiled),
            vec![
                ResizeEdge::Top,
                ResizeEdge::Bottom,
                ResizeEdge::Right,
                ResizeEdge::TopRight,
                ResizeEdge::BottomRight,
            ]
        );
    }
}
