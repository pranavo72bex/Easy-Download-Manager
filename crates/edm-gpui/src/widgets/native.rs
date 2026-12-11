// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The system's own measures for a dialog, in one place: AppKit's regular
//! controls (13-point text, 11 for what is said under it; a text field, a
//! push button and a pop-up all the same height), its window margins and
//! spacing, and how macOS lays out a form (labels right-aligned in a column
//! of their own, the controls in a second) and a row of buttons (the
//! default rightmost, Cancel beside it, any other action at the leading
//! side). Every dialog is built from these, so they agree with one another
//! and with the system's.

use gpui::{
    div, prelude::*, Div, Entity, FontWeight, MouseButton, Role, SharedString, Stateful,
    WindowControlArea,
};
use gpui_component::input::{Input, InputState};

use crate::widgets::space;
use crate::window::a11y::{Greyed, Told};
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// The measure each system's own dialogs use: macOS's (AppKit's, measured
/// on the system's own dialog), Windows 11's (WinUI's) or GNOME's
/// (libadwaita's), so an EDM dialog is laid out as its neighbours are.
const fn pick(macos: f32, windows: f32, gnome: f32) -> f32 {
    Each {
        macos,
        windows,
        gnome,
    }
    .here()
}

/// `phone` on a phone, where a finger is the pointer and the text is read at arm's length
/// (Android's 48 dp touch target, 14 to 16 sp body text, 16 dp margins), else `desktop`.
const fn on_a_phone(phone: f32, desktop: f32) -> f32 {
    if crate::platform::ON_A_PHONE {
        phone
    } else {
        desktop
    }
}

/// One measure for each system, each by its system's name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Each<T> {
    pub(crate) macos: T,
    pub(crate) windows: T,
    pub(crate) gnome: T,
}

impl<T: Copy> Each<T> {
    /// The same measure on every system.
    pub(crate) const fn all(same: T) -> Self {
        Each {
            macos: same,
            windows: same,
            gnome: same,
        }
    }

    /// This system's measure (GNOME's on any system but macOS and Windows).
    pub(crate) const fn here(&self) -> T {
        // A phone's layout built on a computer measures as Android's build does: GNOME's.
        if cfg!(feature = "phone-layout") {
            self.gnome
        } else if cfg!(target_os = "macos") {
            self.macos
        } else if cfg!(windows) {
            self.windows
        } else {
            self.gnome
        }
    }
}

/// The windows whose size is fixed: each asks the table below for its row
/// by name. A window whose size follows what it holds (About, a question,
/// Details, the limiter, a row's dialog) works its size out where it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WindowSize {
    /// The main window, the downloads list, on its first start.
    Main,
    /// Options.
    Options,
    /// The site grabber.
    Grabber,
    /// Links found on a page.
    Links,
    /// Links on the clipboard.
    ClipboardLinks,
    /// Add URL.
    AddUrl,
    /// Add numbered series.
    Series,
    /// A playlist's videos.
    Playlist,
    /// "Download complete".
    Complete,
    /// A download's progress.
    Progress,
    /// A download's properties.
    Properties,
    /// The scheduler.
    Scheduler,
    /// The first start's welcome.
    Welcome,
    /// View › Statistics (gaps row W15).
    Statistics,
}

impl WindowSize {
    /// The table: each window's size as it opens, width by height in
    /// points, on each system. Smaller on Windows where a laptop's screen
    /// asked for it (the maintainer); Windows' sizes are to be
    /// set again.
    pub(crate) const fn each(self) -> Each<(f32, f32)> {
        match self {
            Self::Main => Each {
                macos: (900.0, 600.0),
                windows: (840.0, 520.0),
                gnome: (900.0, 600.0),
            },
            // The list of pages beside the page (gaps row C21): 200 wider than the page was.
            Self::Options => Each {
                macos: (880.0, 600.0),
                windows: (820.0, 520.0),
                gnome: (880.0, 600.0),
            },
            Self::Grabber => Each {
                macos: (640.0, 560.0),
                windows: (600.0, 480.0),
                gnome: (640.0, 560.0),
            },
            Self::Links => Each {
                macos: (760.0, 560.0),
                windows: (680.0, 480.0),
                gnome: (760.0, 560.0),
            },
            Self::ClipboardLinks => Each::all((520.0, 300.0)),
            Self::AddUrl => Each::all((520.0, 220.0)),
            Self::Series => Each::all((520.0, 300.0)),
            Self::Playlist => Each::all((560.0, 420.0)),
            // Wide enough for a file's name beside its two buttons (unslop review): at 440 points
            // "Ubuntu-24.04-desktop.iso" was cut.
            Self::Complete => Each::all((560.0, 220.0)),
            Self::Progress => Each::all((480.0, 320.0)),
            Self::Properties => Each::all((560.0, 420.0)),
            Self::Scheduler => Each::all((720.0, 520.0)),
            Self::Welcome => Each::all((480.0, 300.0)),
            Self::Statistics => Each::all((560.0, 560.0)),
        }
    }

    /// This window's size on this system: width, height.
    pub(crate) const fn here(self) -> (f32, f32) {
        self.each().here()
    }
}

/// The system font's size for controls and labels (macOS's
/// `NSFont.systemFontSize`, WinUI's body text, GNOME's).
pub const TEXT: f32 = Metrics::built().text;
/// The small system font's size: what is said under a control, a dialog's
/// informative text (macOS's `smallSystemFontSize`, WinUI's caption).
pub const SMALL_TEXT: f32 = Metrics::built().small_text;
/// A figure that leads its window (the progress window's), and a phone's dialog's and sheet's
/// title: 1.4 times the body's (rule 4 asks 1.3 at least), the one size above the ranks (gaps
/// row E34); made by sums at each call, they were three.
pub const FIGURE_TEXT: f32 = TEXT * 1.4;
/// A check box's tick.
pub const TICK_TEXT: f32 = Metrics::built().tick_text;
/// The type ramp beyond the body and small sizes, named once so a size changed
/// here moves every place that uses it: a letter or mark inside a small round badge,
pub const MARK_TEXT: f32 = 10.0;
/// a label under a phone's navigation icon (Material's label size),
pub const CAPTION_TEXT: f32 = 12.0;
/// a heading of its own over a few lines (an empty list's),
pub const SUBTITLE_TEXT: f32 = 16.0;
/// and a window's one title (About's name).
pub const TITLE_TEXT: f32 = 20.0;
/// A number's box: one width for every count, size and limit (was 48 to 110).
pub const NUMBER_FIELD: f32 = 90.0;
/// A time's box (minutes and seconds, "4:45"): narrower, so a part's From and to stay on one
/// line in Windows' wider type, where at a number's width they wrapped.
pub const TIME_FIELD: f32 = 64.0;
/// A regular control's height: a text field, a push button, a pop-up.
pub const CONTROL: f32 = Metrics::built().control;
// A phone's control a finger's least, held where the phone's build is made.
const _: () = assert!(!crate::platform::ON_A_PHONE || CONTROL >= space::TOUCH);
/// From the window's edges to what it holds.
pub const MARGIN: f32 = Metrics::built().margin;
/// Between one row of a form and the next.
pub const ROW_GAP: f32 = Metrics::built().row_gap;
/// Between a label and its control.
pub const LABEL_GAP: f32 = 8.0;
/// Between two buttons in a row.
pub const BUTTON_GAP: f32 = pick(12.0, 8.0, 12.0);
/// Above the row of buttons.
pub const FOOTER_GAP: f32 = pick(20.0, 24.0, 18.0);
/// A push button's narrowest, so OK is not a sliver beside Cancel.
pub const BUTTON_MIN: f32 = Metrics::built().button_min;
/// A control's corners.
pub const RADIUS: f32 = Metrics::built().radius;

/// A picture's size, in points: a mark beside small words (a heading's arrow, a status mark).
pub const ICON_SMALL: f32 = 12.0;
/// A picture beside body text: a row's, a place's (each size was a bare number).
pub const ICON: f32 = 16.0;
/// A toolbar button's picture over its word.
pub const ICON_TOOL: f32 = 18.0;
/// A phone's picture (a card's button, a sheet's and the drawer's rows, Options' list): Material's
/// 24, where 20 read as 15 dp beside 16 sp words (unslop review); 20 on a computer's drop target.
pub const ICON_LARGE: f32 = Metrics::built().icon_large;

/// A dialog's body: the margins, the system's text, its rows apart.
pub fn body(theme: Theme) -> Div {
    div()
        .p(px(MARGIN))
        .flex()
        .flex_col()
        .gap(px(ROW_GAP))
        .text_size(px(TEXT))
        .text_color(theme.text)
}

/// A push button; `default` drawn as the system draws the default button
/// (Return's), in the accent colour.
pub fn button(
    id: impl Into<gpui::ElementId>,
    words: SharedString,
    default: bool,
    theme: Theme,
    screen: &Screen,
) -> Stateful<Div> {
    let face = if default { theme.accent } else { theme.control };
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(words.clone())
        // Told off to a screen reader where it is greyed (gaps row U23).
        .off_where_greyed()
        // Reached by Tab, pressed by Space or Return, its place ringed (gaps row U2).
        .tab_index(0)
        .focus_visible(move |s| s.border_2().border_color(theme.ring(default)))
        .h(px(CONTROL))
        .min_w(px(BUTTON_MIN))
        .px(px(14.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS))
        .text_size(px(TEXT))
        .whitespace_nowrap()
        // A phone's: never wider than the screen, a long name cut with "…".
        .when(crate::platform::ON_A_PHONE, |b| {
            b.max_w_full().overflow_hidden().text_ellipsis()
        })
        .when(default, |b| b.bg(theme.accent).text_color(theme.on_accent))
        .when(!default, |b| {
            b.bg(theme.control)
                .border_1()
                .border_color(theme.control_border)
        })
        // Answering the pointer: lighter or darker under it, more so pressed (gaps row U2); a
        // finger's press drawn as it lands, which `.active()` never shows on a phone (V25).
        .hover(move |s| s.bg(theme.answering(face, crate::window::theme::HOVERED)))
        .active(move |s| s.bg(theme.answering(face, crate::window::theme::PRESSED)))
        .map(|b| crate::widgets::press::first(b, RADIUS, theme))
        .child(screen.label(words))
}

/// A one-line text field, as tall as the other controls, its text 6 points
/// in, as the system's.
pub fn field(input: &Entity<InputState>, name: &'static str, theme: Theme) -> Div {
    field_if(input, name, true, theme)
}

/// A field that takes no typing while `on` is false, greyed as the
/// system greys one.
pub fn field_if(input: &Entity<InputState>, name: &'static str, on: bool, theme: Theme) -> Div {
    field_kind(input, name, on, kind::Kind::Text, theme)
}

/// [`field_if`] for a field that holds `kind` (gaps row V19): a phone shows that kind's
/// keyboard while it has the keys.
pub fn field_kind(
    input: &Entity<InputState>,
    name: &'static str,
    on: bool,
    kind: kind::Kind,
    theme: Theme,
) -> Div {
    field_drawn(input, name, on, true, theme, false).child(kind::keyboard_canvas(input, kind))
}

/// A password's field (its state `masked`), with an eye at its end that shows what was typed
/// and hides it again: a long password typed blind was retyped whole for one
/// wrong letter.
pub fn secret_field(input: &Entity<InputState>, name: &'static str, theme: Theme) -> Div {
    secret_field_if(input, name, true, theme)
}

/// [`secret_field`] taking no typing while `on` is false.
pub fn secret_field_if(
    input: &Entity<InputState>,
    name: &'static str,
    on: bool,
    theme: Theme,
) -> Div {
    field_drawn(input, name, on, true, theme, true)
        .child(kind::keyboard_canvas(input, kind::Kind::Password))
}

/// `field_if`, with the field itself not drawn where `drawn` is false: it still takes the
/// keyboard and the pointer, and something laid over it shows in its place. Linux's renderer
/// painted the field's text over a box laid on it, so both were read at once (`path_field`).
pub(super) fn field_drawn(
    input: &Entity<InputState>,
    name: &'static str,
    on: bool,
    drawn: bool,
    theme: Theme,
    secret: bool,
) -> Div {
    let field = Input::new(input)
        .aria_label(edm_desktop_base::i18n::t(name))
        .disabled(!on)
        .when(secret, Input::mask_toggle);
    let held = input.clone();
    let pressed = input.clone();
    // `Styled`'s, not the multi-line height `Input::h` sets.
    div()
        .relative()
        .w_full()
        // A press anywhere in the box takes the keyboard, as the system's
        // fields do: the field itself answers only inside its padding, and
        // a click near its left edge would type nowhere (an Options number,
        // on Linux with real input).
        .when(on, |d| {
            d.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                let focus = gpui::Focusable::focus_handle(pressed.read(cx), cx);
                window.focus(&focus, cx);
            })
        })
        .child(
            gpui::Styled::h(field, px(CONTROL))
                .text_size(px(TEXT))
                .px(px(space::S))
                .py(px(0.0))
                .rounded(px(RADIUS))
                .bg(theme.field)
                .border_color(theme.separator)
                .when(!drawn, |f| f.opacity(0.0)),
        )
        // What the field holds is on screen as a person reads it, for the
        // control port (`ui.texts`); a password's is not.
        .child(
            gpui::canvas(
                move |bounds, window, cx| {
                    let state = held.read(cx);
                    if !state.presentation().is_masked() {
                        crate::window::screen::Screens::record(
                            window,
                            cx,
                            state.value().to_string(),
                            bounds,
                        );
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
}

/// A check box and its words, as the system draws one: ticked, in the
/// accent colour with a white check mark.
pub fn checkbox(
    id: impl Into<gpui::ElementId>,
    words: SharedString,
    ticked: bool,
    theme: Theme,
    screen: &Screen,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(words.clone())
        .off_where_greyed()
        // Reached by Tab, ticked by Space, its place ringed (gaps row U2).
        .map(|c| ringed(c, theme))
        .aria_toggled(if ticked {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .flex()
        .items_center()
        // A finger's least on a phone. On a computer no least of 0: a page
        // taller than its window squeezed the rows to nothing, one over the other.
        .when(crate::platform::ON_A_PHONE, |d| d.min_h(px(space::TOUCH)))
        .gap(px(space::S))
        .child(tick_box(ticked, theme))
        // On a phone long words wrap under themselves rather than running off the screen.
        .map(|row| {
            if crate::platform::ON_A_PHONE {
                row.w_full()
                    .child(div().flex_1().min_w_0().child(screen.label(words)))
            } else {
                row.child(screen.label(words))
            }
        })
}

/// The box of a check box.
pub fn tick_box(ticked: bool, theme: Theme) -> Div {
    div()
        .size(px(on_a_phone(22.0, 14.0)))
        .flex_none()
        .rounded(px(space::CORNER_S))
        .border_1()
        .border_color(theme.muted)
        .bg(theme.field)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(TICK_TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .when(ticked, |b| {
            b.bg(theme.accent)
                .border_color(theme.accent)
                .text_color(theme.on_accent)
                .child(icon("icons/check.svg", TICK_TEXT, theme.on_accent))
        })
}

/// A row of buttons as the system lays one out: `leading` at the start (an
/// action beside the question's answer, such as Add for later), and
/// `trailing` at the end, given in macOS's order, the default last
/// (rightmost), which Windows reverses. Where the room is short the bar is
/// [`buttons_in`]'s compact one: full-width buttons stacked, the main one lowest.
pub fn buttons(leading: Vec<gpui::AnyElement>, trailing: Vec<gpui::AnyElement>) -> Div {
    // A phone's dialogs still wrap their buttons onto another line at the end, as they did: the
    // stacked bar of `buttons_in` moves every phone picture (the goldens), which a person
    // retakes before a dialog opts in (gaps row V24).
    if crate::platform::ON_A_PHONE {
        return div()
            .mt(px(FOOTER_GAP - ROW_GAP))
            .flex()
            .map(crate::window::mirror::row)
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(px(BUTTON_GAP))
            .children(leading)
            .children(trailing);
    }
    buttons_in(false, leading, trailing)
}

/// [`buttons`] for a bar that is `compact` or not: the one button bar of every dialog (gaps row
/// V24). Wide, a row at the trailing end; compact, full-width buttons one above the other, the
/// answer that goes on lowest, under the thumb, the others above it in their order. A
/// destructive action is drawn by [`destructive`] in the error colour in either.
pub fn buttons_in(
    compact: bool,
    leading: Vec<gpui::AnyElement>,
    mut trailing: Vec<gpui::AnyElement>,
) -> Div {
    // Given as macOS and GNOME order them, the default rightmost; Windows
    // puts the default first and Cancel last.
    if cfg!(windows) && !compact {
        trailing.reverse();
    }
    // Stacked where the screen has no room for them side by side (a row ran off its edge, and a
    // wrapped one left a button alone at an end): each as wide as the bar, a finger's height.
    if compact {
        // The other actions (a help button, Open) stay their own size in a line of their own
        // above the answers, which fill the bar's width.
        return div()
            .mt(px(FOOTER_GAP - ROW_GAP))
            .flex()
            .flex_col()
            .items_stretch()
            .gap(px(BUTTON_GAP))
            .when(!leading.is_empty(), |bar| {
                bar.child(
                    div()
                        .flex()
                        .map(crate::window::mirror::row)
                        .flex_wrap()
                        .items_center()
                        .gap(px(BUTTON_GAP))
                        .children(leading),
                )
            })
            .children(trailing);
    }
    // Where the window is too narrow for them in one row (Options at 400 points in Arabic, its
    // Restore defaults long), Cancel and OK go to a line of their own at the trailing edge:
    // OK ran past the window's edge.
    div()
        .mt(px(FOOTER_GAP - ROW_GAP))
        .flex()
        .map(crate::window::mirror::row)
        .flex_wrap()
        .justify_end()
        .when(crate::window::mirror::rtl(), |d| d.justify_start())
        .items_center()
        .gap_x(px(BUTTON_GAP))
        .gap_y(px(ROW_GAP))
        .child(
            div()
                .flex_grow(1.0)
                .flex()
                .map(crate::window::mirror::row)
                .items_center()
                .gap(px(LABEL_GAP))
                .children(leading),
        )
        // Cancel and OK as one: they wrap together, never one without the other.
        .child(
            div()
                .flex()
                .map(crate::window::mirror::row)
                .items_center()
                .gap(px(BUTTON_GAP))
                .children(trailing),
        )
}

/// A radio button and its words, as the system draws one: chosen, in the
/// accent colour with a white dot.
pub fn radio(
    id: impl Into<gpui::ElementId>,
    words: SharedString,
    on: bool,
    theme: Theme,
    screen: &Screen,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::RadioButton)
        .aria_label(words.clone())
        .off_where_greyed()
        // Reached by Tab, chosen by Space, its place ringed (gaps row U2); the arrows move
        // to the radio before or after it, as in the system's groups of them.
        .map(|c| ringed(c, theme))
        .on_key_down(|event: &gpui::KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            match event.keystroke.key.as_str() {
                "up" | "left" => window.focus_prev(cx),
                "down" | "right" => window.focus_next(cx),
                _ => return,
            }
            cx.stop_propagation();
        })
        .aria_toggled(if on {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .flex()
        .items_center()
        // A finger's least on a phone; on a computer no least of 0, which let a page taller
        // than its window squeeze its radios one over the other (Options › Folders).
        .when(crate::platform::ON_A_PHONE, |d| d.min_h(px(space::TOUCH)))
        .gap(px(space::S))
        .child(
            div()
                .size(px(14.0))
                .flex_none()
                .rounded_full()
                .border_1()
                .border_color(theme.muted)
                .bg(theme.field)
                .flex()
                .items_center()
                .justify_center()
                .when(on, |b| {
                    b.bg(theme.accent)
                        .border_color(theme.accent)
                        .child(div().size(px(6.0)).rounded_full().bg(theme.on_accent))
                }),
        )
        .child(screen.label(words))
}

/// A control that takes no clicks while `on` is false, drawn faded, as the
/// system greys a control it has disabled: a layer over it, made after it
/// (GPUI's hit test lets an element block only what was made before it, so
/// blocking on the wrapper itself left its own controls clickable: a greyed
/// check box still turned). The wheel still scrolls the page it is on:
/// occluded whole, a greyed control stopped Options' Advanced page short of
/// its end for a pointer resting on it. Each of EDM's controls in it is told
/// off to a screen reader too (`a11y::Greyed`, gaps row U23).
pub fn enabled<E: IntoElement>(on: bool, element: E) -> Div {
    div()
        .relative()
        .child(Greyed::new(!on, element))
        .when(!on, |d| {
            d.opacity(0.45).child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .block_mouse_except_scroll(),
            )
        })
}

/// A dialog's own way out, which its window's close button takes too, as
/// Cancel and Escape do (B42: "its close button does what Cancel does"): a
/// hand-off answered, an early download removed, a tick kept.
pub trait CloseButton: 'static + Sized {
    /// What the close button does: the dialog's Cancel, which closes it.
    fn close_button(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>);
}

/// A dialog window's root, as every EDM dialog's is: a dialog to a screen
/// reader, under its name, in the window's colour, filling its window; and
/// Escape doing what its close button does (its Cancel, B42). A dialog with
/// a default button adds Return's own; one with nothing to type in gives
/// its root a focus of its own (`track_focus`), focused as it opens, as
/// GPUI hands a key to the window's root view alone while nothing in it is
/// focused, and Escape missed a Download complete window on Linux.
pub fn dialog<V: CloseButton>(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    theme: Theme,
    cx: &gpui::Context<V>,
    window: &mut gpui::Window,
) -> Stateful<Div> {
    let label = label.into();
    let mut root = div()
        .id(id)
        .role(Role::Dialog)
        .aria_label(label.clone())
        .map(crate::window::mirror::text)
        .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                // A pop-up's sheet open closes first; the dialog with the next Escape.
                if crate::widgets::popup::close_picking_in(window, cx) {
                    return;
                }
                this.close_button(window, cx);
            }
        }))
        .size_full()
        .bg(theme.window);
    // A desktop dialog's bar head: the dialog's title with minimize, maximize (restore) and
    // close, like the home screen's top bar. On Windows the system's title bar is transparent
    // so this is the single bar; on Linux EDM draws the frame (client decorations) so this is
    // the single bar too. macOS keeps the system's title bar and is not touched here.
    if !crate::platform::ON_A_PHONE && cfg!(any(target_os = "windows", target_os = "linux")) {
        #[cfg(target_os = "linux")]
        if crate::window::decorations::drawn_here(window) {
            window.set_client_inset(px(0.0));
        }
        // The dialog's own Cancel, as Escape does: `this.close_button` needs a `&mut Context<V>`,
        // which only a listener supplies at click time.
        let view = cx.entity().downgrade();
        let on_close = move |window: &mut gpui::Window, app: &mut gpui::App| {
            let _ = view.update(app, |this, cx| this.close_button(window, cx));
        };
        let (leading, trailing) = crate::window::titlebar::dialog_window_buttons(
            theme,
            cx.button_layout(),
            window,
            on_close.clone(),
        );
        root = root.child(
            div()
                .h(px(crate::window::titlebar::height()))
                .flex_none()
                .flex()
                .items_center()
                .bg(crate::window::theme::frame(theme.sidebar))
                .border_b_1()
                .border_color(theme.separator)
                .children(leading)
                // The empty space moves the window and a double-click maximizes or restores it,
                // as the home screen's bar head does.
                .child(
                    div()
                        .h_full()
                        .flex_none()
                        .window_control_area(WindowControlArea::Drag)
                        .on_mouse_down(MouseButton::Left, |event, window, _| {
                            if event.click_count == 2 {
                                window.titlebar_double_click();
                            }
                        }),
                )
                // The dialog's name, centred in the room between the leading and trailing edges.
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(label.clone()),
                )
                .children(trailing),
        );
    }
    // A phone's dialog fills the screen with no title bar of the system's: its own top
    // bar names it, and its Back does what the close button does, as the phone's Back.
    // A column there, so what is under the bar takes the rest of the screen and scrolls.
    root = root.when(crate::platform::ON_A_PHONE, |root| {
        root.flex().flex_col().child(phone_bar(
            label,
            theme,
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| this.close_button(window, cx)),
        ))
    });
    root
}

/// What closes a window as its close button does: true where the window
/// is to go as it is (its dialog gone already).
type Closer = std::rc::Rc<dyn Fn(&mut gpui::Window, &mut gpui::App) -> bool>;

thread_local! {
    /// Each dialog window's closer, for File › Close (⌘W) as for its button.
    static CLOSERS: std::cell::RefCell<Vec<(gpui::AnyWindowHandle, Closer)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The window keys are being given to by the control port, which is not
    /// the system's key window when EDM is not in front.
    static KEYS_TO: std::cell::Cell<Option<gpui::AnyWindowHandle>> =
        const { std::cell::Cell::new(None) };
}

/// Gives the control port's keys to `window`: what they ask of "the window
/// in front" is asked of it.
pub fn keys_to<R>(window: gpui::AnyWindowHandle, give: impl FnOnce() -> R) -> R {
    KEYS_TO.with(|k| k.set(Some(window)));
    let given = give();
    KEYS_TO.with(|k| k.set(None));
    given
}

/// `view`'s window closes by the dialog's own Cancel, not by the window
/// simply going: from its close button, and from File › Close (⌘W).
pub fn close_is_cancel<V: CloseButton>(
    view: &Entity<V>,
    window: &mut gpui::Window,
    cx: &gpui::App,
) {
    let view = view.downgrade();
    let closer: Closer = std::rc::Rc::new(move |window, cx| {
        // The dialog closes itself, as its Cancel does; gone already, the
        // window closes.
        view.update(cx, |this, cx| this.close_button(window, cx))
            .is_err()
    });
    let open = cx.windows();
    let handle = window.window_handle();
    CLOSERS.with(|all| {
        let mut all = all.borrow_mut();
        all.retain(|(w, _)| open.contains(w) && *w != handle);
        all.push((handle, closer.clone()));
    });
    window.on_window_should_close(cx, move |window, cx| closer(window, cx));
}

/// The window keys are going to: the control port's ([`keys_to`]), else the system's key
/// window.
pub fn keys_window(cx: &gpui::App) -> Option<gpui::AnyWindowHandle> {
    KEYS_TO.with(|k| k.get()).or_else(|| cx.active_window())
}

/// File › Close (⌘W) on the window in front that is not the main window's
/// (which keeps its own rule): a dialog's Cancel, else the window closed.
pub fn close_front(cx: &mut gpui::App) {
    let Some(front) = keys_window(cx) else {
        return;
    };
    // Only a dialog's window: the main window keeps its own rule, and is
    // never simply closed.
    let dialog = crate::window::screen::Screens::all(cx)
        .iter()
        .any(|(w, _, dialog)| *w == front && *dialog);
    if !dialog {
        return;
    }
    let closer = CLOSERS.with(|all| {
        all.borrow()
            .iter()
            .find(|(w, _)| *w == front)
            .map(|(_, c)| c.clone())
    });
    // After the dispatch that asked: the window is busy with it until then.
    cx.defer(move |cx| {
        let _ = front.update(cx, |_, window, cx| match closer {
            Some(closer) => {
                if closer(window, cx) {
                    window.remove_window();
                }
            }
            None => window.remove_window(),
        });
    });
}

/// The system's own monospaced font, for a digest, an address or a list of
/// links: gpui-component's choice for each system (Menlo on macOS, Consolas
/// on Windows, DejaVu Sans Mono on Linux, the next installed one where that
/// is not). EDM brings no font of its own: every word on screen is in one the
/// system has, the rest in its interface font (`.SystemUIFont`).
pub fn mono(cx: &gpui::App) -> gpui::SharedString {
    gpui_component::ActiveTheme::theme(cx)
        .mono_font_family
        .clone()
}

mod destroy;
mod help;
pub mod kind;
pub mod metrics;
pub use metrics::{Metrics, Pointer, Width};
mod parts;
pub use parts::{labelled_field, Parts};
mod keys;
mod measure;
pub use help::help_button;
mod bar;
pub use bar::bar;
mod note;
mod row;
pub use row::{fact, hint_under, row};
mod path;
mod switch;
mod time;
pub use destroy::{destructive, undo_line};
pub use keys::{faced, icon, return_is_default, ringed};
pub use measure::{figures, label_width, measure_with, small_width, text_width};
pub use note::{cut, heading, hint, measured, note, says, HINT_PULL};
pub use switch::{switch, switch_inline, SWITCH_INLINE_BEFORE};
pub use time::{time_picked, time_picker, time_picker_of};
pub mod numberfield;
mod phone;
pub use path::path_field;
pub use phone::{phone_bar, phone_framed, row_short, row_wide};

#[cfg(test)]
mod tests;
