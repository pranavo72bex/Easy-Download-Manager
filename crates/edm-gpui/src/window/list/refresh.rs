// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a wake reads and draws again, and what the list holds in place
//!: whether a wake draws, what a read may keep,
//! the rows in sight named and their files looked for off the window's thread, a
//! click by the row's download, and the row at the top of the view held.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use edm_core::{Entry, State};
use gpui::{AppContext, Context};

use super::{Downloads, IDLE, ROW_HEIGHT};

impl Downloads {
    /// What the window shows beside the rows that a wake's work may change
    /// without saying so: compared before and after it (`needs_drawing`).
    pub(super) fn shown_beside(&self) -> (usize, Option<Instant>, usize, bool, bool, usize) {
        (
            self.status.problems.len(),
            self.status.said.as_ref().map(|(_, at)| *at),
            self.questions.sheets.len(),
            self.menus.place_menu.is_some(),
            self.system.hidden,
            self.list.selected.len(),
        )
    }

    /// Whether what the window shows moves with the clock alone: a running
    /// download's figures, a retry's countdown, When done's, a sentence in
    /// the status bar about to go, a file's days before the Trash.
    pub(super) fn moves_with_time(&self) -> bool {
        self.session.countdown.is_some()
            || edm_desktop_base::rows::retrying_any()
            || self
                .status
                .said
                .as_ref()
                .is_some_and(|(_, at)| at.elapsed() < crate::window::statusbar::SAID_FOR + IDLE)
            || self.known.timed_rows > 0
    }

    /// The rows running, by id: what the hints look at (`Known::busy`), kept by the reads
    /// from what changed.
    pub(crate) fn running_rows(&self) -> Vec<Arc<Entry>> {
        self.known
            .busy
            .values()
            .filter(|r| r.state == State::Running)
            .cloned()
            .collect()
    }

    /// Whether a download is running, from the rows the reads keep (`Known::busy`).
    pub(crate) fn running_any(&self) -> bool {
        self.known.busy.values().any(|r| r.state == State::Running)
    }

    /// One read of the application into the window's rows (`Downloads::read`); whether
    /// anything the window shows may have changed.
    ///
    /// A row the queue did not change is the queue's own `Arc` again, so what changed is found
    /// by comparing pointers, once, in the session's read (`Read::changes`). Where the rows are
    /// the same in the same order, only the rows that changed are taken, given their sizes and
    /// compared: at 10,000 rows with a few downloads running, each read had looked at every row
    /// several times. Where only figures moved (a running download's bytes, rate,
    /// time left), the names, places and choice worked out from the rows stand. Where a few rows
    /// changed otherwise in place, what follows from those alone is worked out again
    /// (`restate`); every row's where a row was added, removed or moved (`place_every_row`);
    /// and the names of the rows on screen and of those chosen every two seconds while anything
    /// changes, as a waiting row's name follows its folder (`name_it_will_get_after`).
    pub(super) fn read_rows(&mut self) -> bool {
        let queue_changed = edm_shell::app::changes::take();
        let settings = self.backend.settings();
        let read = self.session.read(&self.backend, &settings);
        // What it detected and the problems it met are the tick's.
        let mut changed = queue_changed || !read.problems.is_empty();
        self.session.note_read(read.detected);
        self.status.problems.extend(read.problems);
        // What the read told beside the rows, which a row's words are said
        // from (ranges tried again, swarms, files taken by a later row, the
        // download limit).
        edm_desktop_base::rows::set_retrying(read.snapshot.retrying);
        edm_desktop_base::rows::set_swarms(read.snapshot.swarms);
        edm_desktop_base::rows::set_limit_holds(read.snapshot.allowance_spent);
        edm_desktop_base::rows::set_hold_times(self.backend.allowance_spent(), &settings.schedule);
        // What of the computer's state holds the rows: their reason.
        edm_desktop_base::rows::set_held_by(self.backend.held_by());
        // The window's rows are the last read's, in its order, as the queue's rows are compared
        // with: a size told by a dialog (rare) or a read of everything takes every row.
        let follows = !self.known.read_all
            && self.known.sizes_told.is_empty()
            && read.snapshot.rows.len() == self.rows.len();
        let taken = match read.changes.at() {
            Some(at) if follows => self.take_changed(&read.snapshot.rows, at),
            _ => self.take_every(read.snapshot.rows),
        };
        changed |= taken.changed || taken.moved;
        let moved = taken.moved;
        // Which rows were added is told here, by the ids the read held, and not by what is drawn:
        // a row scrolled into sight is not one added.
        if moved || !crate::window::table::list_known() {
            crate::window::table::list_read(self.rows.iter().map(|row| row.id));
        }
        // Once per read, as `ran_dry` asks: When done's for the next tick.
        self.session.note_dry(&self.rows);
        // Every row's finishing words where the rows are placed again, else
        // those of the rows that changed.
        self.keep_whens(&settings.general.language, moved, taken.finished_at);
        // Shown again where one of the rows that changed came into or left the place shown.
        let mut shown_moved = false;
        if moved {
            self.place_every_row(&settings);
        } else {
            // Rows changed in place in more than their figures (a state, a name, a queue): only
            // what follows from them is worked out again (`restate`).
            if !taken.restated.is_empty() {
                shown_moved = self.restate(&taken.restated, &settings);
            }
            if changed
                && self
                    .known
                    .named_at
                    .is_none_or(|at| at.elapsed() >= NAMES_EVERY)
            {
                // A waiting row's name follows its folder (a file of its name
                // arriving there makes it "name (1)"), so while anything changes
                // the rows on screen and those chosen are named again every two
                // seconds; the rest are named again when the list itself changes.
                // Every row named again every two seconds was, at 10,000 waiting
                // rows, 5,000 looks at the disk a second.
                self.known.named_at = Some(Instant::now());
                let seen = self.rows_seen();
                self.name_rows(&seen, &settings);
            }
        }
        // The frame this read is for is drawn with these settings, not a
        // second copy of them.
        self.known.drawn = std::rc::Rc::new(settings);
        self.known.drawn_fresh = true;
        // Sorted again where a figure it sorts by may have moved: where a
        // row that changed compares otherwise than it did under the sort
        // (the sort is of the rows alone, its ties kept in the rows' order).
        if moved || shown_moved || (changed && self.list.sort.is_some() && taken.sort_moved) {
            self.reshow();
        }
        // Before the first frame, the rows it shows named now that they are known, the rest
        // once it is drawn (`name_the_rest`).
        if self.known.names_owed && crate::port::FRAMES.load(Ordering::Relaxed) == 0 {
            self.name_first_screenful();
        }
        changed
    }

    /// The rows of a read, `rows`, all taken: given their sizes on disk and compared with the
    /// last read's, every one.
    fn take_every(&mut self, mut rows: Vec<Arc<Entry>>) -> Taken {
        let mut taken = Taken::default();
        // A finished row's size is its file's, read once from the disk.
        self.known.saved.apply(&mut rows);
        // A size told by a dialog stands only until the row has its own.
        if !self.known.sizes_told.is_empty() {
            self.known.sizes_told.retain(|id, _| {
                rows.iter().any(|r| {
                    r.id == *id && r.progress.total.is_none() && r.progress.downloaded == 0
                })
            });
            for row in &mut rows {
                if let Some(size) = self.known.sizes_told.get(&row.id) {
                    Arc::make_mut(row).progress.total = Some(*size);
                }
            }
        }
        let same_rows = rows.len() == self.rows.len()
            && rows
                .iter()
                .zip(&self.rows)
                .all(|(new, old)| new.id == old.id);
        taken.moved = !same_rows || std::mem::take(&mut self.known.read_all);
        if same_rows {
            for (new, old) in rows.iter().zip(&self.rows) {
                if Arc::ptr_eq(new, old) {
                    continue;
                }
                taken.changed = true;
                taken.finished_at.extend(new.finished_at);
                if !placed_alike(old, new) {
                    taken.moved = true;
                    break;
                }
            }
        }
        // Sorted again at any change, as every row was looked at.
        taken.sort_moved = true;
        self.known.timed_rows = rows.iter().filter(|r| timed(r)).count();
        self.known.deleting = rows.iter().filter(|r| r.delete_after.is_some()).count();
        self.known.busy = rows
            .iter()
            .filter(|r| busy(r))
            .map(|r| (r.id, Arc::clone(r)))
            .collect();
        self.rows = rows;
        taken
    }

    /// The rows at `at` of a read, `queue`, taken into the window's rows, which are the last
    /// read's in the same order: only they are given their sizes and compared, with the rows
    /// whose files were missing, looked for again (`SavedSizes::apply_at`).
    fn take_changed(&mut self, queue: &[Arc<Entry>], at: &[usize]) -> Taken {
        let mut taken = Taken::default();
        let mut olds: Vec<(usize, Arc<Entry>)> = at
            .iter()
            .filter_map(|&i| {
                let new = Arc::clone(queue.get(i)?);
                Some((i, std::mem::replace(self.rows.get_mut(i)?, new)))
            })
            .collect();
        // A row whose file was missing, unchanged in the queue: it was shown as the queue's.
        for i in self.known.saved.apply_at(&mut self.rows, at) {
            if let Some(row) = queue.get(i) {
                olds.push((i, Arc::clone(row)));
            }
        }
        for (i, old) in olds {
            let new = &self.rows[i];
            if Arc::ptr_eq(&old, new) {
                continue;
            }
            taken.changed = true;
            taken.finished_at.extend(new.finished_at);
            let sort_moved = self.list.sort.is_some_and(|(column, _)| {
                edm_desktop_base::columns::compare(column, &old, new) != std::cmp::Ordering::Equal
            });
            taken.sort_moved |= sort_moved;
            self.known.timed_rows = (self.known.timed_rows + usize::from(timed(new)))
                .saturating_sub(usize::from(timed(&old)));
            self.known.deleting = (self.known.deleting + usize::from(new.delete_after.is_some()))
                .saturating_sub(usize::from(old.delete_after.is_some()));
            if busy(new) {
                self.known.busy.insert(new.id, Arc::clone(new));
            } else {
                self.known.busy.remove(&new.id);
            }
            // Changed in more than its figures: what follows from it is worked out again,
            // for it alone where the rest stand (`restate`).
            if !placed_alike(&old, new) {
                taken.restated.push((i, old));
            }
        }
        taken
    }

    /// Keeps the words for when each row finished (`format::Whens`), as the
    /// queue is read: worked out in a frame, they asked the disk for the
    /// time zone. Every row's where `all` (the rows were
    /// placed again) or the day, zone or `language` changed; otherwise those
    /// of the rows that changed, `finished_at`.
    pub(super) fn keep_whens(&mut self, language: &str, all: bool, finished_at: Vec<u64>) {
        if self.known.whens.renew(language) || all {
            self.known
                .whens
                .keep(self.rows.iter().filter_map(|row| row.finished_at));
        } else {
            self.known.whens.keep(finished_at);
        }
    }

    /// Looks for the files of the finished rows on screen and of those
    /// chosen, off the window's thread, at most once a second, and draws
    /// again where one is found gone or back: a row's "File missing", and
    /// the commands that need its file, read what was found
    /// (`rows::gone`), not the disk as each frame is drawn.
    pub(crate) fn look_for_files(&mut self, cx: &mut Context<Self>) {
        if self.known.looking_for_files
            || self
                .known
                .files_looked
                .is_some_and(|at| at.elapsed() < LOOK_EVERY)
        {
            return;
        }
        let on_screen = self
            .list
            .shown
            .get(self.list.visible.clone())
            .unwrap_or_default()
            .iter()
            .filter_map(|&r| self.rows.get(r))
            .map(|r| &**r);
        let files: Vec<(edm_core::Id, String)> = on_screen
            .chain(self.chosen())
            .filter(|r| !r.path.is_empty())
            .map(|r| (r.id, r.path.clone()))
            .collect();
        self.known.files_looked = Some(Instant::now());
        if files.is_empty() {
            return;
        }
        self.known.looking_for_files = true;
        let found = cx.background_spawn(async move { edm_desktop_base::rows::look_for(files) });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |this, cx| {
                this.known.looking_for_files = false;
                if edm_desktop_base::rows::set_looked(found) {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Names the rows at `which` (places in `rows`) by the name each file
    /// will get, with the earlier rows of the same name the last whole read
    /// counted (`earlier`).
    pub(super) fn name_rows(&mut self, which: &[usize], settings: &edm_shell::Settings) {
        let mut categories = settings.categories();
        for &at in which {
            let Some(row) = self.rows.get(at) else {
                continue;
            };
            let name = edm_shell::app::names::name_it_will_get_after(
                &self.rows,
                row,
                &settings.folders.download_dir,
                &mut categories,
                Some(self.known.earlier.get(&row.id).copied().unwrap_or(0)),
            );
            self.known.shown_names.insert(row.id, name);
        }
    }

    /// Where in `rows` the rows on screen and those chosen are.
    pub(super) fn rows_seen(&self) -> Vec<usize> {
        let mut seen: Vec<usize> = self
            .list
            .shown
            .get(self.list.visible.clone())
            .unwrap_or_default()
            .to_vec();
        seen.extend(
            self.list
                .selected
                .iter()
                .filter_map(|id| self.list.positions.get(id))
                .filter_map(|&at| self.list.shown.get(at).copied()),
        );
        seen.sort_unstable();
        seen.dedup();
        seen
    }

    /// Which rows the list shows, in order: those in the place chosen,
    /// sorted as chosen.
    pub(super) fn reshow(&mut self) {
        // The row at the top of the view, held there below.
        let top = self.top_row();
        let categories = self.known.drawn.categories();
        let mut shown: Vec<usize> = (0..self.rows.len())
            .filter(|&i| {
                self.list
                    .places
                    .within(&self.list.place, &self.rows[i], &categories)
                    && self
                        .list
                        .places
                        .matches_filter(&self.list.filter_text, &self.rows[i])
            })
            .collect();
        if let Some((column, up)) = self.list.sort {
            let rows = &self.rows;
            shown.sort_by(|&a, &b| {
                let order = edm_desktop_base::columns::compare(column, &rows[a], &rows[b]);
                if up {
                    order
                } else {
                    order.reverse()
                }
            });
        } else {
            // Unsorted, the newest download is on top.
            shown.reverse();
        }
        self.list.positions = shown
            .iter()
            .enumerate()
            .filter_map(|(at, &r)| self.rows.get(r).map(|row| (row.id, at)))
            .collect();
        self.list.shown = shown;
        self.group();
        // Rows added or taken away above the view, or a sort, no longer
        // move what is in it: the row that was at its top stays there.
        if let Some((id, was, height, offset)) = top {
            if let Some(&now) = self.list.positions.get(&id) {
                let now = self.line_of(now);
                let held = holding_top(offset, height, was, now);
                if held != offset {
                    let state = self.list.scroll.0.borrow();
                    let x = state.base_handle.offset().x;
                    state.base_handle.set_offset(gpui::point(x, gpui::px(held)));
                }
            }
        }
    }

    /// The list laid out `range` on screen: its files are looked for at
    /// once where it moved.
    pub(crate) fn laid_out(&mut self, range: std::ops::Range<usize>, cx: &mut Context<Self>) {
        let range = self.rows_on(range);
        if self.list.visible != range {
            self.list.visible = range;
            self.known.files_looked = None;
            self.look_for_files(cx);
            // The rows come into sight named at the next read (`read`).
            self.known.named_at = None;
        }
    }

    /// The row at the top of the list's view, the line it is on (`groups`), the
    /// rows' height and how far the list is scrolled (both in points); none
    /// before the list is first laid out.
    pub(super) fn top_row(&self) -> Option<(edm_core::Id, usize, f32, f32)> {
        let state = self.list.scroll.0.borrow();
        // Not laid out yet: nothing on screen to hold.
        state.last_item_size?;
        // A card's height at a phone's width, a table row's at a desktop's.
        let height = f32::from(crate::window::zoom::px(if self.layout.narrow.laid_out {
            crate::window::narrow::CARD_HEIGHT
        } else {
            ROW_HEIGHT
        }));
        let offset = f32::from(state.base_handle.offset().y);
        if height <= 0.0 {
            return None;
        }
        // The line at the top, or under a heading there the row after it.
        let line = (-offset / height).floor().max(0.0) as usize;
        let (line, at) = match self.line(line)? {
            super::Line::Row { at, .. } => (line, at),
            super::Line::Heading(k) => (line + 1, self.headings()[k].0),
        };
        Some((self.id_at(at)?, line, height, offset))
    }
}

/// What a read took into the window's rows (`Downloads::read_rows`).
#[derive(Default)]
struct Taken {
    /// A row is not the entry it was.
    changed: bool,
    /// A row was added, taken away or moved, or every row was taken and one changed in more
    /// than its figures: names, places and the rows shown are worked out again, every row's.
    moved: bool,
    /// Where the rows are the same in the same order, the places of those changed in more than
    /// their figures, each with the row it was: what follows from them alone is worked out
    /// again (`restate`).
    restated: Vec<(usize, Arc<Entry>)>,
    /// A changed row compares otherwise than it did under the sort chosen.
    sort_moved: bool,
    /// When the changed rows finished, for their words (`keep_whens`).
    finished_at: Vec<u64>,
}

/// Whether what `row` shows moves with the clock: a running download's figures, a file's days
/// before the Trash.
fn timed(row: &Entry) -> bool {
    row.state == State::Running || row.delete_after.is_some()
}

/// Whether the tick's own looks need `row` (`Known::busy`): the taskbar shows the running,
/// the paused and a failure of the last minute; the clock, the speeds and the hints go by the
/// running.
pub(super) fn busy(row: &Entry) -> bool {
    matches!(row.state, State::Running | State::Paused | State::Failed(_))
}

/// Whether a wake draws the window again: where the read found a change,
/// a request was answered (what it did is to be seen), something shown
/// moves with the clock, or the wake's work changed what stands beside the
/// rows.
pub(super) fn needs_drawing(read_changed: bool, answered: bool, timed: bool, beside: bool) -> bool {
    read_changed || answered || timed || beside
}

/// The choice after a click on row `id`, at `position` in the list as
/// shown, with ⌘ (`toggle`) or ⇧ (`range`) held: from `anchor`'s position
/// to it with ⇧ (`shown`, every row's id in order), it added or taken away
/// with ⌘, else it alone. The choice, and its new anchor (none with ⇧,
/// which keeps the one it ran from).
pub(super) fn clicked(
    mut selected: std::collections::BTreeSet<edm_core::Id>,
    anchor: Option<usize>,
    shown: &[edm_core::Id],
    id: edm_core::Id,
    position: usize,
    toggle: bool,
    range: bool,
) -> (
    std::collections::BTreeSet<edm_core::Id>,
    Option<edm_core::Id>,
) {
    if range {
        let from = anchor.unwrap_or(position);
        let (low, high) = (from.min(position), from.max(position));
        let chosen = shown
            .get(low..=high)
            .unwrap_or_default()
            .iter()
            .copied()
            .collect();
        return (chosen, None);
    }
    if toggle {
        if !selected.remove(&id) {
            selected.insert(id);
        }
        return (selected, Some(id));
    }
    ([id].into(), Some(id))
}

/// Where the list is scrolled to (`offset`, 0 at its top and less below
/// it, as GPUI keeps it) so the row at the top of the view, which was at
/// `was` in the list and is now at `now`, stays where it was in the view;
/// each row `height` tall. A list at its very top stays there, rows added
/// above in sight, as a new download is looked for there.
pub(super) fn holding_top(offset: f32, height: f32, was: usize, now: usize) -> f32 {
    if offset >= 0.0 || height <= 0.0 {
        return offset;
    }
    offset - (now as f32 - was as f32) * height
}

/// Whether two reads of a row differ only in its figures (bytes, rate,
/// time left), which neither its name, its place, nor whether it is chosen
/// follows from.
pub(super) fn placed_alike(old: &Entry, new: &Entry) -> bool {
    old.state == new.state
        && old.path == new.path
        && old.filename == new.filename
        && old.url == new.url
        && old.save_dir == new.save_dir
        && old.save_name == new.save_name
        && old.category == new.category
        && old.queue == new.queue
}

/// How often, at most, the rows on screen and those chosen are named again
/// while only figures change (`Downloads::read`).
pub(super) const NAMES_EVERY: Duration = Duration::from_secs(2);

/// How often, at most, the files of the rows on screen are looked for
/// (`Downloads::look_for_files`).
pub(super) const LOOK_EVERY: Duration = Duration::from_secs(1);

#[cfg(test)]
mod tests {
    use super::{clicked, holding_top, needs_drawing};
    /// A click acts on the row clicked, though a sort moved it between the
    /// frame it was drawn in and the click: the frame put download 2 at
    /// the second place, and the sort put download 3 there.
    #[test]
    fn a_click_acts_on_the_row_clicked_after_a_sort_moved_it() {
        // As drawn: 1, 2, 3; the click is on download 2.
        let clicked_id = [1u64, 2, 3][1];
        // Sorted again before the click is handled: 3 now at the second
        // place, 2 at the first.
        let now = [2u64, 3, 1];
        let at = now.iter().position(|&id| id == clicked_id).unwrap();
        let (chosen, anchor) =
            clicked(Default::default(), None, &now, clicked_id, at, false, false);
        assert_eq!(chosen.into_iter().collect::<Vec<_>>(), vec![2]);
        assert_eq!(anchor, Some(2));
        // ⇧ from the anchor, by where the rows are now.
        let (chosen, anchor) = clicked(Default::default(), Some(0), &now, 1, 2, false, true);
        assert_eq!(chosen.into_iter().collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(anchor, None, "a ⇧-click leaves the anchor where it was");
        // ⌘ adds, and takes away again.
        let (chosen, _) = clicked([2].into(), None, &now, 3, 1, true, false);
        assert_eq!(chosen.iter().copied().collect::<Vec<_>>(), vec![2, 3]);
        let (chosen, _) = clicked(chosen, None, &now, 3, 1, true, false);
        assert_eq!(chosen.into_iter().collect::<Vec<_>>(), vec![2]);
    }

    /// ⇧-click extends from the row last clicked, not from the topmost row
    /// chosen.
    #[test]
    fn shift_click_extends_from_the_row_last_clicked() {
        let rows: Vec<u64> = (1..=10).collect();
        // Row 1 chosen, then row 5 added with ⌘: row 5 is where a ⇧-click
        // now extends from.
        let (chosen, anchor) = clicked(Default::default(), None, &rows, 1, 0, false, false);
        let anchor_at = |a: Option<u64>| a.and_then(|a| rows.iter().position(|r| *r == a));
        let (chosen, anchor) = clicked(chosen, anchor_at(anchor), &rows, 5, 4, true, false);
        assert_eq!(anchor, Some(5));
        let (chosen, kept) = clicked(chosen, anchor_at(anchor), &rows, 8, 7, false, true);
        assert_eq!(chosen, (5..=8).collect());
        assert_eq!(kept, None, "the anchor stays where it was");
        // And again from the same place, the other way.
        let (chosen, _) = clicked(chosen, anchor_at(anchor), &rows, 3, 2, false, true);
        assert_eq!(chosen, (3..=5).collect());
    }

    /// The row at the top of the view stays there while rows are added or
    /// taken away above it, half a row scrolled past as it was; a list at
    /// its top stays at its top.
    #[test]
    fn the_top_row_holds_its_place_as_rows_come_and_go_above_it() {
        let h = 22.0;
        // Row 10 at the top, half of it scrolled past.
        let offset = -10.5 * h;
        // Two rows added above: it is the twelfth now.
        assert_eq!(holding_top(offset, h, 10, 12), -12.5 * h);
        // Five taken away above: the fifth.
        assert_eq!(holding_top(offset, h, 10, 5), -5.5 * h);
        // Nothing moved above it.
        assert_eq!(holding_top(offset, h, 10, 10), offset);
        // At the very top: the rows added are in sight.
        assert_eq!(holding_top(0.0, h, 0, 3), 0.0);
    }

    /// A wake that changed nothing shown draws nothing.
    #[test]
    fn a_wake_that_changed_nothing_draws_nothing() {
        assert!(!needs_drawing(false, false, false, false));
        assert!(needs_drawing(true, false, false, false));
        assert!(needs_drawing(false, true, false, false));
        assert!(needs_drawing(false, false, true, false));
        assert!(needs_drawing(false, false, false, true));
    }
}
