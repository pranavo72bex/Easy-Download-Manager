// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The window's colours, from the system's own appearance (light or dark,
//! followed as the person switches it), as each system's own programs are
//! drawn: macOS's window background and label colours (AppKit's), Windows
//! 11's (WinUI's Fluent colours: Mica's grey, its blue accent, Segoe's
//! black at 89%), and on Linux GNOME's (libadwaita's); under Windows' High
//! Contrast, the system's own colours. The font is the system's
//! (`.SystemUIFont`, GPUI's default).

use gpui::{rgb, rgba, Rgba, WindowAppearance};

#[derive(Clone, Copy, PartialEq)]
enum Look {
    System,
    AmoledBlack,
}

impl gpui::Global for Look {}

/// The colours a view draws with.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    /// The window's background.
    pub background: Rgba,
    /// Text: the system's label colour.
    pub text: Rgba,
    /// Secondary text: the system's secondary label colour.
    pub muted: Rgba,
    /// Every other row's background, as the system's tables stripe them.
    pub stripe: Rgba,
    /// Lines between parts of the window.
    pub separator: Rgba,
    /// The side panel's background, as a source list's.
    pub sidebar: Rgba,
    /// The chosen item's background: the system's selection colour.
    pub selection: Rgba,
    /// Text on the chosen item.
    pub on_selection: Rgba,
    /// A menu's background.
    pub menu: Rgba,
    /// What a dialog says is wrong: the system's red.
    pub warning: Rgba,
    /// A control's face: a push button's, a pop-up's.
    pub control: Rgba,
    /// A control's edge, where the system draws one (light).
    pub control_border: Rgba,
    /// A text field's inside.
    pub field: Rgba,
    /// A dialog's, a sheet's and the window's own background
    /// (`NSColor.windowBackgroundColor`); `background` is a list's.
    pub window: Rgba,
    /// The default button's face: the system's accent.
    pub accent: Rgba,
    /// Words and marks on the accent.
    pub on_accent: Rgba,
    /// Words drawn in the accent on a surface (a running download's state, a link, "+N
    /// more"): the accent's text shade, at 4.5 to 1 on the list, a stripe, a dialog and the
    /// side panel, where the fill itself may not be.
    pub accent_text: Rgba,
    /// A progress bar's fill and a switch's ON track: the accent as words read it, a graphic at
    /// 3 to 1 on every surface (WCAG 1.4.11), and left alone on a chosen row, which turns
    /// `accent_text` into the text's colour (`chosen`).
    pub bar: Rgba,
    /// Windows' High Contrast is in force: nothing is see-through, and what is chosen is the
    /// system's highlight with its own text (`chosen_soft`, `chosen`).
    pub high_contrast: bool,
    /// What is in order (an extension that has spoken to EDM): the system's
    /// green.
    pub success: Rgba,
}

impl Theme {
    /// The colours on a chosen row, drawn as Options marks its chosen page: on the soft tint of
    /// the accent (`chosen_soft`), every word and mark in the text's own colour, which reads at
    /// 4.5 to 1 there (`the_soft_choice_keeps_its_words_readable`); the secondary, the accent's
    /// and the state colours did not, every look. It was the solid selection, words all white.
    pub fn chosen(self) -> Theme {
        // Under High Contrast the row is the opaque highlight, so its words are the highlight's
        // own text, not the window's.
        let words = if self.high_contrast {
            self.on_selection
        } else {
            self.text
        };
        Theme {
            text: words,
            muted: words,
            accent_text: words,
            warning: words,
            success: words,
            selection: words,
            ..self
        }
    }

    /// Whether these are a chosen row's colours (`chosen`): there the selection is drawn in the
    /// words' own colour, which no system's palette does (it would hide what is chosen).
    pub fn is_chosen(&self) -> bool {
        self.selection == self.text && self.muted == self.text
    }

    /// The colours for the system's appearance, as this system draws them.
    /// Under Windows' High Contrast, its own colours, whatever the look
    /// (contract B45: "on every look (light, dark, high contrast)").
    pub fn for_window(window: &gpui::Window, cx: &gpui::App) -> Theme {
        let look = cx.try_global::<Look>().copied().unwrap_or(Look::System);
        Theme::of(window.appearance(), look)
    }

    #[cfg(test)]
    pub(crate) fn light_for_test() -> Theme {
        Theme::in_force(WindowAppearance::Light, Look::System, None)
    }

    fn of(appearance: WindowAppearance, look: Look) -> Theme {
        Theme::in_force(appearance, look, edm_desktop_base::contrast::system())
    }

    /// Because AMOLED Black is a dark look whatever the system's appearance.
    fn dark(look: Look, appearance: WindowAppearance) -> bool {
        matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark,
        ) || look == Look::AmoledBlack
    }

    /// The colours for `appearance`, the chosen `look`, or High Contrast's
    /// `palette` where the system has one in force.
    fn in_force(
        appearance: WindowAppearance,
        look: Look,
        palette: Option<edm_desktop_base::contrast::Palette>,
    ) -> Theme {
        if let Some(palette) = palette {
            return high_contrast(&palette);
        }
        let dark = Self::dark(look, appearance);
        let theme = match look {
            Look::System => reference(dark),
            Look::AmoledBlack => amoled(),
        };
        tint::tinted(theme, dark)
    }

    /// These colours with the system's accent where buttons and the selection take it, as the
    /// system's own programs draw them: in the light look its darker shade, in
    /// the dark look its lighter one. An accent that would leave the words on it hard to read
    /// (under 4.5 to 1) keeps EDM's own.
    #[allow(dead_code)] // the system's accent, unused while the palette is fixed
    pub fn with_accent(self, accent: &edm_desktop_base::accent::Palette, dark: bool) -> Theme {
        let [r, g, b] = if dark { accent.light1 } else { accent.dark1 };
        let shade = rgb(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b));
        let readable = |words: Rgba| words_on(words, shade) >= 4.5;
        // The same shade as words on the window's surfaces, where it reads on each; else EDM's.
        let reads_on = |surface: Rgba| words_on(shade, surface) >= 4.5;
        let accent_text = if [self.background, self.window, self.sidebar]
            .into_iter()
            .all(reads_on)
        {
            shade
        } else {
            self.accent_text
        };
        if readable(self.on_accent) && readable(self.on_selection) {
            Theme {
                accent: shade,
                selection: shade,
                accent_text,
                bar: accent_text,
                ..self
            }
        } else {
            Theme {
                accent_text,
                bar: accent_text,
                ..self
            }
        }
    }

    /// A source list's chosen entry, the side panel's place and Options' page: the accent, soft,
    /// under the entry's own words, quieter than the list's chosen row and never
    /// the filled accent of the one default button.
    pub fn chosen_soft(self) -> Rgba {
        if self.high_contrast {
            return self.selection;
        }
        // The bar's blue at a tenth: the spec's soft blue chosen fill (#EFF6FF on white); the
        // accent is now the charcoal of the default button.
        Rgba {
            a: 0.08,
            ..self.bar
        }
    }

    /// The focus ring's colour round a control: the accent, and on the
    /// default button, which is filled with the accent, the words' colour
    /// on it (the accent there was a ring no one could see).
    pub fn ring(self, on_accent: bool) -> Rgba {
        if on_accent {
            self.on_accent
        } else {
            self.accent_text
        }
    }

    /// A control's face under the pointer (`amount` 0.08) or pressed (0.16): the text's colour
    /// laid over it at that strength, so lighter on a dark window and darker on a light one, as
    /// the system's buttons answer. Laid over, not mixed toward, so a face that is
    /// itself the text's colour at some strength (white at 8% on a dark window) answers too:
    /// mixing its red, green and blue toward the text left it as it was.
    pub fn answering(self, face: Rgba, amount: f32) -> Rgba {
        let a = amount + face.a * (1.0 - amount);
        let lay = |text: f32, under: f32| (text * amount + under * face.a * (1.0 - amount)) / a;
        Rgba {
            r: lay(self.text.r, face.r),
            g: lay(self.text.g, face.g),
            b: lay(self.text.b, face.b),
            a,
        }
    }

    /// A quiet control pressed (a toolbar button, a place, a column's heading): the stripe it
    /// shows under the pointer, a step further toward the text, as a push button's press is a
    /// step past its hover.
    pub fn pressed_soft(self) -> Rgba {
        self.answering(self.stripe, 2.0 * HOVERED)
    }
}

/// Windows' close button under the pointer: its caption buttons' red.
pub const CLOSE_HOVERED: u32 = 0xc42b1c;

/// Under the pointer and pressed, as [`Theme::answering`] moves a face.
pub const HOVERED: f32 = 0.08;
/// Pressed.
pub const PRESSED: f32 = 0.16;

/// The shade over the window behind a sheet or a drawer: one for every one of them (two, 25% and
/// 32% black, said the same thing).
pub const SCRIM: u32 = 0x00000052;

/// WCAG's contrast of `words` laid over the opaque `back`.
fn words_on(words: Rgba, back: Rgba) -> f32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let on = |f: f32, b: f32| byte(f * words.a + b * (1.0 - words.a));
    edm_desktop_base::contrast::ratio(
        [
            on(words.r, back.r),
            on(words.g, back.g),
            on(words.b, back.b),
        ],
        [byte(back.r), byte(back.g), byte(back.b)],
    )
}

/// macOS's: AppKit's colours, measured on its own windows.
#[allow(dead_code)] // kept: the system looks, unused while the reference design is fixed
fn macos(dark: bool) -> Theme {
    if dark {
        Theme {
            // NSColor.windowBackgroundColor and labelColor, dark.
            background: rgb(0x1e1e1e),
            text: rgba(0xffffffd9),
            muted: rgba(0xffffff8c),
            stripe: rgba(0xffffff0a),
            separator: rgba(0xffffff1a),
            sidebar: rgb(0x262626),
            // NSColor.selectedContentBackgroundColor with the blue accent.
            selection: rgb(0x0a5fd8),
            on_selection: rgb(0xffffff),
            menu: rgb(0x2c2c2c),
            // NSColor.systemRed, dark, as macOS draws it with Increase contrast (0xff6961, which
            // read 4.0 to 1 on a dialog), lifted so a destructive button's words hold 4.5 to 1 on
            // its face under the pointer too.
            warning: rgb(0xffa8a3),
            // Measured on macOS's own dialog, dark: a push button is
            // white at 8% over the window, with no edge; a text field
            // nearly black; the window #2e2c2b (tinted by the
            // wallpaper; untinted, #2d2d2d).
            control: rgba(0xffffff14),
            control_border: rgba(0x00000000),
            field: rgb(0x1a1a1a),
            window: rgb(0x2d2d2d),
            // The selection's blue: white words on the system blue (0x007aff) read 4.0 to 1.
            accent: rgb(0x0a5fd8),
            // NSColor.systemGreen, dark.
            success: rgb(0x30d158),
            on_accent: rgb(0xffffff),
            // Words drawn in the accent on the list, a dialog or the side panel: its text shade,
            // read at 4.5 to 1 on each (`accent_text`).
            accent_text: rgb(0x409cff),
            bar: rgb(0x409cff),
            high_contrast: false,
        }
    } else {
        Theme {
            background: rgb(0xffffff),
            text: rgba(0x000000d9),
            // Darker than labelColor's secondary (50%), which read 3.8 to 1 on a dialog; WCAG's
            // 4.5 on every surface.
            muted: rgba(0x00000099),
            stripe: rgba(0x0000000a),
            separator: rgba(0x0000001a),
            sidebar: rgb(0xf0f0f0),
            selection: rgb(0x0064e1),
            on_selection: rgb(0xffffff),
            menu: rgb(0xf6f6f6),
            // NSColor.systemRed as Increase contrast draws it: the plain one read 3.0 to 1.
            warning: rgb(0xd70015),
            control: rgb(0xffffff),
            control_border: rgba(0x00000026),
            field: rgb(0xffffff),
            window: rgb(0xececec),
            // The selection's blue: white words on the system blue (0x007aff) read 4.0 to 1.
            accent: rgb(0x0064e1),
            // Darker than NSColor.systemGreen (1.9 to 1 on a dialog).
            success: rgb(0x1d7a34),
            on_accent: rgb(0xffffff),
            // Words drawn in the accent on the list, a dialog or the side panel: its text shade,
            // read at 4.5 to 1 on each (`accent_text`).
            accent_text: rgb(0x0064e1),
            bar: rgb(0x0064e1),
            high_contrast: false,
        }
    }
}

/// Windows 11's: WinUI's Fluent colours (Mica's grey under the window, a
/// list on the layer above it, the default blue accent, text in black or
/// white at Fluent's opacities).
#[allow(dead_code)] // kept: the system looks, unused while the reference design is fixed
fn windows(dark: bool) -> Theme {
    if dark {
        Theme {
            background: rgb(0x272727),
            text: rgb(0xffffff),
            muted: rgba(0xffffffc8),
            stripe: rgba(0xffffff08),
            separator: rgba(0xffffff15),
            sidebar: rgb(0x202020),
            selection: rgb(0x60cdff),
            on_selection: rgb(0x000000),
            menu: rgb(0x2c2c2c),
            warning: rgb(0xff99a4),
            control: rgba(0xffffff0f),
            control_border: rgba(0xffffff17),
            field: rgb(0x2d2d2d),
            window: rgb(0x202020),
            accent: rgb(0x60cdff),
            on_accent: rgb(0x000000),
            // Words drawn in the accent on the list, a dialog or the side panel: its text shade,
            // read at 4.5 to 1 on each (`accent_text`).
            accent_text: rgb(0x60cdff),
            bar: rgb(0x60cdff),
            high_contrast: false,
            success: rgb(0x6ccb5f),
        }
    } else {
        Theme {
            background: rgb(0xfbfbfb),
            text: rgba(0x000000e4),
            muted: rgba(0x0000009e),
            stripe: rgba(0x00000008),
            separator: rgba(0x00000014),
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
            // Words drawn in the accent on the list, a dialog or the side panel: its text shade,
            // read at 4.5 to 1 on each (`accent_text`).
            accent_text: rgb(0x005fb8),
            bar: rgb(0x005fb8),
            high_contrast: false,
            success: rgb(0x0f7b0f),
        }
    }
}

/// Windows' High Contrast, as its own programs draw under it: every
/// background the window colour, every word and line the text colour, what
/// is chosen the highlight with its own text, a button the button face,
/// nothing see-through and no stripes. Nothing is told by colour alone (a
/// state has its words, a kind its picture's shape).
fn high_contrast(p: &edm_desktop_base::contrast::Palette) -> Theme {
    let c = |[r, g, b]: edm_desktop_base::contrast::Rgb| {
        rgb(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b))
    };
    Theme {
        background: c(p.window),
        text: c(p.window_text),
        muted: c(p.window_text),
        stripe: rgba(0x00000000),
        separator: c(p.window_text),
        sidebar: c(p.window),
        selection: c(p.highlight),
        on_selection: c(p.highlight_text),
        menu: c(p.window),
        warning: c(p.window_text),
        control: c(p.button_face),
        control_border: c(p.button_text),
        field: c(p.window),
        window: c(p.window),
        accent: c(p.highlight),
        on_accent: c(p.highlight_text),
        accent_text: c(p.hotlight),
        bar: c(p.hotlight),
        high_contrast: true,
        success: c(p.window_text),
    }
}

/// GNOME's: libadwaita's colours (its window, sidebar and view colours,
/// its blue accent, its destructive red and success green).
#[allow(dead_code)] // kept: the system looks, unused while the reference design is fixed
fn gnome(dark: bool) -> Theme {
    if dark {
        Theme {
            background: rgb(0x1e1e1e),
            text: rgb(0xffffff),
            muted: rgba(0xffffffb3),
            stripe: rgba(0xffffff08),
            separator: rgba(0xffffff17),
            sidebar: rgb(0x2e2e32),
            selection: rgb(0x1c71d8),
            on_selection: rgb(0xffffff),
            menu: rgb(0x36363a),
            // Lifted from 0xff7b63 so a destructive button's words hold 4.5 to 1 under the pointer.
            warning: rgb(0xff9f8d),
            control: rgba(0xffffff1a),
            control_border: rgba(0x00000000),
            field: rgba(0xffffff1a),
            window: rgb(0x222226),
            // libadwaita's accent colour: white on its accent fill (0x3584e4) read 3.8 to 1.
            accent: rgb(0x1c71d8),
            on_accent: rgb(0xffffff),
            // Words drawn in the accent on the list, a dialog or the side panel: its text shade,
            // read at 4.5 to 1 on each (`accent_text`).
            accent_text: rgb(0x78aeed),
            bar: rgb(0x78aeed),
            high_contrast: false,
            success: rgb(0x78e9ab),
        }
    } else {
        Theme {
            background: rgb(0xffffff),
            text: rgba(0x000000cc),
            muted: rgba(0x0000008c),
            stripe: rgba(0x00000008),
            separator: rgba(0x00000017),
            sidebar: rgb(0xebebed),
            selection: rgb(0x1c71d8),
            on_selection: rgb(0xffffff),
            menu: rgb(0xffffff),
            // Darkened from 0xc01c28 for the same reason.
            warning: rgb(0xad1924),
            control: rgba(0x0000001a),
            control_border: rgba(0x00000000),
            field: rgba(0x0000000f),
            window: rgb(0xfafafb),
            // libadwaita's accent colour: white on its accent fill (0x3584e4) read 3.8 to 1.
            accent: rgb(0x1c71d8),
            on_accent: rgb(0xffffff),
            // Words drawn in the accent on the list, a dialog or the side panel: its text shade,
            // read at 4.5 to 1 on each (`accent_text`).
            accent_text: rgb(0x1866c2),
            bar: rgb(0x1866c2),
            high_contrast: false,
            // Darker than the GNOME palette's (3.9 to 1 on the side panel).
            success: rgb(0x17733a),
        }
    }
}

/// A colour of the main window's frame (its title bar, toolbar, side panel
/// and status bar): clear under Mica, so the backdrop shows through it, as
/// Windows' own apps draw theirs; the colour itself everywhere else. The
/// list, dialogs and fields stay solid to be read on.
pub fn frame(colour: Rgba) -> Rgba {
    if edm_desktop_base::mica::in_force() {
        gpui::transparent_black().into()
    } else {
        colour
    }
}

fn component_appearance(appearance: WindowAppearance, look: Look, phone: bool) -> WindowAppearance {
    if phone && look == Look::AmoledBlack {
        WindowAppearance::Dark
    } else {
        appearance
    }
}

/// Keeps component inputs in the dark palette on Android, where the platform
/// does not override the window's appearance.
pub(crate) fn sync_components(window: Option<&gpui::Window>, cx: &mut gpui::App) {
    let appearance = window.map_or_else(|| cx.window_appearance(), gpui::Window::appearance);
    let look = cx.try_global::<Look>().copied().unwrap_or(Look::System);
    gpui_component::Theme::change(
        component_appearance(appearance, look, crate::platform::ON_A_PHONE),
        None,
        cx,
    );
}

/// The look Options › General asks for: Light, Dark, or AMOLED Black
/// whatever the computer's, else the computer's (`classic` is
/// drawn as the computer's). Every window follows, as the system's own
/// setting would have it.
pub fn follow(choice: &str, cx: &mut gpui::App) {
    let look = if choice == "amoled_black" {
        Look::AmoledBlack
    } else {
        Look::System
    };
    cx.set_global(look);
    let asked = asked(choice);
    // After the update in hand: macOS tells each window of its new look at once, and a window
    // that is being updated (the main window as it opens, Options as a choice is put in force)
    // could not take it, so its look stayed the one it opened with (the maintainer,
    // 2026-12-14: "theme state is not chaging").
    cx.defer(move |cx| {
        cx.set_window_appearance(asked);
        if crate::platform::ON_A_PHONE {
            sync_components(None, cx);
        }
        cx.refresh_windows();
    });
}

/// The appearance `choice` asks for: none for the computer's own.
fn asked(choice: &str) -> Option<WindowAppearance> {
    match choice {
        "system" => None,
        "light" => Some(WindowAppearance::Light),
        "dark" | "amoled_black" => Some(WindowAppearance::Dark),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
mod tint;
pub use tint::choose as choose_accent;

/// The minimal reference design's colours
/// (`minimalist_download_manager_ui_reference_sheet.html`, the maintainer, 2026-12-13):
/// neutral greys, no blue, charcoal (light) or off-white (dark) ink as the one accent.
/// The same on every system; High Contrast still takes the system's own.
mod reference {
    use gpui::{rgba, rgb, Rgba};
    use crate::window::theme::Theme;

    pub fn amoled() -> Theme {
        Theme {
            background: rgb(0x0a0a0c),
            text: rgba(0xf2f2f3),
            muted: rgba(0xb0b0b3),
            stripe: rgb(0x111112),
            separator: rgb(0x262628),
            sidebar: rgb(0x0d0d0f),
            selection: rgb(0x1a1a1c),
            on_selection: rgba(0xf2f2f3),
            menu: rgb(0x111112),
            warning: rgba(0xff6b6b),
            control: rgb(0x1c1c1e),
            control_border: rgb(0x2c2c2e),
            field: rgb(0x18181a),
            window: rgb(0x0a0a0c),
            accent: rgba(0x1b1b6e),
            on_accent: rgba(0xf2f2f3),
            accent_text: rgba(0xf2f2f3),
            bar: rgba(0x1b1b6e),
            high_contrast: false,
            success: rgba(0x3bd97a),
        }
    }
}

/// The minimal reference design's colours (`minimalist_download_manager_ui_reference_sheet.html`,
/// the maintainer, 2026-12-13): neutral greys, no blue, charcoal (light) or off-white (dark) ink
/// as the one accent. The same on every system; High Contrast still takes the system's own.
fn reference(dark: bool) -> Theme {
    if dark {
        Theme {
            background: rgb(0x161618),
            text: rgb(0xededec),
            // Lighter than the spec's #71717A, which read 3.7 on the list.
            muted: rgb(0x8a8a93),
            stripe: rgb(0x1b1b1e),
            separator: rgb(0x27272a),
            sidebar: rgb(0x121214),
            selection: rgb(0x1e1e21),
            on_selection: rgb(0xededec),
            menu: rgb(0x1e1e21),
            // Lighter than the spec's #E57373, which read 4.40 on a hovered button.
            warning: rgb(0xf08585),
            control: rgb(0x202023),
            control_border: rgb(0x27272a),
            field: rgb(0x121214),
            window: rgb(0x161618),
            // Darker than the spec's #2F7CF6, under which white read 3.9 to 1.
            accent: rgb(0x2563eb),
            on_accent: rgb(0xffffff),
            accent_text: rgb(0x6ea8fe),
            bar: rgb(0x2b7fe0),
            high_contrast: false,
            success: rgb(0x6ee7b7),
        }
    } else {
        // The warm paper palette (the maintainer's design spec, 2026-12-14): every value is the
        // spec's hex, but for words that must read at 4.5 to 1. Secondary words take the spec's
        // secondary ink (#52525B, not its muted #787774 at 4.48); the accent's and success's
        // words their darker shades (#2383E2 read 3.88, #16A34A 3.30); bars, switches and dots
        // keep the spec's own (`bar`).
        Theme {
            background: rgb(0xffffff),
            text: rgb(0x18181b),
            muted: rgb(0x52525b),
            // A hair off the white list, or a row under the pointer showed nothing.
            stripe: rgb(0xfafaf9),
            separator: rgb(0xe8e7e4),
            sidebar: rgb(0xfbfbfa),
            selection: rgb(0xeff6ff),
            on_selection: rgb(0x18181b),
            menu: rgb(0xffffff),
            warning: rgb(0xb91c1c),
            control: rgb(0xefefed),
            control_border: rgb(0xdfdfdc),
            field: rgb(0xf7f7f5),
            window: rgb(0xffffff),
            accent: rgb(0x18181b),
            on_accent: rgb(0xffffff),
            accent_text: rgb(0x1a6bc4),
            bar: rgb(0x2b7fe0),
            high_contrast: false,
            success: rgb(0x15803d),
        }
    }
}
