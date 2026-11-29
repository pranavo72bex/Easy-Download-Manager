// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The main window's frame on Linux, where EDM draws it (gaps row E52, the maintainer,
//! 2026-11-29: "minimize close icon is not in same line as search icon just like in vscode"):
//! EDM's top bar is the window's title bar, as on macOS and Windows, so the desktop draws no
//! bar of its own over it. The desktop then expects the program to draw what its own frame
//! would have: a thin edge, a shadow round the window, rounded top corners, and the edges and
//! corners that resize it under the pointer. A side tiled against the screen's edge (or the
//! whole window, maximized or full screen) has none of them.
//!
//! Where the desktop keeps its own frame (KDE when it prefers to, an X11 desktop with no
//! compositor), `Window::window_decorations` says `Server` and nothing here is drawn: the
//! desktop's title bar stays, and the top bar is the row under it as before.

use gpui::{
    canvas, div, point, prelude::*, px, AnyElement, Bounds, BoxShadow, CursorStyle, Decorations,
    HitboxBehavior, MouseButton, Pixels, Point, ResizeEdge, Size, Tiling, Window,
};

use crate::window::theme::Theme;

/// How far the shadow reaches round the window, in points: the room outside the drawn window
/// that is still the program's, where the pointer resizes it.
pub const SHADOW: f32 = 10.0;

/// The window's top corners' radius, as GNOME's and COSMIC's own windows round theirs.
pub const CORNER: f32 = 10.0;

/// Whether EDM draws the window's frame and its buttons (Linux, the desktop agreeing).
pub fn drawn_here(window: &Window) -> bool {
    cfg!(target_os = "linux") && matches!(window.window_decorations(), Decorations::Client { .. })
}

/// How the sides of the window are tiled, where EDM draws its frame.
pub fn tiling(window: &Window) -> Option<Tiling> {
    match window.window_decorations() {
        Decorations::Client { tiling } if cfg!(target_os = "linux") => Some(tiling),
        _ => None,
    }
}

/// How far the window's own drawing starts from the top of the surface: the shadow's room,
/// where the top is not tiled. Where the desktop draws the frame, nothing.
pub fn top_inset(window: &Window) -> Pixels {
    match tiling(window) {
        Some(tiling) if !tiling.top => px(SHADOW),
        _ => px(0.0),
    }
}

/// Whether the window's top corners are rounded: where EDM draws the frame and neither side of
/// a top corner is tiled.
pub fn rounded_top(window: &Window) -> bool {
    tiling(window).is_some_and(|t| !t.top && !t.left && !t.right)
}

/// `content` in the frame EDM draws (Linux, client-side decorations), else `content` as it is.
pub fn framed(content: impl IntoElement, theme: Theme, window: &mut Window) -> AnyElement {
    let Some(tiling) = tiling(window) else {
        if cfg!(target_os = "linux") {
            window.set_client_inset(px(0.0));
        }
        return content.into_any_element();
    };
    window.set_client_inset(px(SHADOW));
    let shadow = px(SHADOW);
    let corner = px(CORNER);
    let round_top = !tiling.top && !tiling.left && !tiling.right;
    div()
        .id("window-frame")
        .size_full()
        .bg(gpui::transparent_black())
        .when(!tiling.top, |d| d.pt(shadow))
        .when(!tiling.bottom, |d| d.pb(shadow))
        .when(!tiling.left, |d| d.pl(shadow))
        .when(!tiling.right, |d| d.pr(shadow))
        // A press in the shadow's room resizes the window by the edge or corner under it.
        .on_mouse_down(MouseButton::Left, move |event, window, _| {
            let size = window.window_bounds().get_bounds().size;
            if let Some(edge) = edge_at(event.position, size, tiling) {
                window.start_window_resize(edge);
            }
        })
        .child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .cursor(CursorStyle::Arrow)
                .border_color(theme.separator)
                .when(!tiling.top, |d| d.border_t_1())
                .when(!tiling.bottom, |d| d.border_b_1())
                .when(!tiling.left, |d| d.border_l_1())
                .when(!tiling.right, |d| d.border_r_1())
                .when(round_top, |d| d.rounded_t(corner))
                .when(!tiling.is_tiled(), |d| {
                    d.shadow(vec![BoxShadow {
                        color: gpui::hsla(0.0, 0.0, 0.0, 0.35),
                        offset: point(px(0.0), px(1.0)),
                        blur_radius: shadow / 2.0,
                        spread_radius: px(0.0),
                        inset: false,
                    }])
                })
                // The window's own clicks are not the frame's.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(content),
        )
        // The pointer's shape over the shadow's room: the edge's or corner's resize arrows.
        .child(
            canvas(
                |_, window, _| {
                    let size = window.window_bounds().get_bounds().size;
                    window.insert_hitbox(
                        Bounds::new(point(px(0.0), px(0.0)), size),
                        HitboxBehavior::Normal,
                    )
                },
                move |_, hitbox, window, _| {
                    let size = window.window_bounds().get_bounds().size;
                    if let Some(edge) = edge_at(window.mouse_position(), size, tiling) {
                        window.set_cursor_style(cursor_of(edge), &hitbox);
                    }
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .into_any_element()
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

/// Which edge or corner of a window `size` large resizes it at `at`: within the shadow's room
/// of a side not tiled, a corner a little farther in (a corner is hard to hit at the shadow's
/// width alone). `None` inside the window.
pub fn edge_at(at: Point<Pixels>, size: Size<Pixels>, tiling: Tiling) -> Option<ResizeEdge> {
    let reach = px(SHADOW);
    let corner = px(SHADOW * 2.0);
    let near_top = !tiling.top && at.y < reach;
    let near_bottom = !tiling.bottom && at.y > size.height - reach;
    let near_left = !tiling.left && at.x < reach;
    let near_right = !tiling.right && at.x > size.width - reach;
    let top_band = !tiling.top && at.y < corner;
    let bottom_band = !tiling.bottom && at.y > size.height - corner;
    let left_band = !tiling.left && at.x < corner;
    let right_band = !tiling.right && at.x > size.width - corner;
    if (near_top || near_left) && top_band && left_band {
        Some(ResizeEdge::TopLeft)
    } else if (near_top || near_right) && top_band && right_band {
        Some(ResizeEdge::TopRight)
    } else if (near_bottom || near_left) && bottom_band && left_band {
        Some(ResizeEdge::BottomLeft)
    } else if (near_bottom || near_right) && bottom_band && right_band {
        Some(ResizeEdge::BottomRight)
    } else if near_top {
        Some(ResizeEdge::Top)
    } else if near_bottom {
        Some(ResizeEdge::Bottom)
    } else if near_left {
        Some(ResizeEdge::Left)
    } else if near_right {
        Some(ResizeEdge::Right)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    fn free() -> Tiling {
        Tiling::default()
    }

    /// The shadow's room resizes the window by the edge under the pointer, its corners by the
    /// corner; inside the window nothing does, nor a side tiled against the screen.
    #[test]
    fn the_shadow_resizes_by_its_edges_and_corners() {
        let window = size(px(800.0), px(500.0));
        let at = |x: f32, y: f32| point(px(x), px(y));
        assert_eq!(
            edge_at(at(400.0, 4.0), window, free()),
            Some(ResizeEdge::Top)
        );
        assert_eq!(
            edge_at(at(400.0, 496.0), window, free()),
            Some(ResizeEdge::Bottom)
        );
        assert_eq!(
            edge_at(at(4.0, 250.0), window, free()),
            Some(ResizeEdge::Left)
        );
        assert_eq!(
            edge_at(at(796.0, 250.0), window, free()),
            Some(ResizeEdge::Right)
        );
        assert_eq!(
            edge_at(at(4.0, 4.0), window, free()),
            Some(ResizeEdge::TopLeft)
        );
        assert_eq!(
            edge_at(at(15.0, 4.0), window, free()),
            Some(ResizeEdge::TopLeft)
        );
        assert_eq!(
            edge_at(at(796.0, 496.0), window, free()),
            Some(ResizeEdge::BottomRight)
        );
        assert_eq!(
            edge_at(at(796.0, 4.0), window, free()),
            Some(ResizeEdge::TopRight)
        );
        assert_eq!(
            edge_at(at(4.0, 496.0), window, free()),
            Some(ResizeEdge::BottomLeft)
        );
        assert_eq!(edge_at(at(400.0, 250.0), window, free()), None);
        assert_eq!(edge_at(at(400.0, 15.0), window, free()), None);
        assert_eq!(edge_at(at(400.0, 4.0), window, Tiling::tiled()), None);
        let left_tiled = Tiling {
            left: true,
            ..Tiling::default()
        };
        assert_eq!(edge_at(at(4.0, 250.0), window, left_tiled), None);
        assert_eq!(
            edge_at(at(4.0, 4.0), window, left_tiled),
            Some(ResizeEdge::Top)
        );
    }
}
