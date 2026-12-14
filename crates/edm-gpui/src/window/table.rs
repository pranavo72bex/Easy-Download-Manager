// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The download table, as a macOS list view draws one: a header of column
//! headings (a click sorts by that column, a second the other way), and
//! the rows of the place chosen, only those on screen laid out. The columns
//! (their order, which are hidden) and every cell's words come
//! from `edm_desktop_base::columns` and `rows`; numbers stand against
//! their column's right edge so their digits line up down the list. A
//! heading dragged onto another takes its place, as a macOS table's do; a
//! finished row dragged out of the window carries its file (`dragout`).

use edm_core::{Entry, State};
use edm_desktop_base::columns::Column;
use edm_desktop_base::format;
use edm_desktop_base::i18n::t;
use gpui::{
    div, prelude::*, uniform_list, AnyElement, Context, Div, Role, SharedString, Stateful, Window,
};

use crate::widgets::space;
use crate::window::list::{kind_picture, Downloads, ROW_HEIGHT};
use crate::window::screen::Screen;
use crate::window::theme::Theme;
use crate::window::zoom::px;

mod cells;
mod slices;
pub(crate) use cells::{arriving, list_known, list_read, set_still, state_mark, still};
pub(crate) use slices::refresh_slices;
mod heading;
mod pointer;
mod widths;
use widths::{own_width, width};

pub(crate) use cells::{gone, leave, row_bar};
pub(crate) use heading::moved_onto;
#[cfg(test)]
use heading::{as_table, told_heading};
pub use heading::{header, told_table};
use heading::{maybe_told, told_cell};

/// The header's height, in points: 38, its words small capitals over the 54-point rows (the
/// maintainer's design spec, 2026-12-14; it was the rows' own 28).
pub const HEADER_HEIGHT: f32 = 38.0;

/// How often a width being dragged, a column's or the side panel's, is kept in the settings
/// while the drag goes on: a few times a second, so a drag let go anywhere is kept.
pub(crate) const RESIZE_KEPT_EVERY: std::time::Duration = std::time::Duration::from_millis(200);

/// Whether a column's figures stand against its right edge.
fn numeric(column: Column) -> bool {
    matches!(column, Column::Size | Column::TimeLeft | Column::Rate)
}

/// The columns a person chose, in their order.
fn chosen(view: &Downloads) -> Vec<Column> {
    let settings = &view.known.drawn;
    Column::ordered(&settings.column_order)
        .into_iter()
        .filter(|c| !settings.columns_hidden.iter().any(|h| h == c.key()))
        .collect()
}

/// A column's place when the list is short of room, the first kept longest (gaps row V10).
fn priority(column: Column) -> u8 {
    match column {
        Column::Name => 0,
        Column::Status => 1,
        Column::Size => 2,
        Column::Rate => 3,
        Column::TimeLeft => 4,
        Column::LastTry => 5,
        Column::Queue => 6,
        Column::Description => 7,
        Column::Referrer => 8,
        Column::Folder => 9,
    }
}

/// The columns shown: the chosen ones, less the lowest in `priority` until the rest fit the
/// list's width as last laid out, so the list never scrolls sideways (gaps row V10).
pub fn columns(view: &Downloads) -> Vec<Column> {
    let mut shown = chosen(view);
    let room = f32::from(view.list.sideways.bounds().size.width) / crate::window::zoom::factor();
    if room <= 0.0 {
        return shown;
    }
    let widths = view.widths();
    let needed = |columns: &[Column]| {
        columns
            .iter()
            .map(|&column| width_of(column, &widths).unwrap_or(NAME_AT_LEAST))
            .sum::<f32>()
            + 8.0
    };
    while needed(&shown) > room {
        let Some(last) = shown
            .iter()
            .copied()
            .max_by_key(|&c| priority(c))
            .filter(|&c| c != Column::Name)
        else {
            break;
        };
        shown.retain(|&c| c != last);
    }
    shown
}

/// The widths a person gave columns, by key (`Settings::column_widths`).
pub(crate) type Widths = std::collections::BTreeMap<String, f32>;

/// The narrowest and widest a column is dragged to.
const NARROWEST: f32 = 24.0;
const WIDEST: f32 = 800.0;

/// A column's width: the one a person gave it, else its own; none for the name, which takes
/// what the others leave.
fn width_of(column: Column, widths: &Widths) -> Option<f32> {
    width(column).map(|own| {
        widths
            .get(column.key())
            .map_or(own, |&chosen| chosen.clamp(NARROWEST, WIDEST))
    })
}

/// The most Status grows to, as a share of its least width.
const STATUS_GROWS_TO: f32 = 2.0;

/// How much wider than its least Status is drawn where the columns at their least leave `free`
/// points: a third of them (the name takes two), up to `STATUS_GROWS_TO` times its least; none
/// where it is hidden or a person gave it a width (`cell`).
fn status_growth(columns: &[Column], widths: &Widths, free: f32) -> f32 {
    if !columns.contains(&Column::Status) || widths.contains_key(Column::Status.key()) {
        return 0.0;
    }
    let least = width_of(Column::Status, widths).unwrap_or(0.0);
    (free / 3.0).min(least * (STATUS_GROWS_TO - 1.0))
}

/// The file name's column never narrower than this: the other columns
/// scroll sideways first, as a macOS list does.
const NAME_AT_LEAST: f32 = 180.0;

/// How wide the shown columns are together, in points, the file name's at
/// its least: narrower than this, the list scrolls sideways.
pub fn least_width(view: &Downloads) -> f32 {
    // The row's own margins (`px_1` each side) beside its cells.
    let widths = view.widths();
    columns(view)
        .into_iter()
        .map(|column| width_of(column, &widths).unwrap_or(NAME_AT_LEAST))
        .sum::<f32>()
        + 8.0
}

/// `words` in a cell, able to be narrower than they are: cut at the cell's end with an
/// ellipsis where the column is narrower. As a flex item of their own width a right-aligned
/// column's words began outside it ("ertragungsrate" for "Übertragungsrate", gaps row E2).
pub(crate) fn fitted(words: impl IntoElement) -> gpui::Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(words)
}

/// Whether `words` are cut in a cell whose words have `room` points (at 100%), as the system
/// sets them: then they are offered whole on hover (`docs/ui-design.md` rule 7). Counting
/// letters against a guess said nothing of wide letters, other scripts or a column narrowed by
/// hand.
fn cut(words: &str, room: f32) -> bool {
    !words.is_empty() && crate::widgets::native::text_width(words) > room
}

/// The room a cell of `column` leaves its words, in points at 100%: its width less its margins
/// (`px_2` each side), the name's the room the other columns leave it (`name_room`).
fn words_room(column: Column, widths: &Widths, name_room: f32) -> f32 {
    width_of(column, widths).unwrap_or(name_room) - 16.0
}

/// `cell` with `whole` on hover where its words are `cut`, told to a screen reader as
/// `maybe_told` does.
fn whole_where_cut(
    cell: gpui::Div,
    told: bool,
    id: impl Into<gpui::ElementId>,
    place: usize,
    whole: SharedString,
    cut: bool,
) -> AnyElement {
    if !cut {
        return maybe_told(cell, told, id, place, whole);
    }
    let cell = cell.id(id);
    let cell = if told {
        told_cell(cell, place, whole.clone())
    } else {
        cell
    };
    cell.tooltip(move |window, cx| {
        gpui_component::tooltip::Tooltip::new(whole.clone()).build(window, cx)
    })
    .into_any_element()
}

/// A cell of `column` sized as its column is: one line, cut short with an
/// ellipsis where its words are longer.
fn cell(column: Column, widths: &Widths) -> gpui::Div {
    let cell = div()
        .h_full()
        .flex()
        // Its contents from the right where the window is mirrored (gaps row U35).
        .map(crate::window::mirror::row)
        .items_center()
        .px_2()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis();
    let chosen = widths.contains_key(column.key());
    let cell = match (column, width_of(column, widths)) {
        // Status takes a share of what a wider window gives, up to twice its width, so a
        // failure's words are read whole where there is room; the name takes the
        // rest, twice as much.
        (Column::Status, Some(w)) if !chosen => cell
            .flex_grow(1.0)
            .flex_shrink_0()
            .flex_basis(px(w))
            .min_w(px(w))
            .max_w(px(w * STATUS_GROWS_TO)),
        (_, Some(w)) => cell.w(px(w)).flex_none(),
        // From its least, so the room past every column's least is shared two to one with
        // Status: from nothing, Status took its whole least first and stood wider than the
        // name, which was cut ("Ubuntu-24.0…top.iso" in a new window, Status half empty).
        (_, None) => cell
            .flex_grow(2.0)
            .flex_shrink(1.0)
            .flex_basis(px(NAME_AT_LEAST))
            .min_w(px(NAME_AT_LEAST)),
    };
    if numeric(column) {
        cell.justify_end()
            .font_features(crate::widgets::native::figures())
    } else {
        cell
    }
}

/// What a cell says, where it says words; when a row finished, from the
/// words the read kept (`whens`).
pub(crate) fn words(column: Column, row: &Entry, whens: &format::Whens) -> String {
    match column {
        Column::Name | Column::Queue => String::new(),
        Column::Size => edm_desktop_base::rows::size_of(row),
        Column::Status => edm_desktop_base::rows::status_of(row),
        Column::TimeLeft if row.state == State::Running => match row.progress.eta {
            Some(eta) => format::span(eta),
            // A file of known size with no rate to go on yet says so.
            None if row.progress.total.is_some() => t("Calculating…").to_string(),
            None => String::new(),
        },
        Column::Rate if row.state == State::Running && row.progress.speed > 1.0 => {
            format::rate(row.progress.speed)
        }
        Column::LastTry => whens.of(row.finished_at),
        Column::Description => row.description.clone(),
        Column::Referrer if !row.referrer.is_empty() => format::shown_url(&row.referrer),
        Column::Folder => edm_desktop_base::rows::folder_of(row),
        _ => String::new(),
    }
}

impl Downloads {
    /// The file name's width, in points at 100%: the list's width as last laid out (or the
    /// columns' least, where they run past it), less every other column's.
    fn name_room(&self, columns: &[Column], widths: &Widths) -> f32 {
        let seen =
            f32::from(self.list.sideways.bounds().size.width) / crate::window::zoom::factor();
        let others: f32 = columns
            .iter()
            .filter_map(|&column| width_of(column, widths))
            .sum();
        // The row's own margins (`px_1` each side), as `least_width` counts them.
        let free = (seen.max(least_width(self)) - others - 8.0 - NAME_AT_LEAST).max(0.0);
        NAME_AT_LEAST + free - status_growth(columns, widths, free)
    }

    /// The columns' widths as drawn: the ones kept, the one being dragged, and the rest their
    /// own (`own_width`).
    pub(crate) fn widths(&self) -> Widths {
        let mut widths = self.known.drawn.column_widths.clone();
        if let Some((column, wide)) = self.layout.resizing {
            widths.insert(column.key().to_string(), wide);
        }
        // Each column a person left alone as wide as its heading and figures (`own_width`);
        // Status, which grows on its own where it is not given a width, is left out.
        let any_queue = self
            .list
            .shown
            .iter()
            .filter_map(|&r| self.rows.get(r))
            .any(|row| !row.queue.is_empty());
        let given = widths.clone();
        let own = |headings: bool| {
            let mut widths = given.clone();
            for column in chosen(self) {
                if column == Column::Status || widths.contains_key(column.key()) {
                    continue;
                }
                if let Some(own) = own_width(column, any_queue, headings) {
                    widths.insert(column.key().to_string(), own);
                }
            }
            widths
        };
        let whole = own(true);
        // The list's room as last laid out (none before its first frame): where every heading
        // whole leaves the file name less than its least, the columns as wide as their figures.
        let room =
            f32::from(self.list.sideways.bounds().size.width) / crate::window::zoom::factor();
        let needed: f32 = chosen(self)
            .into_iter()
            .map(|column| width_of(column, &whole).unwrap_or(NAME_AT_LEAST))
            .sum::<f32>()
            + 8.0;
        if room > 0.0 && needed > room {
            own(false)
        } else {
            whole
        }
    }

    /// A heading's edge dragged to `wide` points (at 100%): drawn at once, kept a few times a
    /// second meanwhile and at its end, so a drag let go anywhere is kept.
    pub(crate) fn resize_column(&mut self, column: Column, wide: f32, cx: &mut Context<Self>) {
        let wide = wide.clamp(NARROWEST, WIDEST).round();
        self.layout.resizing = Some((column, wide));
        let due = self
            .layout
            .resize_kept
            .is_none_or(|at| at.elapsed() >= RESIZE_KEPT_EVERY);
        if due {
            self.layout.resize_kept = Some(std::time::Instant::now());
            self.keep_width(column, wide);
        }
        cx.notify();
    }

    /// The drag let go over the header: its last width kept.
    pub(crate) fn finish_resize(&mut self, cx: &mut Context<Self>) {
        if let Some((column, wide)) = self.layout.resizing {
            self.keep_width(column, wide);
            self.read();
        }
        self.layout.resizing = None;
        self.layout.resize_kept = None;
        cx.notify();
    }

    /// A double-click on a heading's edge: the column as wide as the longest thing it shows
    /// among the rows listed (and its heading), within what a column may be.
    pub(crate) fn fit_column(&mut self, column: Column, cx: &mut Context<Self>) {
        let longest = self
            .list
            .shown
            .iter()
            .filter_map(|&r| self.rows.get(r))
            .map(|row| words(column, row, &self.known.whens).chars().count())
            .chain([column.title().chars().count() + 2])
            .max()
            .unwrap_or(0);
        // About the width of a letter of the list's text, and the cell's margins.
        let wide = longest as f32 * crate::widgets::native::TEXT * 0.58 + 18.0;
        self.layout.resizing = None;
        self.keep_width(column, wide.clamp(NARROWEST, WIDEST).round());
        self.read();
        cx.notify();
    }

    fn keep_width(&self, column: Column, wide: f32) {
        self.backend.keep_look(|settings| {
            settings
                .column_widths
                .insert(column.key().to_string(), wide);
        });
    }

    /// A heading dropped on another's: the column takes that one's place
    /// (after it when dropped further right, before it further left), kept
    /// in the settings as the order of every column, hidden ones too.
    pub(crate) fn move_column(&mut self, moved: Column, onto: Column, cx: &mut Context<Self>) {
        if moved == onto || moved == Column::Name || onto == Column::Name {
            return;
        }
        let now = self.backend.settings();
        let Some(order) = moved_onto(Column::ordered(&now.column_order), moved, onto) else {
            return;
        };
        // The window's look alone: the file is written off its thread.
        self.backend.keep_look(|settings| {
            settings.column_order = order.iter().map(|c| c.key().to_string()).collect();
        });
        self.read();
        cx.notify();
    }
}

/// The file's name as its row shows it.
pub(crate) fn shown_name(
    row: &Entry,
    names: &std::collections::HashMap<edm_core::Id, String>,
) -> gpui::SharedString {
    // With the marks that change text's direction taken out: one hid a program's ending.
    let name: gpui::SharedString = match names.get(&row.id) {
        Some(name) => name.clone().into(),
        None => crate::window::list::line(row).0,
    };
    edm_desktop_base::programs::plain(&name).into()
}

/// A row as a screen reader says it: its file's name, then its status.
fn spoken(
    row: &Entry,
    names: &std::collections::HashMap<edm_core::Id, String>,
) -> gpui::SharedString {
    format!(
        "{}, {}",
        shown_name(row, names),
        edm_desktop_base::rows::status_of(row)
    )
    .into()
}

/// The columns shown, in order, and the widths a person gave them; and
/// whether a screen reader is reading the window, so each cell is told as
/// one (`maybe_told`).
#[derive(Clone, Copy)]
struct Layout<'a> {
    columns: &'a [Column],
    widths: &'a Widths,
    told: bool,
    /// The file name's width, in points at 100%: what the other columns leave it.
    name_room: f32,
}

/// One row's cells.
fn row_cells(
    row: &Entry,
    view: &Downloads,
    layout: Layout<'_>,
    kind: Option<edm_core::Category>,
    theme: Theme,
    screen: &Screen,
) -> Vec<AnyElement> {
    let Layout {
        columns,
        widths,
        told,
        name_room,
    } = layout;
    let (names, whens) = (&view.known.shown_names, &view.known.whens);
    let id = row.id as usize;
    columns
        .iter()
        .enumerate()
        .map(|(place, &column)| match column {
            Column::Name => {
                let (picture, _) = kind_picture(kind, theme);
                // In the secondary text's colour, each kind told by its shape: the accent marks
                // what is chosen and what goes in (`docs/ui-design.md` rule 2), and a column of
                // accent pictures beside every name outshone the one row running (the
                // maintainer's /unslop, 2026-11-29: "make overall better"). On a chosen row the
                // row's words' colour: the secondary read 1.02 to 1 on macOS's selection (gaps
                // row U22).
                let colour = if theme.is_chosen() {
                    theme.text
                } else {
                    theme.muted
                };
                let name = shown_name(row, names);
                let named = cell(column, widths)
                    .gap_2()
                    .child(
                        gpui::svg()
                            .path(picture)
                            .size(px(crate::widgets::native::ICON))
                            .flex_none()
                            .text_color(colour),
                    )
                    .child(cells::ext_badge(&name, &theme))
                    // The name, and under it the download's bar while it is not done.
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(space::XS))
                            .child(cells::name_drawn(&name, screen))
                            .children(cells::row_bar(row, theme)),
                    );
                // Its picture and the gap after it.
                let room = words_room(column, widths, name_room) - 24.0;
                let cut = cut(&name, room);
                whole_where_cut(named, told, ("name", id), place, name, cut)
            }
            // The queue a download waits in, by its name: it was a dot under a
            // heading with no word.
            Column::Queue => {
                let queue = if row.queue.is_empty() {
                    String::new()
                } else {
                    edm_desktop_base::i18n::name(&row.queue)
                };
                let named = cell(column, widths)
                    .when(!theme.is_chosen(), |c| c.text_color(theme.muted))
                    .child(fitted(screen.label(queue.clone())));
                let cut = cut(&queue, words_room(column, widths, name_room));
                whole_where_cut(named, told, ("queue", id), place, queue.into(), cut)
            }
            Column::Status => cells::status_cell(row, place, layout, whens, theme, screen),
            _ => {
                let mut said = words(column, row, whens);
                // A row not saved yet shows the folder it will go to, without that guess
                // written into the row (`names::planned_folder`).
                if column == Column::Folder && said.is_empty() {
                    let settings = &view.known.drawn;
                    said = edm_shell::app::names::planned_folder(
                        row,
                        &settings.folders.download_dir,
                        &mut settings.categories(),
                    )
                    .unwrap_or_default();
                }
                let said = SharedString::from(said);
                // Every column but the name and the status in the secondary colour, as Finder
                // draws a list's size, kind and date: the name is found first. The sizes and
                // speeds stood in the text's colour, as loud as the name.
                let worded = cell(column, widths)
                    .text_color(theme.muted)
                    .child(fitted(screen.label(said.clone())));
                let cut = cut(&said, words_room(column, widths, name_room));
                whole_where_cut(worded, told, (column.key(), id), place, said, cut)
            }
        })
        .collect()
}

/// What stands under the headings where the place chosen shows no row: as
/// `rows::empty_words` says it, and while nothing at all
/// is listed, the next step as a button and where links may be dropped.
/// Without it a new window was an empty table that said nothing.
pub fn empty(view: &Downloads, theme: Theme, cx: &mut Context<Downloads>) -> impl IntoElement {
    let screen = view.screen.clone();
    let filtered = !view.list.filter.read(cx).value().trim().is_empty();
    let (heading, line, next_step) =
        edm_desktop_base::rows::empty_words(!view.rows.is_empty(), filtered);
    // A phone has no browser extension and nothing is dropped on it: a link comes by Share.
    let line = if crate::platform::ON_A_PHONE && next_step {
        t(PHONE_EMPTY)
    } else {
        line
    };
    // A place with nothing in it yet says which, under its picture from the side panel:
    // "Nothing here" over "Nothing here yet." said nothing, twice.
    let empty_place = !next_step && !filtered;
    let heading: SharedString = empty_place
        .then(|| crate::window::sidebar::place_name(view))
        .flatten()
        .unwrap_or_else(|| heading.into());
    // The place's picture over every notice but a filter's, the first window's too: an empty
    // place had one and the empty list none, two designs of one notice.
    let picture = (!filtered).then(|| crate::window::sidebar::place_picture(view));
    div()
        .id("empty-list")
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(space::SECTION))
        .px(px(crate::widgets::native::MARGIN))
        .gap(px(space::XS))
        .children(picture.map(|path| {
            gpui::svg()
                .path(path)
                .size(px(EMPTY_PICTURE))
                .mb(px(space::S))
                .text_color(theme.muted)
        }))
        .child(
            div()
                .text_size(px(crate::widgets::native::SUBTITLE_TEXT))
                // A title's rank: larger and semibold (`docs/ui-design.md` rule 4); in regular
                // weight it stood barely apart from the line under it.
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(screen.label(heading)),
        )
        .child(
            div()
                .text_color(theme.muted)
                .child(screen.label(SharedString::from(line))),
        )
        .text_center()
        .when(next_step, |empty| {
            empty
                .child(
                    div().pt(px(space::M)).child(
                        // Plain, and named as the toolbar's Add URL is, the command it runs: the
                        // window's one filled button is that one (rule 1, gaps row E15).
                        crate::widgets::native::button(
                            "add-a-download",
                            t("Add URL").into(),
                            crate::platform::ON_A_PHONE,
                            theme,
                            &screen,
                        )
                        .on_click(cx.listener(|view, _, window, cx| {
                            // The keyboard back to the list: this button goes once a row is
                            // listed, and the focus it took went with it, so the menus' and the
                            // keys' commands reached nothing in the window.
                            window.focus(&view.focus, cx);
                            view.run(edm_shell::app::commands::Command::AddUrl, cx);
                        })),
                    ),
                )
                .when(!crate::platform::ON_A_PHONE, |empty| {
                    empty.child(
                        div()
                            .pt(px(space::M))
                            .text_size(px(crate::widgets::native::SMALL_TEXT))
                            .text_color(theme.muted)
                            .child(
                                screen.label(SharedString::from(t(
                                    crate::platform::drops::DROP_HINT,
                                ))),
                            ),
                    )
                })
        })
}

/// An empty place's picture over its notice, in points: the side panel's, large.
const EMPTY_PICTURE: f32 = 32.0;

/// What an empty list says of the next step on a phone.
pub(crate) const PHONE_EMPTY: &str = "Share a link to EDM from any app, or add one here.";

/// A section heading over a group of rows (`list::groups`): small, semibold and in the
/// secondary colour, as Finder's and the side panel's, standing where the file names start; a
/// row's height, so the lines are all of one; read as a heading, not a row.
fn group_heading(words: SharedString, theme: Theme, screen: &Screen) -> AnyElement {
    div()
        .id(gpui::ElementId::Name(format!("heading-{words}").into()))
        .role(Role::Heading)
        .aria_label(words.clone())
        .w_full()
        .h(px(ROW_HEIGHT))
        .px(px(space::L))
        .flex()
        .map(crate::window::mirror::row)
        .items_end()
        .pb(px(space::XS))
        .text_size(px(crate::widgets::native::SMALL_TEXT))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.muted)
        .child(screen.label(words))
        .into_any_element()
}

/// The rows of the place chosen.
pub fn rows(view: &Downloads, theme: Theme, cx: &mut Context<Downloads>) -> impl IntoElement {
    let screen = view.screen.clone();
    let count = view.line_count();
    uniform_list(
        "rows",
        count,
        cx.processor(move |this, range: std::ops::Range<usize>, window, cx| {
            // The rows are built as the list is laid out, after `render`:
            // part of the frame all the same (`costs::drawing`).
            let _drawing = edm_shell::app::costs::drawing();
            // Each cell a node of its own only while a screen reader reads
            // the window: nothing else asks for them (gaps row U23).
            let told = window.is_a11y_active();
            this.laid_out(range.clone(), cx);
            let categories = this.known.drawn.categories();
            let columns = columns(this);
            let widths = this.widths();
            let name_room = this.name_room(&columns, &widths);
            let list = cx.entity().downgrade();
            // Whether a chosen row is finished, asked once, the first time a
            // chosen row that is not needs to know: it carries the others.
            let chosen_finished = std::cell::OnceCell::new();
            let mut headings = Vec::new();
            let drawn = range
                .filter_map(|line| match this.line(line)? {
                    crate::window::list::Line::Heading(k) => {
                        headings.push((line, k));
                        None
                    }
                    crate::window::list::Line::Row { at, nth } => this
                        .list
                        .shown
                        .get(at)
                        .and_then(|&r| this.rows.get(r))
                        .map(|row| (line, at, nth, row)),
                })
                .map(|(line, i, nth, row)| {
                    let kind = this.list.places.placed(row, &categories).0;
                    let chosen = this.list.selected.contains(&row.id);
                    // A chosen row as Options marks its chosen page: the accent's soft tint and
                    // its bar at the leading edge, its words in their own colour (`chosen`).
                    let original = theme;
                    let theme = if chosen { theme.chosen() } else { theme };
                    // A finished row's file dragged out; and, in the list's own order, any
                    // row dragged onto another to stand there.
                    let reorders = this.list.sort.is_none();
                    let draggable = reorders
                        || crate::platform::dragout::may_carry(row)
                        || (chosen
                            && *chosen_finished.get_or_init(|| {
                                this.rows.iter().any(|r| {
                                    this.list.selected.contains(&r.id)
                                        && crate::platform::dragout::may_carry(r)
                                })
                            }));
                    let dragged = draggable.then(|| crate::platform::dragout::DraggedRow {
                        id: row.id,
                        list: list.clone(),
                        name: shown_name(row, &this.known.shown_names),
                        theme: original,
                    });
                    // Known by its download, not by where it is: the
                    // handlers below act on this row wherever a sort or a
                    // new row has put it by the time they run.
                    let id = row.id;
                    let drawn = div()
                        .id(("row", id as usize))
                        .role(Role::Row)
                        // What a screen reader says of it: its file and how
                        // it stands, as the row shows them (it said nothing).
                        .aria_label(spoken(row, &this.known.shown_names))
                        .aria_selected(chosen)
                        // Where the arrow keys stand, said as the keyboard's place while the
                        // list keeps the focus: moving the choice was silent to a screen reader.
                        .when(this.list.cursor == Some(id), |r| r.aria_active_descendant())
                        // Its place in the table, under the header's row.
                        .aria_row_index(i + 1)
                        .w_full()
                        .h(px(ROW_HEIGHT))
                        .px_1()
                        .flex()
                        // The columns from the right where the window is mirrored (gaps row U35).
                        .map(crate::window::mirror::row)
                        // The row's fill is a rounded card a little inside its line, the columns
                        // staying where the header puts them (issue 366).
                        .when(chosen || nth % 2 == 1, |r| {
                            r.relative().child(
                                div()
                                    .absolute()
                                    .top(px(1.0))
                                    .bottom(px(1.0))
                                    .left(px(space::XS))
                                    .right(px(space::XS))
                                    .rounded(px(space::CORNER_L))
                                    .bg(if chosen {
                                        original.chosen_soft()
                                    } else {
                                        theme.stripe
                                    })
                                    .when(chosen, |c| {
                                        c.child(crate::window::sidebar::chosen_bar(original))
                                    }),
                            )
                        })
                        .relative();
                    let element = pointer::row_handlers(drawn, id, dragged, reorders, original, cx)
                        .children(row_cells(
                            row,
                            this,
                            Layout {
                                columns: &columns,
                                widths: &widths,
                                told,
                                name_room,
                            },
                            kind,
                            theme,
                            &screen,
                        ))
                        // A row just added fades in, one taken off fades out.
                        .map(|row| cells::arriving(id, row))
                        .into_any_element();
                    (line, element)
                })
                .collect::<Vec<_>>();
            // The headings among them, each in its line's place.
            let mut drawn = drawn;
            for (line, k) in headings {
                let words = this.list.headings[k].1.clone();
                let at = drawn.partition_point(|(l, _)| *l < line);
                drawn.insert(at, (line, group_heading(words, theme, &screen)));
            }
            let drawn: Vec<AnyElement> = drawn.into_iter().map(|(_, d)| d).collect();
            drawn
        }),
    )
    .track_scroll(&view.list.scroll)
    .flex_1()
    // A sideways gesture is the table's, to move the columns (`list.rs`);
    // the rows took it as an up-and-down one.
    .map(|mut list| {
        list.style().restrict_scroll_to_axis = Some(true);
        list
    })
}

#[cfg(test)]
mod tests;
