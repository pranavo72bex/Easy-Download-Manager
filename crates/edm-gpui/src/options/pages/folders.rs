// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Folders page.

use super::*;

pub(super) fn folders(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    let (theme, screen) = (p.theme, p.screen.clone());
    folder(
        o,
        p,
        window,
        cx,
        "download_dir",
        "Download folder",
        true,
        |o| o.draft.folders.download_dir.display().to_string(),
        |o, folder| o.draft.folders.download_dir = folder.into(),
    );
    folder(
        o,
        p,
        window,
        cx,
        "parts_dir",
        "Folder for unfinished downloads",
        true,
        |o| o.draft.folders.parts_dir.clone(),
        |o, folder| o.draft.folders.parts_dir = folder,
    );
    p.hint(t("A download already begun keeps the folder it began in."));
    let on = o.draft.folders.categorize;
    check(
        p,
        cx,
        "categorize",
        t("Sort finished files into folders by category"),
        on,
        true,
        |s| s.folders.categorize = !s.folders.categorize,
    );
    // Why what follows is greyed.
    if !on {
        p.hint(t(
            "Turn on sorting to set the kinds’ folders and your own categories.",
        ));
    }
    // Each kind's folder: the kind in the window's language, the folder a
    // name on disk, as it is; under a heading that says the boxes hold folders' names.
    p.section(t("Folders by category"));
    // A line each, the kind at the leading edge and its folder's name at the trailing one, as
    // every other setting on the page and as the phone had it: a computer's grid of two kinds a
    // line, names right-aligned in two columns, was the page's one other layout.
    for (i, kind) in edm_core::Category::ALL.into_iter().enumerate() {
        let name = edm_desktop_base::i18n::name(&edm_desktop_base::format::titled(
            &edm_shell::app::names::category_word(kind),
        ));
        let field = input(
            o,
            window,
            cx,
            &format!("category_folders.{i}"),
            "Category",
            KIND_FOLDER,
            on,
            false,
            move |o| kind_folder(o, i),
        );
        p.setting(&name, on, field);
    }
    custom_categories(o, p, window, cx, on, &screen);
    let _ = theme;
}

/// A kind's folder's box, in points: as wide as the page's other boxes of words.
const KIND_FOLDER: f32 = 220.0;

/// Your own categories: each one's name, types and sites, and a button to delete it; and a
/// button to add one.
fn custom_categories(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
    on: bool,
    screen: &Screen,
) {
    // What the list below does, in the small grey words of an explanation, at a readable width.
    p.note_when(on, t("Your own categories come first. A file of these types, from these sites (any site when empty), goes into a folder named after the category."));
    for i in 0..o.typed.custom.len() {
        let name = input(
            o,
            window,
            cx,
            &format!("custom.{i}.0"),
            "Category",
            130.0,
            on,
            false,
            move |o| o.typed.custom[i][0].clone(),
        );
        let types = input(
            o,
            window,
            cx,
            &format!("custom.{i}.1"),
            "Types",
            150.0,
            on,
            false,
            move |o| o.typed.custom[i][1].clone(),
        );
        let sites = input(
            o,
            window,
            cx,
            &format!("custom.{i}.2"),
            "Sites",
            150.0,
            on,
            false,
            move |o| o.typed.custom[i][2].clone(),
        );
        let delete = destructive(p, ("delete-category", i), t("Delete category")).on_click(
            cx.listener(move |o, _, _, cx| {
                if i < o.typed.custom.len() {
                    o.typed.custom.remove(i);
                    o.forget("custom");
                }
                cx.notify();
            }),
        );
        p.add(native::enabled(
            on,
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(native::LABEL_GAP))
                .child(screen.label(t("Category")))
                .child(name)
                .child(screen.label(t("Types")))
                .child(types)
                .child(screen.label(t("Sites")))
                .child(sites)
                .child(delete),
        ));
    }
    let add =
        button(p, "add-category", t("Add a category")).on_click(cx.listener(|o, _, _, cx| {
            o.typed.custom.push(Default::default());
            cx.notify();
        }));
    p.add(native::enabled(on, div().flex().child(add)));
}

/// The folder the draft names for the kind at `i` in `Category::ALL`, empty for none.
fn kind_folder(o: &Options, i: usize) -> String {
    let folders = &o.draft.folders.category_folders;
    folders.get(i).cloned().unwrap_or_default()
}
