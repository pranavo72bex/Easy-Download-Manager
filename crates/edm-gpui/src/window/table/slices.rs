// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A running download's bar as its parallel range slices (the maintainer, 2026-12-14:
//! "implement the parallel range slices progress bar"): one block per range the engine
//! fetches at once, each as wide as its share of the file, filling as its bytes come. A slice
//! waiting is the bare track; one fetching fills in the bar's colour (teal where it rides the
//! second network) with a sheen at its leading edge; one done springs and locks solid. Read
//! from the plan and ledgers on disk (`DownloadList::connections`), twice a second.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::time::{Duration, Instant};

use edm_core::{Connection, Entry, State};
use gpui::{div, prelude::*, AnyElement, Context};

use crate::window::list::Downloads;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// A whole block's orange, as the maintainer's picture (2026-12-17).
const FIRST: u32 = 0xee7d31;
/// The block being filled: a deeper orange.
const FILLING: u32 = 0xe0622a;
/// A slice's colour on the second network: the reference's mirror stream, burnt orange.
const SECOND: u32 = 0xc2410c;
/// How strong an empty container's orange is: a pale tint of [`FIRST`].
const EMPTY: f32 = 0.18;

/// The blocks' height, width, gap and corner, in points: rounded squares, as the maintainer's
/// picture (2026-12-17).
const HEIGHT: f32 = 10.0;
const BLOCK_W: f32 = 10.0;
const GAP: f32 = 2.5;
const CORNER: f32 = 2.5;

/// How often the slices are read again.
const READ_EVERY: Duration = Duration::from_millis(500);
/// How often while a running download has no slices drawn yet (a one-range one stays here).
const READ_UNSEEN_EVERY: Duration = Duration::from_millis(100);

thread_local! {
    /// Each running download's slices, as last read.
    static SLICES: RefCell<HashMap<u64, Vec<Connection>>> = RefCell::new(HashMap::new());
    /// When the slices were last asked for, and whether a read is under way.
    static READ_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    static READING: Cell<bool> = const { Cell::new(false) };
    /// A waiting slice clicked, to be fetched next: its download and first byte.
    static CLICKED: Cell<Option<(u64, u64)>> = const { Cell::new(None) };
    /// How many slices each running download is expected to have, before its slices are read:
    /// its empty containers are drawn first.
    static EXPECTED: RefCell<HashMap<u64, usize>> = RefCell::new(HashMap::new());
    /// How many blocks each download's bar last drew, for its finish.
    static LAST: RefCell<HashMap<u64, usize>> = RefCell::new(HashMap::new());
}

/// The running downloads' slices asked for again, at most twice a second, off the window's
/// thread; those no longer running forgotten.
pub(crate) fn refresh_slices(view: &Downloads, cx: &mut Context<Downloads>) {
    if let Some((id, from)) = CLICKED.take() {
        let queue = view.backend.queue.clone();
        drop(
            view.backend
                .on_runtime(async move { queue.fetch_from(id, from).await }),
        );
    }
    let running: Vec<edm_core::Id> = view
        .known
        .busy
        .values()
        .filter(|r| r.state == State::Running)
        .map(|r| r.id)
        .collect();
    // Its own count, else Auto's by size, else the setting's (the server may allow fewer; the
    // first read then corrects it within a tenth of a second).
    let d = &view.known.drawn.downloads;
    EXPECTED.with(|e| {
        let mut e = e.borrow_mut();
        e.clear();
        for r in view
            .known
            .busy
            .values()
            .filter(|r| r.state == State::Running)
        {
            let n = match (r.slices, d.slices_auto, r.progress.total) {
                (n, _, _) if n > 0 => n as usize,
                (_, true, Some(size)) => edm_core::slices_for(size),
                (_, true, None) => 1,
                _ => d.connections,
            };
            e.insert(r.id, n);
        }
    });
    if running.is_empty() {
        SLICES.with(|s| s.borrow_mut().clear());
        return;
    }
    // One just started, or not yet drawn as slices, is read at once (issue 360: the slices
    // showed half a second or more after its plain bar).
    let unseen = SLICES.with(|s| {
        let s = s.borrow();
        running
            .iter()
            .any(|id| s.get(id).is_none_or(|c| c.len() < 2))
    });
    let every = if unseen {
        READ_UNSEEN_EVERY
    } else {
        READ_EVERY
    };
    let due = READ_AT.get().is_none_or(|at| at.elapsed() >= every);
    if READING.get() || !due {
        return;
    }
    READING.set(true);
    READ_AT.set(Some(Instant::now()));
    let queue = view.backend.queue.clone();
    let read = view.backend.on_runtime(async move {
        let mut all = HashMap::new();
        for id in running {
            all.insert(id, queue.connections(id).await);
        }
        all
    });
    cx.spawn(async move |this, cx| {
        let read = read.await;
        READING.set(false);
        if let Some(mut read) = read {
            // In the file's order: a range split off is listed after the others.
            for slices in read.values_mut() {
                slices.sort_by_key(|c| c.start);
            }
            SLICES.with(|s| *s.borrow_mut() = read);
            let _ = this.update(cx, |_, cx| cx.notify());
        }
    })
    .detach();
}

/// The download's bar as its slices, where it runs in two or more; none otherwise (the plain
/// bar then draws it).
pub(crate) fn slices_bar(row: &Entry, _theme: Theme) -> Option<AnyElement> {
    if row.state != State::Running {
        return None;
    }
    let Some(slices) = SLICES.with(|s| s.borrow().get(&row.id).cloned()) else {
        // Not read yet: the containers it will fill, empty.
        let n = EXPECTED.with(|e| e.borrow().get(&row.id).copied())?;
        return (n >= 2).then(|| containers(row.id, n));
    };
    if slices.len() < 2 {
        return None;
    }
    LAST.with(|l| l.borrow_mut().insert(row.id, slices.len()));
    let count = slices.len();
    let mut frame = None;
    let blocks: Vec<_> = slices
        .iter()
        .enumerate()
        .map(|(i, slice)| {
            let f = (slice.done as f32 / span(slice) as f32).min(1.0);
            let fetching = slice.started && f < 1.0;
            let waiting = !slice.started && slice.done == 0;
            let (id, from) = (row.id, slice.start);
            let key = row.id.wrapping_mul(1 << 8) ^ i as u64;
            let (level, asks) = super::cells::level(key, f, READ_EVERY);
            if frame.is_none() {
                frame = asks;
            }
            let colour = if slice.second { SECOND } else { FIRST };
            let tip = tip(i, count, slice);
            block()
                .id(("slice", key))
                .bg(shade(colour, level))
                // The square being fetched is ringed in the deeper orange.
                .when(fetching, |b| b.border_1().border_color(gpui::rgb(FILLING)))
                // A waiting slice clicked is fetched next.
                .when(waiting, |b| {
                    b.cursor_pointer().on_click(move |_, window, _| {
                        CLICKED.set(Some((id, from)));
                        window.refresh();
                    })
                })
                .tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
                })
                .into_any_element()
        })
        .collect();
    Some(grid(blocks, frame))
}

/// How full each block of `row`'s bar is, for a window that draws them its own size: its slices
/// as last read, else even blocks filled in turn.
pub(crate) fn shares(row: &Entry) -> Vec<f32> {
    if row.state == State::Running {
        if let Some(slices) = SLICES.with(|s| s.borrow().get(&row.id).cloned()) {
            if slices.len() >= 2 {
                return slices
                    .iter()
                    .map(|s| (s.done as f32 / span(s) as f32).min(1.0))
                    .collect();
            }
        }
    }
    let f = row.progress.fraction().unwrap_or(0.0) as f32;
    (0..BLOCKS)
        .map(|i| (f * BLOCKS as f32 - i as f32).clamp(0.0, 1.0))
        .collect()
}

/// A block's colour, `level` of it filled.
pub(crate) fn block_colour(level: f32) -> gpui::Hsla {
    shade(FIRST, level)
}

/// A slice's span in bytes, at least one.
fn span(slice: &Connection) -> u64 {
    (slice.end - slice.start).saturating_add(1).max(1)
}

/// What the pointer over a slice is told: which it is, its bytes and how far it is.
fn tip(i: usize, count: usize, slice: &Connection) -> gpui::SharedString {
    use edm_desktop_base::format::bytes;
    let percent = (slice.done as f64 * 100.0 / span(slice) as f64).floor() as u64;
    format!(
        "{:02} / {:02} · {} – {} · {}%",
        i + 1,
        count,
        bytes(slice.start),
        bytes(slice.end.saturating_add(1)),
        percent.min(100),
    )
    .into()
}

/// How many even blocks a bar without slices is drawn as (the maintainer's picture,
/// 2026-12-15).
const BLOCKS: usize = 10;

/// How many squares a line holds before the grid wraps, as a contribution graph's rows: 32
/// slices are two lines of 16 (the maintainer, 2026-12-17: "like github contribution graph").
const COLUMNS: usize = 16;

/// A square's colour `level` of the way from its empty tint to `colour`: it deepens as it fills.
fn shade(colour: u32, level: f32) -> gpui::Hsla {
    gpui::Hsla::from(gpui::rgb(colour)).opacity(EMPTY + (1.0 - EMPTY) * level.clamp(0.0, 1.0))
}

/// One square, its size fixed however many there are, narrowed only where a line of
/// [`COLUMNS`] is wider than the row.
fn block() -> gpui::Div {
    div()
        .w_full()
        .max_w(px(BLOCK_W))
        .h(px(HEIGHT))
        .rounded(px(CORNER))
}

/// Squares in a grid of up to [`COLUMNS`] a line, with the frame request of any still gliding. Where
/// the row is narrower the squares narrow, never a third line: a phone's card is a fixed
/// height, and 32 slices wrapped there ran under the next card. More than 32 (the engine
/// splits slices as connections free up) are two longer lines: three ran over the row's name.
fn grid(blocks: Vec<AnyElement>, frame: Option<AnyElement>) -> AnyElement {
    let n = blocks.len();
    let columns = n.clamp(1, COLUMNS).max(n.div_ceil(2));
    div()
        .mt(px(crate::widgets::space::XXS))
        .w_full()
        .max_w(px(columns as f32 * (BLOCK_W + GAP) - GAP))
        .grid()
        .grid_cols(columns as u16)
        .gap(px(GAP))
        .children(blocks)
        .children(frame)
        .into_any_element()
}

/// `n` empty containers, as a bar's slices are drawn before any is filled.
fn containers(id: u64, n: usize) -> AnyElement {
    LAST.with(|l| l.borrow_mut().insert(id, n));
    grid(
        (0..n)
            .map(|_| block().bg(shade(FIRST, 0.0)).into_any_element())
            .collect(),
        None,
    )
}

/// A just-finished download's bar: as many squares as it last drew, all whole, then faded out
/// (never a plain line at its end: the maintainer, 2026-12-17).
pub(crate) fn finished_blocks(id: u64, delta: f32) -> AnyElement {
    let n = LAST
        .with(|l| l.borrow().get(&id).copied())
        .unwrap_or(BLOCKS);
    let fade = if delta < 0.5 {
        1.0
    } else {
        2.0 * (1.0 - delta)
    };
    grid(
        (0..n)
            .map(|_| {
                block()
                    .bg(shade(FIRST, 1.0).opacity(fade))
                    .into_any_element()
            })
            .collect(),
        None,
    )
}

/// A download no longer running or finishing: its count is forgotten.
pub(crate) fn forget(id: u64) {
    LAST.with(|l| l.borrow_mut().remove(&id));
}

/// A download's bar as [`BLOCKS`] even squares filled in turn, `f` of the way, each deepening
/// as its share fills. Where `tint` is given (stopped, failed), the squares are that colour.
pub(crate) fn blocks_bar(
    id: u64,
    f: f32,
    tint: Option<gpui::Hsla>,
    moving: bool,
    _theme: Theme,
) -> AnyElement {
    let f = f.clamp(0.0, 1.0);
    if moving {
        LAST.with(|l| l.borrow_mut().insert(id, BLOCKS));
    }
    let mut frame = None;
    let blocks = (0..BLOCKS)
        .map(|i| {
            let part = (f * BLOCKS as f32 - i as f32).clamp(0.0, 1.0);
            let key = id.wrapping_mul(1 << 8) ^ (0x80 | i as u64);
            let (level, asks) = super::cells::level(key, part, READ_EVERY);
            if frame.is_none() {
                frame = asks;
            }
            let colour = match tint {
                Some(t) => t.opacity(EMPTY + (1.0 - EMPTY) * level),
                None => shade(FIRST, level),
            };
            block()
                .bg(colour)
                .when(moving && part > 0.0 && part < 1.0, |b| {
                    b.border_1().border_color(gpui::rgb(FILLING))
                })
                .into_any_element()
        })
        .collect();
    grid(blocks, frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slice(start: u64, end: u64, done: u64) -> Connection {
        Connection {
            start,
            end,
            done,
            started: true,
            second: false,
            network: 0,
        }
    }

    /// A slice's tip says which it is of how many, its bytes and how far it is.
    #[test]
    fn a_slices_tip_names_it_its_bytes_and_its_share() {
        let tip = tip(2, 8, &slice(0, 999, 640));
        assert!(tip.starts_with("03 / 08 · "), "{tip}");
        assert!(tip.ends_with(" · 64%"), "{tip}");
    }

    /// A download running in one range keeps the plain bar; in two or more, its slices.
    #[test]
    fn slices_are_drawn_for_two_ranges_or_more() {
        let mut row: Entry = serde_json::from_value(serde_json::json!({
            "id": 9_000_001,
            "url": "http://e.com/f",
            "state": serde_json::to_value(State::Running).unwrap(),
            "progress": {"downloaded": 5, "total": 20, "speed": 1.0},
            "filename": "f",
        }))
        .unwrap();
        let theme = Theme::of(gpui::WindowAppearance::Light, crate::window::theme::Look::Light);
        SLICES.with(|s| s.borrow_mut().insert(row.id, vec![slice(0, 9, 5)]));
        assert!(slices_bar(&row, theme).is_none());
        SLICES.with(|s| {
            s.borrow_mut()
                .insert(row.id, vec![slice(0, 9, 5), slice(10, 19, 0)])
        });
        assert!(slices_bar(&row, theme).is_some());
        row.state = State::Paused;
        assert!(slices_bar(&row, theme).is_none());
    }

    thread_local! {
        static BAR_H: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
    }

    struct SixtyFour(Entry);

    impl gpui::Render for SixtyFour {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let bar = slices_bar(&self.0, Theme::of(gpui::WindowAppearance::Light, Look::Light)).unwrap();
            div()
                .w(px(300.0))
                .flex()
                .flex_col()
                .on_children_prepainted(|b, _, _| {
                    BAR_H.with(|h| h.set(f32::from(b[0].size.height)))
                })
                .child(bar)
        }
    }

    /// A row with more than 32 slices (the engine splits them as connections free up) draws two
    /// longer lines, never three: three ran over the row's name (contract B110, 2026-12-18). So
    /// sixty-four slices are two lines of thirty-two, and the bar stands two squares tall.
    #[test]
    fn more_than_thirty_two_slices_are_two_lines() {
        let row: Entry = serde_json::from_value(serde_json::json!({
            "id": 9_000_064,
            "url": "http://e.com/f",
            "state": serde_json::to_value(State::Running).unwrap(),
            "progress": {"downloaded": 5, "total": 6400, "speed": 1.0},
            "filename": "f",
        }))
        .unwrap();
        SLICES.with(|s| {
            s.borrow_mut().insert(
                row.id,
                (0..64).map(|i| slice(i * 100, i * 100 + 99, 0)).collect(),
            )
        });
        let mut cx = gpui::TestAppContext::single();
        cx.update(gpui_component::init);
        cx.open_window(gpui::size(px(400.0), px(200.0)), |_, _| SixtyFour(row));
        cx.run_until_parked();
        let h = BAR_H.with(|h| h.get());
        let two = 2.0 * HEIGHT + GAP;
        assert!((h - two).abs() < 0.5, "bar is {h} high, not {two}");
    }
}
