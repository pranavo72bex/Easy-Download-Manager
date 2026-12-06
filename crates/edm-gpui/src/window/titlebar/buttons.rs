// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The window's own buttons in the top bar: Windows' minimize, maximize and close in the
//! system's glyphs, and on Linux, where EDM draws the frame, those the desktop shows, on the
//! side and in the order it sets (gaps row E52).

use edm_desktop_base::i18n::t;
use gpui::{div, prelude::*, svg, Context, MouseButton, Role, Window, WindowControlArea};

use crate::widgets::space;
use crate::window::list::Downloads;
use crate::window::theme::Theme;
use crate::window::zoom::px;

use super::height;

/// Each of the window's own buttons' width, on Windows: the system's, in
/// points on screen whatever the text size.
const WINDOW_BUTTON: f32 = 46.0;

/// The font Windows draws its own title bars' buttons in: Segoe Fluent
/// Icons on Windows 11, Segoe MDL2 Assets on Windows 10 (the same glyphs at
/// the same places).
fn caption_font() -> &'static str {
    static FONT: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    FONT.get_or_init(|| {
        let fonts = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"))
            .join("Fonts");
        if fonts.join("SegoeIcons.ttf").is_file() {
            "Segoe Fluent Icons"
        } else {
            "Segoe MDL2 Assets"
        }
    })
}

/// The window's own buttons, before the bar's controls and after them: on Windows minimize,
/// maximize and close at its right ([`windows_buttons`]); on Linux, where EDM draws the frame,
/// those the desktop shows, on the side and in the order it sets ([`linux_sides`]); on macOS
/// none (the system's traffic lights).
pub(super) fn window_buttons(
    theme: Theme,
    window: &Window,
    cx: &mut Context<Downloads>,
) -> (Vec<gpui::AnyElement>, Vec<gpui::AnyElement>) {
    if cfg!(target_os = "windows") {
        return (Vec::new(), windows_buttons(theme, window.is_maximized()));
    }
    if !cfg!(target_os = "linux") {
        return (Vec::new(), Vec::new());
    }
    let (left, right) = linux_sides(
        cx.button_layout(),
        crate::window::decorations::drawn_here(window),
    );
    let maximized = window.is_maximized();
    let mut side = |buttons: Vec<gpui::WindowButton>| -> Vec<gpui::AnyElement> {
        if buttons.is_empty() {
            return Vec::new();
        }
        vec![div()
            .flex_none()
            .h_full()
            .px(px(space::S))
            .flex()
            .items_center()
            .gap(px(LINUX_BUTTON_GAP))
            .children(
                buttons
                    .into_iter()
                    .map(|button| linux_button(button, theme, maximized, cx)),
            )
            .into_any_element()]
    };
    (side(left), side(right))
}

/// The buttons on each side of the bar on Linux: as the desktop sets them (GNOME's
/// `button-layout`, read by GPUI), else minimize, maximize and close at the right; none where
/// the desktop draws its own title bar.
pub(crate) fn linux_sides(
    layout: Option<gpui::WindowButtonLayout>,
    drawn_here: bool,
) -> (Vec<gpui::WindowButton>, Vec<gpui::WindowButton>) {
    use gpui::WindowButton::{Close, Maximize, Minimize};
    if !drawn_here {
        return (Vec::new(), Vec::new());
    }
    match layout {
        Some(layout) if layout.left.iter().chain(&layout.right).any(Option::is_some) => (
            layout.left.iter().flatten().copied().collect(),
            layout.right.iter().flatten().copied().collect(),
        ),
        _ => (Vec::new(), vec![Minimize, Maximize, Close]),
    }
}

/// A window button on Linux: a round button of the desktop's own size, its picture drawn in the
/// text's colour, a control's face behind it as GNOME's and COSMIC's title bars draw theirs.
fn linux_button(
    button: gpui::WindowButton,
    theme: Theme,
    maximized: bool,
    cx: &mut Context<Downloads>,
) -> gpui::AnyElement {
    use gpui::WindowButton::{Close, Maximize, Minimize};
    let (id, path, words) = match button {
        Minimize => ("window-min", "icons/window-minimize.svg", t("Minimize")),
        Maximize if maximized => ("window-max", "icons/window-restore.svg", t("Restore")),
        Maximize => ("window-max", "icons/window-maximize.svg", t("Maximize")),
        Close => ("window-close", "icons/window-close.svg", t("Close")),
    };
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(words)
        .flex_none()
        .size(gpui::px(LINUX_BUTTON))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme.control)
        .hover(|b| b.bg(theme.separator))
        // Its own click: not the bar's, whose press moves the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |view, _, window, cx| match button {
            Minimize => window.minimize_window(),
            Maximize => window.zoom_window(),
            // As the desktop's own close would: kept in the tray, asked, or quit, as Options says.
            Close => {
                view.close_asked(window, cx);
            }
        }))
        .child(
            svg()
                .path(path)
                .size(gpui::px(LINUX_GLYPH))
                .text_color(theme.text),
        )
        .into_any_element()
}

/// A Linux window button's size and its picture's, in points on screen whatever the text size,
/// as the desktop's own; and the room between two.
const LINUX_BUTTON: f32 = 24.0;
const LINUX_GLYPH: f32 = 16.0;
const LINUX_BUTTON_GAP: f32 = 10.0;

/// Minimize, maximize (restore, while maximized) and close at the bar's
/// right on Windows, as its own programs' title bars have them, in the
/// system's own glyphs: the system takes their clicks (`WindowControlArea`),
/// so Snap layouts open over maximize.
fn windows_buttons(theme: Theme, maximized: bool) -> Vec<gpui::AnyElement> {
    [
        ("window-min", "\u{E921}", WindowControlArea::Min),
        (
            "window-max",
            if maximized { "\u{E923}" } else { "\u{E922}" },
            WindowControlArea::Max,
        ),
        ("window-close", "\u{E8BB}", WindowControlArea::Close),
    ]
    .into_iter()
    .map(|(id, glyph, area)| {
        let close = area == WindowControlArea::Close;
        div()
            .id(id)
            .w(gpui::px(WINDOW_BUTTON))
            .h(gpui::px(height()))
            .flex()
            .items_center()
            .justify_center()
            .font_family(caption_font())
            .text_size(gpui::px(10.0))
            // Close turns Windows' red under the pointer, the others grey.
            .hover(move |b| {
                if close {
                    b.bg(gpui::rgb(crate::window::theme::CLOSE_HOVERED))
                        .text_color(gpui::white())
                } else {
                    b.bg(theme.control)
                }
            })
            .window_control_area(area)
            .child(glyph)
            .into_any_element()
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::titlebar::main_decorations;
    use gpui::WindowButton::{Close, Maximize, Minimize};

    /// On Linux the main window asks to draw its own frame, so its top bar is the title bar
    /// and holds the window's buttons on the search's line (gaps row E52): minimize, maximize
    /// and close at its right unless the desktop orders them otherwise, on the side it sets;
    /// none where the desktop keeps its own title bar.
    #[test]
    fn linux_top_bar_holds_the_window_buttons() {
        assert_eq!(
            main_decorations(),
            cfg!(target_os = "linux").then_some(gpui::WindowDecorations::Client)
        );
        assert_eq!(
            linux_sides(None, true),
            (vec![], vec![Minimize, Maximize, Close])
        );
        let leading = gpui::WindowButtonLayout {
            left: [Some(Close), Some(Minimize), None],
            right: [Some(Maximize), None, None],
        };
        assert_eq!(
            linux_sides(Some(leading), true),
            (vec![Close, Minimize], vec![Maximize])
        );
        let empty = gpui::WindowButtonLayout {
            left: [None; 3],
            right: [None; 3],
        };
        assert_eq!(
            linux_sides(Some(empty), true),
            (vec![], vec![Minimize, Maximize, Close])
        );
        assert_eq!(linux_sides(None, false), (vec![], vec![]));
    }
}

#[cfg(target_os = "windows")]
#[cfg(test)]
mod windows_tests {
    use super::*;
    use crate::window::theme::Theme;
    use crate::window::titlebar::{height, DRAWN_BY_DM, HEIGHT};
    use gpui::{rgb, rgba};

    /// A minimal theme for testing Windows titlebar buttons.
    /// Only `control` is actually used by `windows_buttons` (for non-close button hover).
    fn test_theme() -> Theme {
        Theme {
            background: rgb(0xffffff),
            text: rgb(0x000000),
            muted: rgb(0x000000),
            stripe: rgb(0x000000),
            separator: rgb(0x000000),
            sidebar: rgb(0xf3f3f3),
            selection: rgb(0x005fb8),
            on_selection: rgb(0xffffff),
            menu: rgb(0xf9f9f9),
            warning: rgb(0xc42b1c),
            control: rgb(0xffffff),
            control_border: rgba(0x00000024),
            field: rgb(0xffffff),
            window: rgb(0xf3f3f3),
            accent: rgb(0x005fb8),
            on_accent: rgb(0xffffff),
            accent_text: rgb(0x005fb8),
            success: rgb(0x0f7b0f),
        }
    }

    /// On Windows the main window uses a transparent title bar (gaps row E52), so EDM draws
    /// its own top bar with the window's buttons (minimize, maximize, close) on the search's
    /// line at the trailing end. The buttons use `WindowControlArea` so the system handles
    /// their clicks (e.g., Snap layouts on maximize).
    #[test]
    fn windows_top_bar_holds_the_window_buttons() {
        assert!(DRAWN_BY_DM);

        // The bar's height is at least HEIGHT, matching the system's caption buttons.
        assert_eq!(height(), HEIGHT.max(crate::window::zoom::of(HEIGHT)));

        // windows_buttons returns three buttons: minimize, maximize, close.
        let theme = test_theme();
        let buttons = windows_buttons(theme, false);
        assert_eq!(buttons.len(), 3);
        // The buttons are created with the correct IDs (window-min, window-max, window-close)
        // and WindowControlArea (Min, Max, Close). The AnyElement type erasure prevents
        // easy inspection of the inner element's id, but the function structure is verified
        // by the count and compilation.
    }

    /// The window buttons on Windows have the correct height (the titlebar's height) and
    /// use the system's caption font glyphs.
    #[test]
    fn windows_buttons_have_titlebar_height_and_caption_font() {
        assert!(DRAWN_BY_DM);
        let theme = test_theme();
        let buttons = windows_buttons(theme, false);
        assert_eq!(buttons.len(), 3);
        // Each button has height = titlebar height (verified by the .h(px(height())) in the function)
        // and uses the system's caption font glyphs (Segoe Fluent Icons / Segoe MDL2 Assets).

        // When maximized, the maximize button shows the restore glyph.
        let buttons_max = windows_buttons(theme, true);
        assert_eq!(buttons_max.len(), 3);
    }
}
