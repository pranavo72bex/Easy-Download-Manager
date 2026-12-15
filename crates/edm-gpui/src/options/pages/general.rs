// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' General page, its sections in the page's order, each adding its
//! rows under the one before.

use super::*;

pub(super) fn general(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    let s = o.draft.clone();
    language(p, &s);
    appearance(o, p, window, cx, &s);
    accent(p, cx, &s);
    // The menus, off at first (the maintainer, 2026-12-14: "keep it minimilist interface by
    // default"); a phone has none.
    if !crate::platform::ON_A_PHONE {
        check(
            p,
            cx,
            "show-menus",
            t("Show menu bar"),
            s.show_menus,
            true,
            |s| s.show_menus = !s.show_menus,
        );
    }
    starting(p, cx, &s);
    // Not on a phone, whose notifications play its own sound and where EDM has no player of its
    // own for one.
    if !crate::platform::ON_A_PHONE {
        sounds(o, p, window, cx, &s);
    }
    backdrop(p, cx, &s);
    pop_ups(p, cx, &s);
    keeping(p, cx, &s);
    the_list(p, cx, &s);
    settings_file(p, cx);
}

/// The language the windows speak.
fn language(p: &mut Page, s: &Settings) {
    let (theme, screen) = (p.theme, p.screen.clone());
    let languages: Vec<SharedString> = edm_desktop_base::i18n::LANGUAGES
        .iter()
        .map(|(_, name)| SharedString::from(*name))
        .collect();
    let now = edm_desktop_base::i18n::chosen(&s.general.language);
    let at = edm_desktop_base::i18n::LANGUAGES
        .iter()
        .position(|(code, _)| *code == now);
    p.section(t("Appearance & Language"));
    p.setting(
        t("Language"),
        true,
        popup::button(
            "language",
            edm_desktop_base::i18n::name_of(now).into(),
            languages,
            at,
            theme,
            &screen,
        ),
    );
}

/// Appearance: the theme and the text size's slider.
fn appearance(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
    s: &Settings,
) {
    let (theme, screen) = (p.theme, p.screen.clone());
    let theme_words = |word: &str| {
        options::THEMES
            .iter()
            .find(|(w, _)| *w == word)
            .map(|(_, words)| t(words))
            .unwrap_or_else(|| t("Auto"))
    };
    // A phone's own words for following its dark theme.
    let theme_words = move |word: &str| {
        if crate::platform::ON_A_PHONE && word == "system" {
            t("Auto")
        } else {
            theme_words(word)
        }
    };
    p.setting(
        t("Theme"),
        true,
        popup::button(
            "theme",
            theme_words(&s.general.theme).into(),
            THEMES.iter().map(|w| theme_words(w).into()).collect(),
            THEMES.iter().position(|w| *w == s.general.theme),
            theme,
            &screen,
        ),
    );
    // The window's scale, a slider of stops (60, 80, 100 and 120 percent, the
    // maintainer's word; 150 and 200 for a person who needs them, gaps row E12), the one View › Larger
    // and Smaller and Ctrl (⌘) with + and − also step: it shows the scale in
    // force, a choice takes effect at once in every window, and it is kept
    // whatever OK or Cancel. Each stop's
    // percentage under the track picks it too, for the keyboard's and a
    // script's click.
    let slider = o.scale_slider(window, cx);
    let now = crate::window::zoom::factor();
    let sizes = edm_shell::settings::TEXT_SIZE;
    let stops = sizes.stops.iter().enumerate().map(|(i, stop)| {
        let stop = *stop;
        let on = sizes.index(now) == i;
        div()
            .id(("scale-stop", i))
            .map(|c| crate::widgets::native::ringed(c, theme))
            .role(gpui::Role::Button)
            // Centred under where the slider's thumb stands at this stop.
            .absolute()
            .top_0()
            .left(px(
                SCALE_WIDTH * i as f32 / (sizes.stops.len() - 1) as f32 - STOP_WIDTH / 2.0
            ))
            .w(px(STOP_WIDTH))
            .flex()
            .justify_center()
            .when(crate::platform::ON_A_PHONE, |c| {
                c.h(px(crate::widgets::space::TOUCH))
                    .items_center()
                    .text_size(px(native::TEXT))
            })
            .text_size(px(native::SMALL_TEXT))
            .text_color(if on { theme.text } else { theme.muted })
            .child(screen.label(edm_desktop_base::i18n::tf("{}%", &[&sizes.percent(stop)])))
            .on_click(cx.listener(move |o, _, _, cx| o.pick_scale(stop, cx)))
    });
    p.wide_setting(
        t("Text size"),
        true,
        div()
            .flex()
            // The percentage level with the slider's line, not with the middle of the line and
            // its stops' words under it (it stood under the line), a phone's and a computer's.
            .items_start()
            // Room for the end stops' percentages, which stand half outside
            // the track.
            .gap(px(STOP_WIDTH / 2.0))
            .child(
                div()
                    .ml(px(STOP_WIDTH / 2.0 - native::LABEL_GAP))
                    .w(px(SCALE_WIDTH))
                    .flex()
                    .flex_col()
                    .gap(px(space::XXS))
                    .child(
                        gpui_component::slider::Slider::new(&slider)
                            // The size with its name: the slider's own value is its stop's
                            // place (0 to 5), not the size.
                            .accessibility_label(format!(
                                "{} {}",
                                t("Text size"),
                                edm_desktop_base::i18n::tf("{}%", &[&sizes.percent(now)])
                            ))
                            // EDM's own colours, as its switches and buttons have them: the
                            // component's theme drew a white bar and a black knob.
                            .bg(theme.bar)
                            .text_color(theme.on_accent),
                    )
                    .child(
                        div()
                            .relative()
                            .h(px(if crate::platform::ON_A_PHONE {
                                crate::widgets::space::TOUCH
                            } else {
                                native::SMALL_TEXT * 1.5
                            }))
                            .children(stops),
                    ),
            )
            .child(
                div()
                    .min_w(px(STOP_WIDTH))
                    // As tall as the slider's track (`Slider`'s own, in the rem its widgets
                    // are sized in), its words in the middle: level with the line.
                    .h(gpui::rems(SLIDER_ROW))
                    .flex()
                    .items_center()
                    .child(screen.label(edm_desktop_base::i18n::tf("{}%", &[&sizes.percent(now)]))),
            ),
    );
}

/// Starting and updating: signing in, closing the window, an address
/// already listed, who may control EDM, and updates.
fn starting(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    p.section(t("Starting and updating"));
    // Signing in and closing the window are a computer's: a phone starts EDM when asked and
    // keeps it while a download runs.
    if crate::platform::ON_A_PHONE {
        phone_lock(p, cx, s);
    } else {
        desktop_starting(p, cx, s);
    }
    starting_rest(p, cx, s);
}

/// Lock EDM, on a phone (gaps row H19): its window asks for the phone's own screen lock on
/// opening, and is blank in the recent apps.
fn phone_lock(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    check(
        p,
        cx,
        "lock-edm",
        t("Lock EDM"),
        s.general.lock_edm,
        true,
        |s| s.general.lock_edm = !s.general.lock_edm,
    );
    p.hint(t(
        "EDM asks for your phone’s fingerprint, face, pattern or PIN when it opens, and shows nothing in the recent apps. A phone with no screen lock set leaves EDM open.",
    ));
}

/// Signing in and closing the window, on a computer.
fn desktop_starting(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    let (theme, screen) = (p.theme, p.screen.clone());
    check(
        p,
        cx,
        "start-on-login",
        t("Open at sign-in"),
        s.general.start_on_login,
        true,
        |s| s.general.start_on_login = !s.general.start_on_login,
    );
    let close_words = [t("Ask me"), t("Keep running in the tray"), t("Exit EDM")];
    let close_at = ON_CLOSE
        .iter()
        .position(|w| *w == s.general.on_close)
        .unwrap_or(0);
    p.setting(
        t("On close"),
        true,
        popup::button(
            "on-close",
            close_words[close_at].into(),
            close_words.iter().map(|w| SharedString::from(*w)).collect(),
            Some(close_at),
            theme,
            &screen,
        ),
    );
}

/// An address already listed, the same file already here, who may control EDM, and updates.
fn starting_rest(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    let (theme, screen) = (p.theme, p.screen.clone());
    // What a caught or typed address already in the list does, asked once
    // and remembered from the question's tick: undone here.
    let duplicate_words = [
        t("Ask me"),
        t("Show it"),
        t("Download again"),
        t("Replace the old file"),
    ];
    let duplicate_at = DUPLICATE
        .iter()
        .position(|w| *w == s.duplicate_choice)
        .unwrap_or(0);
    p.setting(
        t("Address already added"),
        true,
        popup::button(
            "duplicate",
            duplicate_words[duplicate_at].into(),
            duplicate_words
                .iter()
                .map(|w| SharedString::from(*w))
                .collect(),
            Some(duplicate_at),
            theme,
            &screen,
        ),
    );
    // The same file as one already here, from another address or in the folder (gaps row
    // W18): asked, and remembered from the question's tick; undone here.
    let same_words = [t("Ask me"), t("Show it"), t("Download again")];
    let same_at = SAME_FILE
        .iter()
        .position(|w| *w == s.same_file_choice)
        .unwrap_or(0);
    p.setting(
        t("File already exists"),
        true,
        popup::button(
            "same-file",
            same_words[same_at].into(),
            same_words.iter().map(|w| SharedString::from(*w)).collect(),
            Some(same_at),
            theme,
            &screen,
        ),
    );
    // Not on a phone, whose app its store or its APK updates.
    if !crate::platform::ON_A_PHONE {
        check(
            p,
            cx,
            "check-updates",
            t("Check for updates weekly"),
            s.general.check_updates,
            true,
            |s| s.general.check_updates = !s.general.check_updates,
        );
    }
}

/// Sounds: when one plays, and a file of one's own for each event.
fn sounds(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
    s: &Settings,
) {
    p.section(t("Sounds"));
    check(
        p,
        cx,
        "sound-complete",
        t("Play a sound when a download finishes"),
        s.general.sound_on_complete,
        true,
        |s| s.general.sound_on_complete = !s.general.sound_on_complete,
    );
    check(
        p,
        cx,
        "sound-failure",
        t("Play a sound when a download fails"),
        s.general.sound_on_failure,
        true,
        |s| s.general.sound_on_failure = !s.general.sound_on_failure,
    );
    // A sound of one's own for each event, as reference A offers: empty
    // keeps the system's.
    p.note(t(
        "A sound file of your own for each, or empty for the usual sound (.wav).",
    ));
    for (n, event) in options::SOUND_EVENTS.iter().enumerate() {
        let key = format!("sounds.{event}");
        let path = s.sounds.get(*event).cloned().unwrap_or_default();
        let field = input(
            o,
            window,
            cx,
            &key,
            // The field's name in English: the field translates its own name, and the
            // translated words asked for again were reported as missing from every catalog.
            sound_english(event),
            260.0,
            true,
            false,
            {
                let path = path.clone();
                move |_| path
            },
        );
        let chosen_key = key.clone();
        let choose = button(p, ("sound-choose", n), t("Choose…")).on_click(cx.listener(
            move |_, _, _, cx| {
                let chosen_key = chosen_key.clone();
                crate::platform::services::ask_then(
                    crate::platform::services::Asked {
                        filter: Some(("WAV", &["wav"])),
                        ..Default::default()
                    },
                    cx,
                    move |o: &mut Options, file, cx| {
                        o.put(&chosen_key, &file.display().to_string());
                        o.forget_field(&chosen_key);
                        cx.notify();
                    },
                );
            },
        ));
        let has = !path.trim().is_empty();
        let play = native::enabled(
            has,
            button(p, ("sound-play", n), t("Play")).on_click(cx.listener(move |o, _, _, cx| {
                o.play(path.trim(), cx);
            })),
        );
        p.labelled(
            options::sound_words(event),
            true,
            div()
                .flex()
                .items_center()
                .gap(px(native::LABEL_GAP))
                .child(field)
                .child(choose)
                .child(play),
        );
    }
}

/// The Mica backdrop's switch, under the sounds.
fn backdrop(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    // Offered only where it can be drawn: Windows 11 22H2 and later. From
    // EDM's next start, as the window is made see-through when it opens
    // (gaps row G11).
    if edm_desktop_base::mica::possible() {
        check(
            p,
            cx,
            "mica",
            t("Use the Mica backdrop"),
            s.general.mica,
            true,
            |s| s.general.mica = !s.general.mica,
        );
        p.hint(t(
            "Lets the desktop show faintly through the window, as Windows’ own apps do.",
        ));
    }
}

/// The windows a download may open on a computer: its progress as it starts, and Download complete.
fn pop_up_windows(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    check(
        p,
        cx,
        "show-progress",
        t("Show progress when a download starts"),
        s.general.show_progress,
        true,
        |s| s.general.show_progress = !s.general.show_progress,
    );
    p.hint(t(
        "Off: press Details on a download’s row to open its progress.",
    ));
    check(
        p,
        cx,
        "show-complete",
        t("Show a message when a download finishes"),
        s.general.show_complete,
        true,
        |s| s.general.show_complete = !s.general.show_complete,
    );
}

/// Pop-ups: progress, a finished download, copied links, and the questions
/// before a download starts.
fn pop_ups(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    p.section(t("Pop-ups"));
    // A phone shows a download's progress in its notification, and never opens these two
    // windows (`list/adding.rs`, `list/complete.rs`; gaps row N24).
    if !crate::platform::ON_A_PHONE {
        pop_up_windows(p, cx, s);
    }
    check(
        p,
        cx,
        "watch-clipboard",
        t("Offer to download links I copy"),
        s.general.watch_clipboard,
        true,
        |s| s.general.watch_clipboard = !s.general.watch_clipboard,
    );
    p.hint(t(
        "EDM looks at what you copy and offers to download any link.",
    ));
    check(
        p,
        cx,
        "start-copied",
        t("Take a copied link at once, without offering it first"),
        s.start_copied,
        s.general.watch_clipboard,
        |s| s.start_copied = !s.start_copied,
    );
    check(
        p,
        cx,
        "ask-panel",
        t("Ask where to save videos"),
        s.general.ask_panel_downloads,
        true,
        |s| s.general.ask_panel_downloads = !s.general.ask_panel_downloads,
    );
    p.hint(t(
        "Shows Download details before a video from a page starts.",
    ));
    // Not on a phone, where no browser extension hands EDM a download.
    if !crate::platform::ON_A_PHONE {
        check(
            p,
            cx,
            "ask-caught",
            t("Ask where to save browser downloads"),
            s.general.ask_caught_downloads,
            true,
            |s| s.general.ask_caught_downloads = !s.general.ask_caught_downloads,
        );
        p.hint(t(
            "Shows Download details before a download from your browser starts.",
        ));
    }
    // Reference A's "start downloading while the dialog is open".
    check(
        p,
        cx,
        "start-while-asking",
        t("Start downloading while Download details is open"),
        s.start_while_asking,
        true,
        |s| s.start_while_asking = !s.start_while_asking,
    );
    p.hint(t(
        "The file is fetched while you choose where it goes; Start now puts it there, Cancel removes it.",
    ));
    check(
        p,
        cx,
        "offer-new-link",
        t("Offer a new link when a download’s link has expired"),
        s.general.offer_new_link,
        true,
        |s| s.general.offer_new_link = !s.general.offer_new_link,
    );
    p.hint(t(
        "Asks you to click the file again on its page, to get a link that works.",
    ));
}

/// Adding and keeping files: the server's dates.
fn keeping(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    p.section(t("Adding and keeping files"));
    check(
        p,
        cx,
        "server-dates",
        t("Keep the file’s date from the server"),
        s.general.server_dates,
        true,
        |s| s.general.server_dates = !s.general.server_dates,
    );
    p.hint(t(
        "A saved file gets the date the website gives it, not today’s.",
    ));
}

/// The list: what double-clicking a download does.
fn the_list(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    let (theme, screen) = (p.theme, p.screen.clone());
    p.section(t("The list"));
    // A phone's card is tapped, not double-clicked: what it does there is the same setting.
    p.words(if crate::platform::ON_A_PHONE {
        t("Tapping a download")
    } else {
        t("Double-clicking a download")
    });
    for (word, words) in [
        ("properties", t("shows its properties")),
        ("open", t("opens the file")),
        ("folder", t("opens its folder")),
    ] {
        let radio = native::radio(
            SharedString::from(format!("double-{word}")),
            words.into(),
            s.general.double_click == word,
            theme,
            &screen,
        )
        .on_click(cx.listener(move |o, _, _, cx| {
            o.draft.general.double_click = word.to_string();
            cx.notify();
        }));
        p.add(radio);
    }
}

/// Settings file: saving the settings to a file and loading them back.
fn settings_file(p: &mut Page, cx: &mut Context<Options>) {
    // Settings to carry to another computer, never with a password; read
    // back in, they wait here for OK.
    p.section(t("Settings file"));
    let save = button(p, "settings-save", t("Save settings to a file…")).on_click(cx.listener(
        |o, _, _, cx| {
            o.choose_file(true, "edm-settings.json", cx, |o, path, cx| {
                o.says = Some(
                    match std::fs::write(&path, o.draft.exported()) {
                        Ok(()) => tf("Saved to {}, without any password.", &[&path.display()]),
                        Err(e) => tf("{} couldn’t be written: {}", &[&path.display(), &e]),
                    }
                    .into(),
                );
                cx.notify();
            });
        },
    ));
    let load = button(p, "settings-load", t("Load settings from a file…")).on_click(cx.listener(
        |o, _, _, cx| {
            o.choose_file(false, "edm-settings.json", cx, |o, path, cx| {
                let read = std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|text| o.draft.imported(&text));
                o.says = Some(
                    match read {
                        Ok(read) => {
                            o.draft = read;
                            o.retype();
                            t("Loaded. Look them over, then OK to use them.").to_string()
                        }
                        Err(e) => tf("{} couldn’t be read: {}", &[&path.display(), &e]),
                    }
                    .into(),
                );
                cx.notify();
            });
        },
    ));
    p.add(
        div()
            .flex()
            .flex_wrap()
            .gap(px(native::LABEL_GAP))
            .child(save)
            .child(load),
    );
}

/// A swatch's side, and the ring round the one chosen, in points.
const SWATCH: f32 = if crate::platform::ON_A_PHONE {
    32.0
} else {
    20.0
};
const SWATCH_RING: f32 = 2.0;

/// Color: macOS's row of accent swatches (the maintainer, 2026-12-14: "add colors as well"),
/// Multicolor first, EDM's own, drawn as four colours; the one chosen ringed and named under.
fn accent(p: &mut Page, cx: &mut Context<Options>, s: &Settings) {
    let theme = p.theme;
    let chosen = s.general.accent.clone();
    let swatches =
        edm_shell::settings::ACCENTS
            .iter()
            .enumerate()
            .map(|(i, (name, words, colour))| {
                let on = *name == chosen;
                let name = name.to_string();
                let face = if i == 0 {
                    // Multicolor: four pie quarters painted as paths; rounded quarter divs
                    // had their radius clamped to half their side and read as a square.
                    div().size(px(SWATCH)).child(
                        gpui::canvas(
                            |_, _, _| {},
                            |b, _, window, _| {
                                let r = b.size.width.min(b.size.height) / 2.0;
                                let c = b.center();
                                let at = |x: f32, y: f32| gpui::point(c.x + r * x, c.y + r * y);
                                let quarters = [
                                    (0xe5484d, at(-1.0, 0.0), at(0.0, -1.0)),
                                    (0xf5c400, at(0.0, -1.0), at(1.0, 0.0)),
                                    (0x3fb950, at(1.0, 0.0), at(0.0, 1.0)),
                                    (0x007aff, at(0.0, 1.0), at(-1.0, 0.0)),
                                ];
                                for (colour, from, to) in quarters {
                                    let mut path = gpui::PathBuilder::fill();
                                    path.move_to(c);
                                    path.line_to(from);
                                    path.arc_to(gpui::point(r, r), px(0.), false, true, to);
                                    path.close();
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, gpui::rgb(colour));
                                    }
                                }
                            },
                        )
                        .size_full(),
                    )
                } else {
                    div().size_full().rounded_full().bg(gpui::rgb(*colour))
                };
                div()
                    .id(("accent", i))
                    .role(gpui::Role::RadioButton)
                    .aria_label(accent_word(words))
                    .aria_selected(on)
                    .flex_none()
                    .size(px(SWATCH + 2.0 * (SWATCH_RING + SWATCH_RING)))
                    .p(px(SWATCH_RING))
                    .rounded_full()
                    .border(px(SWATCH_RING))
                    .border_color(if on {
                        theme.bar
                    } else {
                        gpui::transparent_black().into()
                    })
                    .cursor_pointer()
                    .tooltip({
                        let words = accent_word(words);
                        move |window, cx| {
                            gpui_component::tooltip::Tooltip::new(words).build(window, cx)
                        }
                    })
                    .on_click(cx.listener(move |o, _, _, cx| {
                        o.draft.general.accent = name.clone();
                        cx.notify();
                    }))
                    .child(face)
            });
    let words = edm_shell::settings::ACCENTS
        .iter()
        .find(|(name, _, _)| *name == chosen)
        .map_or("Multicolor", |(_, words, _)| words);
    let screen = p.screen.clone();
    p.wide_setting(
        t("Color"),
        true,
        div()
            .flex()
            .flex_col()
            .map(|d| {
                if crate::platform::ON_A_PHONE {
                    d.items_center()
                } else {
                    d.items_end()
                }
            })
            .gap(px(space::XXS))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(if crate::platform::ON_A_PHONE {
                        space::XS
                    } else {
                        space::XXS
                    }))
                    .children(swatches),
            )
            .child(
                div()
                    .text_size(px(native::SMALL_TEXT))
                    .text_color(theme.muted)
                    .child(screen.label(accent_word(words))),
            ),
    );
}

/// An accent's English words in the language shown, each written out so the catalogs' check
/// finds it.
fn accent_word(words: &str) -> &'static str {
    match words {
        "Blue" => t("Blue"),
        "Purple" => t("Purple"),
        "Pink" => t("Pink"),
        "Red" => t("Red"),
        "Orange" => t("Orange"),
        "Yellow" => t("Yellow"),
        "Green" => t("Green"),
        "Graphite" => t("Graphite"),
        _ => t("Multicolor"),
    }
}
