// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The window at a phone's width: the top bar, the cards, the overflow menu
//! and the drawer, each the desktop's own views and commands; and the desktop's layout kept
//! at every width a desktop window had.

use edm_core::State;
use edm_shell::app::places::Place;

use crate::harness::world::{world, World};
use crate::harness::{settings_file, Harness};
use crate::window::list::Downloads;

/// A phone held upright, in points.
const PHONE: (f32, f32) = (412.0, 915.0);

/// `names` added for later, fetching nothing, and listed.
fn add_later(h: &mut Harness, world: &World, names: &[&str]) {
    let urls: Vec<String> = names.iter().map(|n| world.url(n)).collect();
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": urls, "later": true, "again": true }),
    )
    .unwrap();
    h.until("the rows", |h| h.rows().len() == names.len());
}

/// The window at a phone's width.
fn phone(world: &World) -> Harness {
    let mut h = world.harness();
    h.resize(PHONE.0, PHONE.1);
    h
}

/// At a phone's width the menu bar and the toolbar are one top bar, and each row is a card
/// with its name, size and state; a tap chooses a card, its ⋯ opens the row menu as a sheet.
#[test]
fn at_a_phones_width_the_rows_are_cards() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    add_later(&mut h, &world, &["file.zip", "page.html"]);
    h.until_shown("file.zip");
    assert!(h.shows("page.html"), "{:?}", h.texts());
    // The top bar: no menus' titles, no toolbar, no ⋯; its ☰ for the places and search; the
    // bottom navigation's tabs; Add URL floating over the cards.
    assert!(!h.shows("Tasks"), "{:?}", h.texts());
    assert!(!h.shows("Stop all"), "{:?}", h.texts());
    for button in [
        "Places",
        "Add URL",
        "Filter",
        "Downloads",
        "Videos",
        "Torrents",
        "Options",
    ] {
        assert!(h.shows(button), "{button}: {:?}", h.texts());
    }
    // Each card says its state, as the table's Status does.
    let row = h.row("file.zip");
    let state = edm_desktop_base::rows::status_of(&row);
    assert!(h.shows(&state), "{state}: {:?}", h.texts());
    // A tap chooses the card alone, and opens it as a double-click opens its row.
    h.person_click("file.zip", 1);
    h.until("the card chosen", |h| {
        h.view(|view| view.list.selected == [row.id].into())
    });
    // Its ⋯: the row menu, as a sheet, its items the row menu's.
    h.person_click("Row menu", 1);
    h.until("the row menu's sheet", |h| {
        h.view(|view| view.layout.narrow.sheet.is_some())
    });
    let menu = h.view(|view| crate::window::rowmenu::card_menu(view).owned());
    let first = menu
        .items
        .iter()
        .find_map(|item| match item {
            gpui::OwnedMenuItem::Action { name, .. } => Some(name.clone()),
            _ => None,
        })
        .unwrap();
    assert!(h.shows(&first), "{first}: {:?}", h.texts());
}

/// The overflow menu holds the toolbar's commands and the menus, and runs them as they run:
/// Stop All from the toolbar's part, Downloads › Resume all from the menus'.
#[test]
fn the_overflow_menu_runs_the_toolbars_and_the_menus_commands() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [world.url("stalled.bin")] }),
    )
    .unwrap();
    h.until("the row to start", |h| {
        h.rows().iter().any(|r| r.state == State::Running)
    });
    h.until("Stop all to be offered", |h| {
        h.enabled(edm_shell::app::commands::Command::StopAll)
    });
    // Options' More options (`options/pagelist.rs`), the ⋯ the top bar no longer has.
    h.act(|view, cx| view.open_overflow(cx));
    h.until_shown("Downloads");
    for menu in ["Tasks", "File", "View", "Help"] {
        assert!(h.shows(menu), "{menu}: {:?}", h.texts());
    }
    h.person_click("Stop all", 1);
    h.until("Stop all", |h| {
        h.rows().iter().all(|r| r.state == State::Paused)
    });
    assert!(
        h.view(|view| view.layout.narrow.sheet.is_none()),
        "the sheet stayed open"
    );
    h.act(|view, cx| view.open_overflow(cx));
    h.until_shown("Downloads");
    h.person_click("Downloads", 1);
    h.until_shown("Resume all");
    h.person_click("Resume all", 1);
    h.until("Resume all", |h| {
        h.rows().iter().all(|r| r.state != State::Paused)
    });
}

/// The side panel is a drawer from the top bar's ☰ (Places): its categories and queues,
/// and a place chosen in it shows its rows and closes it.
#[test]
fn the_drawer_shows_the_categories_and_queues() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    // A kind is listed once it holds a download.
    add_later(&mut h, &world, &["clip.mp4"]);
    h.until_shown("Places");
    assert!(!h.shows("Main queue"), "the side panel beside the cards");
    h.person_click("Places", 1);
    h.until_shown("Main queue");
    assert!(h.shows("Videos"), "{:?}", h.texts());
    h.person_click("Main queue", 1);
    h.until("the queue chosen and the drawer closed", |h| {
        h.view(|view| {
            view.list.place == Place::Queue("Main queue".into())
                && view.layout.narrow.drawer.is_none()
        })
    });
    assert!(!h.shows("Recheck queue"), "{:?}", h.texts());
}

/// Escape (a phone's Back) closes what the phone's layout holds over the
/// cards: a submenu walked into goes back to the overflow menu, then the sheet closes, then
/// the drawer; with nothing open the cards stay as they are.
#[test]
fn escape_closes_the_sheet_and_the_drawer_one_step_at_a_time() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.act(|view, cx| view.open_overflow(cx));
    h.until_shown("Downloads");
    h.person_click("Downloads", 1);
    h.until_shown("Resume all");
    h.key("escape", &[]);
    h.until("back to the overflow menu", |h| {
        h.view(|view| view.layout.narrow.sheet.is_some()) && h.shows("Tasks")
    });
    h.key("escape", &[]);
    h.until("the sheet closed", |h| {
        h.view(|view| view.layout.narrow.sheet.is_none())
    });
    h.person_click("Places", 1);
    h.until_shown("Main queue");
    h.key("escape", &[]);
    h.until("the drawer closed", |h| {
        h.view(|view| view.layout.narrow.drawer.is_none())
    });
    assert!(!h.shows("Main queue"), "{:?}", h.texts());
}

/// At the least width the desktop window had (640 points) and down to the breakpoint, the
/// window is the desktop's: the menus' titles and the toolbar, no phone's top bar; under it,
/// the phone's.
#[test]
fn at_the_desktops_least_width_the_layout_is_the_desktops() {
    let _file = settings_file();
    let world = world();
    let mut h = world.harness();
    for width in [640.0, crate::window::narrow::NARROW_BELOW] {
        h.resize(width, 400.0);
        h.until_shown("Tasks");
        assert!(h.shows("Add URL"), "{width}: {:?}", h.texts());
        assert!(!h.shows("Places"), "{width}: {:?}", h.texts());
        assert!(!h.shows("Menu"), "{width}: {:?}", h.texts());
    }
    h.resize(PHONE.0, PHONE.1);
    h.until_shown("Places");
    assert!(!h.shows("Tasks"), "{:?}", h.texts());
}

/// The top bar's search opens the desktop's own search box across it: typing narrows the cards
/// as the desktop's box narrows the rows, how many are left said as it says it; its close
/// clears the words and gives the bar back.
#[test]
fn search_at_a_phones_width_narrows_the_cards() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    add_later(&mut h, &world, &["file.zip", "page.html", "other.pdf"]);
    h.until_shown("other.pdf");
    let filter = edm_desktop_base::i18n::t("Filter");
    h.person_click(filter, 1);
    h.until("the search box open", |h| {
        h.view(|view| view.narrow_searching())
    });
    h.until("the bar to give way to the box", |h| !h.shows("Places"));
    h.type_text("page");
    h.until("the cards narrowed", |h| {
        h.view(|view| view.list.shown.len() == 1)
    });
    h.until_shown("1 shown");
    assert!(h.shows("page.html"), "{:?}", h.texts());
    assert!(!h.shows("file.zip"), "{:?}", h.texts());
    h.person_click(edm_desktop_base::i18n::t("Close"), 1);
    h.until("every card again, the bar back", |h| {
        h.view(|view| view.list.shown.len() == 3 && !view.narrow_searching())
    });
    h.until_shown("Places");
    assert!(
        h.view(|view| view.list.filter_text.is_empty()),
        "the words stayed"
    );
}

/// The top bar names the place chosen, as the drawer lists it; at All, "All downloads", never
/// the app's name.
#[test]
fn the_top_bar_names_the_place_chosen() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.until_shown("All downloads");
    assert!(!h.shows("EDM"), "the app's name in the top bar");
    let queue = "Main queue";
    assert!(!h.shows(queue), "{:?}", h.texts());
    h.update(|view, cx| {
        view.choose(Place::Queue(queue.into()));
        cx.notify();
    });
    h.until_shown(queue);
}

/// The list's kept place across a refresh counts cards at a phone's width: the card at the
/// top stays there when the cards are sorted the other way under it.
#[test]
fn the_card_at_the_top_holds_its_place_across_a_refresh() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    let names: Vec<String> = (1..=40).map(|n| format!("part{n:02}.bin")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    add_later(&mut h, &world, &names);
    // By name, A to Z, whatever sort another test kept.
    h.update(|view, cx| {
        view.list.sort = None;
        view.sort_by(edm_desktop_base::columns::Column::Name, cx);
    });
    let card = f32::from(crate::window::zoom::px(crate::window::narrow::CARD_HEIGHT));
    h.update(|view, _| {
        let state = view.list.scroll.0.borrow();
        state
            .base_handle
            .set_offset(gpui::point(gpui::px(0.0), gpui::px(-20.0 * card)));
    });
    h.until("the cards laid out scrolled", |h| {
        h.view(|view| view.list.visible.start >= 19)
    });
    let top = |view: &mut crate::window::list::Downloads| {
        let offset = f32::from(view.list.scroll.0.borrow().base_handle.offset().y);
        view.id_at((-offset / card).floor() as usize)
    };
    let was = h.view(top).expect("a card at the top");
    // Sorted the other way (Z to A): the card at 20 of 0 to 39 is at 19, above it one fewer.
    h.update(|view, cx| view.sort_by(edm_desktop_base::columns::Column::Name, cx));
    h.until("the sort", |h| {
        h.view(|view| view.position_of(was) == Some(19))
    });
    assert_eq!(h.view(top), Some(was), "the list moved");
}

/// The bottom navigation shows All, Unfinished and Finished in a tap, each the side panel's own
/// place, and its Options opens Options; the top bar's ☰ opens the drawer of every place (the
/// maintainer, 2026-12-14).
#[test]
fn the_bottom_navigation_chooses_the_places_and_opens_options() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.until_shown("Places");
    h.person_click("Places", 1);
    h.until("the drawer open", |h| {
        h.view(|view| view.layout.narrow.drawer.is_some())
    });
    h.key("escape", &[]);
    h.until("the drawer closed", |h| {
        h.view(|view| view.layout.narrow.drawer.is_none())
    });
    h.person_click(edm_desktop_base::i18n::t("Videos"), 1);
    h.until("Videos", |h| {
        h.view(|view| view.list.place == Place::Kind(edm_core::Category::Videos))
    });
    h.person_click(edm_desktop_base::i18n::t("Torrents"), 1);
    h.until("Torrents", |h| {
        h.view(|view| view.list.place == Place::Torrents)
    });
    h.person_click(edm_desktop_base::i18n::t("Downloads"), 1);
    h.until("All", |h| h.view(|view| view.list.place == Place::All));
    h.person_click(edm_desktop_base::i18n::t("Options"), 1);
    h.until("Options open", |h| h.dialog_open("Options"));
}

/// A card held: its menu opens while the finger is still down, Delete and Resume as big buttons
/// at its top, and the lift that follows neither opens the download nor closes the menu. A finger
/// that moves first is scrolling, and opens nothing.
#[test]
fn a_card_held_opens_its_menu_with_its_main_actions_at_the_top() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    add_later(&mut h, &world, &["file.zip", "page.html"]);
    h.until_shown("file.zip");
    let id = h.row("file.zip").id;
    // Moved past a few points while held: a scroll, no menu.
    h.update(|view, cx| view.card_pressed(id, gpui::point(gpui::px(40.0), gpui::px(200.0)), cx));
    h.update(|view, _| view.card_moved(id, gpui::point(gpui::px(40.0), gpui::px(260.0))));
    std::thread::sleep(std::time::Duration::from_millis(700));
    h.until("a step", |_| true);
    assert!(
        h.view(|view| view.layout.narrow.sheet.is_none()),
        "a moved finger opened the menu"
    );
    // Held still: the menu, before any lift.
    h.update(|view, cx| view.card_pressed(id, gpui::point(gpui::px(40.0), gpui::px(200.0)), cx));
    h.until("the card's menu, the finger still down", |h| {
        h.view(|view| view.layout.narrow.sheet.is_some())
    });
    assert!(h.view(|view| view.list.selected == [id].into()));
    let quick = h.view(|view| {
        view.layout
            .narrow
            .sheet
            .as_ref()
            .map(|s| s.quick_count())
            .unwrap_or(0)
    });
    assert!(quick >= 2, "{quick} big buttons");
    assert!(h.shows("Delete"), "{:?}", h.texts());
    // The lift: not a tap.
    h.update(|view, cx| view.card_lifted(id, cx));
    assert!(
        h.view(|view| view.layout.narrow.sheet.is_some()),
        "the lift closed the menu"
    );
}

/// A card menu's Select: from then on a tap ticks or unticks a card, the top bar counts them and
/// deletes them all; Back, or the last card unticked, ends the choosing.
#[test]
fn select_in_a_cards_menu_chooses_several_with_taps() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    add_later(&mut h, &world, &["one.zip", "two.zip", "three.zip"]);
    h.until_shown("three.zip");
    let [one, two, three] = ["one.zip", "two.zip", "three.zip"].map(|name| h.row(name).id);
    h.update(|view, cx| {
        view.click_row(one, false, false);
        view.open_card_menu(one, cx);
    });
    h.until("the card's menu", |h| h.shows("Select"));
    h.person_click(edm_desktop_base::i18n::t("Select"), 1);
    h.until("choosing", |h| h.view(|view| view.layout.narrow.choosing));
    // Taps tick, and the bar counts them; a tap's press opens no menu once lifted.
    h.update(|view, cx| {
        view.card_pressed(two, gpui::point(gpui::px(40.0), gpui::px(200.0)), cx);
        view.card_lifted(two, cx);
    });
    h.until("two chosen", |h| h.shows("2 selected"));
    std::thread::sleep(std::time::Duration::from_millis(700));
    h.until("a step", |_| true);
    assert!(
        h.view(|view| view.layout.narrow.sheet.is_none()),
        "a tap while choosing opened the card's menu"
    );
    assert!(h.view(|view| view.list.selected == [one, two].into()));
    // A tap on a ticked card unticks it; none left ends the choosing.
    h.update(|view, cx| {
        view.card_lifted(one, cx);
        view.card_lifted(two, cx);
    });
    assert!(h.view(|view| !view.layout.narrow.choosing && view.list.selected.is_empty()));
    // Back ends it too.
    h.update(|view, cx| {
        view.click_row(three, false, false);
        view.layout.narrow.choosing = true;
        cx.notify();
    });
    assert!(h.update(|view, _| view.narrow_back()));
    assert!(h.view(|view| !view.layout.narrow.choosing));
    // The bar's Delete takes every one chosen.
    h.update(|view, cx| {
        view.click_row(one, false, false);
        view.layout.narrow.choosing = true;
        view.card_lifted(two, cx);
    });
    h.until("two chosen", |h| h.shows("2 selected"));
    h.person_click(edm_desktop_base::i18n::t("Delete"), 1);
    h.until("asked", |h| h.shows("Remove downloads"));
    assert!(h.shows("Downloads: 2"), "{:?}", h.texts());
    h.person_click("Remove downloads", 1);
    h.until("both deleted", |h| {
        !h.shows("one.zip") && !h.shows("two.zip") && h.shows("three.zip")
    });
}

/// The floating Add URL takes its tap whole: the card it lies over is neither chosen nor opened.
#[test]
fn the_floating_add_url_keeps_its_tap_from_the_card_under_it() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    add_later(&mut h, &world, &["file.zip"; 12]);
    h.until_shown("file (11).zip");
    let before = h.view(|view| view.list.selected.clone());
    h.person_click("Add URL", 1);
    h.until_shown("Address");
    h.view(|view| {
        assert_eq!(view.list.selected, before, "the card under it was chosen");
        assert!(view.layout.narrow.sheet.is_none(), "its sheet was opened");
    });
}

/// A finished download removed on the phone: a bar over the list's foot says so and offers
/// Undo, which puts it back, the bar gone.
#[test]
fn removing_on_the_phone_offers_undo_in_a_bar() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [world.url("file.zip")] }),
    )
    .unwrap();
    h.until("it to finish", |h| {
        h.rows()
            .iter()
            .any(|r| r.state == edm_core::State::Completed)
    });
    h.call(
        "command.run",
        serde_json::json!({ "id": edm_shell::app::commands::Command::DeleteCompleted.id() }),
    )
    .unwrap();
    h.until("the row to go", |h| h.rows().is_empty());
    h.until_shown("Removed 1 download from the list.");
    h.person_click("Undo", 1);
    h.until("the row to come back", |h| h.rows().len() == 1);
    h.until("the bar gone", |h| {
        !h.shows("Removed 1 download from the list.")
    });
}

/// A place held in the drawer: the place is chosen, the drawer closes, and its menu opens as a
/// sheet whose items do what the right-click menu's do.
#[test]
fn a_place_held_opens_its_menu_as_a_sheet() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.update(|view, cx| {
        view.layout.narrow.drawer = Some(view.list.place.clone());
        view.open_place_sheet(Place::Unfinished, cx);
    });
    h.until("the place's sheet", |h| h.shows("Resume all"));
    assert!(h.view(|view| {
        view.list.place == Place::Unfinished
            && view.layout.narrow.drawer.is_none()
            && view.layout.narrow.sheet.is_some()
    }));
    // Its last item in sight once the sheet has risen into place (it comes in from the foot).
    h.until_shown("Stop all");
    h.person_click(edm_desktop_base::i18n::t("Stop all"), 1);
    h.until("the sheet closed", |h| {
        h.view(|view| view.layout.narrow.sheet.is_none())
    });
}

/// A finger held on a card opens its menu while it is still down, and the press is felt, as a
/// phone's own long press is: the phone's haptic feedback is asked for.
#[test]
fn a_long_press_on_a_card_opens_its_menu_and_is_felt() {
    use std::sync::atomic::Ordering;
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    add_later(&mut h, &world, &["file.zip"]);
    h.until_shown("file.zip");
    let before = edm_desktop_base::phone::FELT.load(Ordering::Relaxed);
    h.long_press("file.zip");
    h.until("the press felt", |_| {
        edm_desktop_base::phone::FELT.load(Ordering::Relaxed) > before
    });
    h.until("the card's menu", |h| {
        h.view(|view| view.layout.narrow.held_open.is_some())
    });
}

/// Several finished files chosen go to another app together: the choosing bar offers Share
/// for any number of them, and not while a download chosen has no file yet.
#[test]
fn share_is_offered_for_several_finished_files_chosen() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [world.url("file.zip"), world.url("file.zip")], "again": true }),
    )
    .unwrap();
    h.until("both finished", |h| {
        h.rows().len() == 2
            && h.rows()
                .iter()
                .all(|r| r.state == edm_core::State::Completed)
    });
    h.call(
        "downloads.add",
        serde_json::json!({ "urls": [world.url("stalled.bin")], "later": true }),
    )
    .unwrap();
    h.until("three rows", |h| h.rows().len() == 3);
    let rows = h.rows();
    let done: Vec<_> = rows
        .iter()
        .filter(|r| r.state == edm_core::State::Completed)
        .map(|r| r.id)
        .collect();
    let waiting = rows
        .iter()
        .find(|r| r.state != edm_core::State::Completed)
        .map(|r| r.id)
        .unwrap();
    h.update(|view, cx| {
        view.list.selected = done.iter().copied().collect();
        view.layout.narrow.choosing = true;
        cx.notify();
    });
    h.until("Share for two files", |h| {
        h.shows("2 selected") && h.shows("Share")
    });
    h.update(|view, cx| {
        view.list.selected.insert(waiting);
        cx.notify();
    });
    h.until("no Share with a download unfinished", |h| {
        h.shows("3 selected") && !h.shows("Share")
    });
}

/// A sheet opened gives its first line the keys, and each of its lines is a tab stop: the keys
/// stayed on the window behind it.
#[test]
fn an_opened_sheet_has_the_keys() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.act(|view, cx| view.open_overflow(cx));
    h.until_shown("Downloads");
    let has_keys = |h: &mut Harness| {
        h.dialog(|view: &mut Downloads, window, _| {
            view.layout
                .narrow
                .sheet
                .as_ref()
                .is_some_and(|sheet| sheet.has_keys(window))
        })
    };
    h.until("the sheet's first line has the keys", has_keys);
    // The keys stay in the sheet: Shift+Tab from the first line goes round to its last, and
    // Tab from there back to the first.
    h.key("tab", &["shift"]);
    assert!(!has_keys(&mut h), "Shift+Tab did not move");
    let in_sheet = |h: &mut Harness| {
        h.dialog(|view: &mut Downloads, window, _| {
            view.layout
                .narrow
                .sheet
                .as_ref()
                .is_some_and(|sheet| sheet.keys_inside(window))
        })
    };
    assert!(in_sheet(&mut h), "Shift+Tab left the sheet");
    h.key("tab", &[]);
    assert!(
        has_keys(&mut h),
        "Tab from the last line did not go round to the first"
    );
    h.person_click("Downloads", 1);
    h.until_shown("Resume all");
    assert!(has_keys(&mut h), "the submenu's first line lost the keys");
}

/// A finger's press shows the moment it lands, as `.active()` never did on a phone, where a tap
/// is a press and release together at the lift: on the card under it, or on the
/// card's ⋮ alone where it lands on that; the lift ends it and is the tap.
#[test]
fn a_fingers_press_shows_as_it_lands_on_the_innermost_thing() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    add_later(&mut h, &world, &["file.zip"]);
    h.until_shown("file.zip");
    let name = h.bounds_of("file.zip");
    let (window, at) = h.finger_down("file.zip");
    let pressed = h.pressed(window).expect("no press shown on the card");
    assert!(pressed.contains(&at), "{pressed:?} is not under {at:?}");
    assert!(
        pressed.size.width > name.size.width,
        "the name's words lit, not the card: {pressed:?}"
    );
    h.finger_up(window, at);
    assert_eq!(h.pressed(window), None, "the press outlived the lift");
    let row = h.row("file.zip");
    h.until("the tap to choose the card", |h| {
        h.view(|view| view.list.selected == [row.id].into())
    });
    // On the card's ⋮, that button alone, a finger's 48 points.
    let (window, at) = h.finger_down("Row menu");
    let pressed = h.pressed(window).expect("no press shown on the ⋮");
    assert!(pressed.contains(&at));
    assert!(
        f32::from(pressed.size.width) <= 48.5,
        "the card lit under its ⋮: {pressed:?}"
    );
    h.finger_up(window, at);
    assert_eq!(h.pressed(window), None);
    h.until("the ⋮'s tap to open the card's menu", |h| {
        h.view(|view| view.layout.narrow.sheet.is_some())
    });
    h.person_click("Close", 1);
    h.until("the sheet slid away", |h| !h.shows("Copy link"));
    // A bottom tab is pressed anywhere in its quarter of the docked bar (its pill shows it):
    // the bar across the screen, its inner margin inside that.
    let (window, at) = h.finger_down("Torrents");
    let pressed = h.pressed(window).expect("no press on the tab");
    let bar = PHONE.0 - 2.0 * crate::widgets::space::XS;
    assert!(
        (f32::from(pressed.size.width) - bar / 4.0).abs() < 1.0,
        "{pressed:?}"
    );
    h.finger_up(window, at);
    assert_eq!(h.pressed(window), None);
}

/// A download started from Add URL with more cards than fit is scrolled into view as it is
/// chosen, not left out of sight at the foot of the list (issue #139).
#[test]
fn a_download_added_from_add_url_is_scrolled_into_view() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    let names: Vec<String> = (1..=40).map(|n| format!("part{n:02}.bin")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    add_later(&mut h, &world, &names);
    // In the queue's order, whatever sort another test kept: a row added goes on top.
    h.update(|view, cx| {
        view.list.sort = None;
        view.choose(Place::All);
        cx.notify();
    });
    h.until("the first cards laid out", |h| {
        h.view(|view| view.list.visible.start == 0 && !view.list.visible.is_empty())
    });
    // Scrolled to the foot: the new row, on top, is brought back into view.
    h.update(|view, cx| {
        let foot = view.line_of(39);
        view.list
            .scroll
            .scroll_to_item(foot, gpui::ScrollStrategy::Bottom);
        cx.notify();
    });
    h.until("the foot on screen", |h| {
        h.view(|view| view.list.visible.contains(&39) && !view.list.visible.contains(&0))
    });
    // What Download details' Start now does with the address Add URL was given.
    let url = world.url("file.zip");
    h.update(|view, cx| view.add(vec![url], edm_core::AddOptions::default(), cx))
        .unwrap();
    h.until("the new card chosen and on screen", |h| {
        h.view(|view| {
            let chosen: Vec<_> = view.list.selected.iter().copied().collect();
            let [id] = chosen.as_slice() else {
                return false;
            };
            view.rows.len() == 41
                && view
                    .position_of(*id)
                    .is_some_and(|at| at == 0 && view.list.visible.contains(&at))
        })
    });
}

/// A stopped card's line too narrow for all of it cuts its size, not its state's percentage
/// (issue #136, the line read "Stopped · 9…").
#[test]
fn a_stopped_cards_percentage_is_not_cut() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.add_url(&world.url("half.mp4"), "Start now");
    h.until("the first bytes to arrive", |h| {
        h.rows().iter().any(|r| r.progress.downloaded >= 128 * 1024)
    });
    h.select("half.mp4");
    h.run(edm_shell::app::commands::Command::StopDownload);
    h.until("it stopped", |h| h.rows()[0].state == State::Paused);
    let status = edm_desktop_base::rows::status_of(&h.row("half.mp4"));
    assert!(status.ends_with('%'), "{status}");
    h.until_shown(&status);
    let whole = h.bounds_of(&status).size.width;
    // A phone 360 points wide.
    h.resize(crate::window::narrow::LEAST_WIDTH, PHONE.1);
    h.until_shown(&status);
    let drawn = h.bounds_of(&status).size.width;
    assert!(
        drawn >= whole - gpui::px(0.5),
        "{status:?} cut: {drawn:?} of {whole:?}"
    );
}

/// A running card's line too narrow for all of it cuts its speed, not what has come of the
/// whole (at 360 points both were cut: "852.0 KB / 2.1…", "311.2 K…").
#[test]
fn a_running_cards_size_is_not_cut() {
    let _file = settings_file();
    let world = world();
    let mut h = phone(&world);
    h.add_url(&world.url("half.mp4"), "Start now");
    h.until("the first bytes to arrive", |h| {
        h.rows()
            .iter()
            .any(|r| r.progress.downloaded >= 128 * 1024 && r.state == State::Running)
    });
    let row = h.row("half.mp4");
    let size = format!(
        "{} / {}",
        edm_desktop_base::format::bytes(row.progress.downloaded),
        edm_desktop_base::rows::size_of(&row)
    );
    h.resize(crate::window::narrow::LEAST_WIDTH, PHONE.1);
    h.until_shown(&size);
    let drawn = h.bounds_of(&size).size.width;
    h.resize(PHONE.0, PHONE.1);
    h.until_shown(&size);
    let whole = h.bounds_of(&size).size.width;
    assert!(
        drawn >= whole - gpui::px(0.5),
        "{size:?} cut: {drawn:?} of {whole:?}"
    );
}

/// A phone's Downloads tab has All, Unfinished and Finished pills; one tapped shows that place
/// and the tab stays lit.
#[test]
fn the_downloads_tab_has_filter_pills() {
    let world = crate::harness::world::world();
    let mut h = world.harness();
    h.resize(412.0, 900.0);
    h.until_shown("Unfinished");
    h.click("Finished");
    h.until("the place", |h| {
        h.view(|v| v.list.place == edm_shell::app::places::Place::Finished)
    });
    assert!(h.shows("All"));
}
