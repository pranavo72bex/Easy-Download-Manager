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
use gpui::{div, prelude::*, relative, AnyElement, Context};

use crate::widgets::motion;
use crate::window::list::Downloads;
use crate::window::theme::Theme;
use crate::window::zoom::px;

/// A slice's colour on the second network: the reference's mirror stream.
const SECOND: u32 = 0x6366f1;
/// A slice's colour on the first network: the reference's blue.
const FIRST: u32 = 0x2b7fe0;

/// The blocks' height, and the gap and corner between them, in points: 8 tall, 2 apart and
/// round, however many there are.
const HEIGHT: f32 = 8.0;
/// A block's width: twice its height, the maintainer's picture's shape (2026-12-15).
const BLOCK_W: f32 = 16.0;
const GAP: f32 = 2.0;
const CORNER: f32 = 2.0;

/// How often the slices are read again.
const READ_EVERY: Duration = Duration::from_millis(500);
/// How often while a running download has no slices drawn yet (a one-range one stays here).
const READ_UNSEEN_EVERY: Duration = Duration::from_millis(100);

thread_local! {
    /// Each running download's slices, as last read.
    static SLICES: RefCell<HashMap<u64, Vec<Connection>>> = RefCell::new(HashMap::new());
    /// When each slice was first seen whole, for its pop.
    static LOCKED: RefCell<HashMap<(u64, usize), Instant>> = RefCell::new(HashMap::new());
    /// When the slices were last asked for, and whether a read is under way.
    static READ_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    static READING: Cell<bool> = const { Cell::new(false) };
    /// A waiting slice clicked, to be fetched next: its download and first byte.
    static CLICKED: Cell<Option<(u64, u64)>> = const { Cell::new(None) };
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
    if running.is_empty() {
        SLICES.with(|s| s.borrow_mut().clear());
        LOCKED.with(|l| l.borrow_mut().clear());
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
pub(crate) fn slices_bar(row: &Entry, theme: Theme) -> Option<AnyElement> {
    if row.state != State::Running {
        return None;
    }
    let slices = SLICES.with(|s| s.borrow().get(&row.id).cloned())?;
    if slices.len() < 2 {
        return None;
    }
    // Every block its full size however many (the maintainer, 2026-12-15: "the square got so
    // small in 32 connections"); a row too narrow wraps them.
    let (gap, corner) = (GAP, CORNER);
    let count = slices.len();
    let mut moving = false;
    let blocks = slices.iter().enumerate().map(|(i, slice)| {
        let f = slice.done as f32 / span(slice) as f32;
        let done = f >= 1.0;
        let fetching = slice.started && !done;
        let waiting = !slice.started && slice.done == 0;
        let (id, from) = (row.id, slice.start);
        moving |= fetching;
        let colour = if slice.second {
            gpui::rgb(SECOND).into()
        } else {
            block_colour(i, theme)
        };
        let colour = if done {
            colour
        } else {
            colour.opacity(0.85 + 0.15 * super::cells::breath())
        };
        let pop = if done { popped(row.id, i) } else { 1.0 };
        let key = row.id.wrapping_mul(1 << 8) ^ i as u64;
        let fill = div().h_full().bg(colour);
        let tip = tip(i, count, slice);
        div()
            .id(("slice", key))
            .relative()
            // Many slices narrow to share one line, so a running row keeps its height.
            .flex_shrink(1.0)
            .min_w(px(1.0))
            .w(px(BLOCK_W))
            .h(px(HEIGHT * pop))
            .rounded(px(corner))
            .overflow_hidden()
            .bg(theme.separator)
            .when(crate::window::mirror::rtl(), |s| {
                s.flex().flex_row_reverse()
            })
            .child(super::cells::glided_over(key, f.min(1.0), fill, READ_EVERY))
            .when(fetching, |s| s.children(edge_sheen(f)))
            // A waiting slice clicked is fetched next.
            .when(waiting, |s| {
                s.cursor_pointer().on_click(move |_, window, _| {
                    CLICKED.set(Some((id, from)));
                    window.refresh();
                })
            })
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
            })
    });
    Some(
        div()
            .mt(px(crate::widgets::space::XXS))
            .w_full()
            .flex()
            .items_end()
            .gap_x(px(gap))
            .children(blocks)
            .when(moving && !super::cells::still(), |bar| {
                bar.child(motion::next_frame(crate::widgets::motion::STEADY))
            })
            .into_any_element(),
    )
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

/// A whole slice's height as a share of its own: its spring's pop from when it was first seen
/// whole, then 1.
fn popped(id: u64, i: usize) -> f32 {
    if super::cells::still() {
        return 1.0;
    }
    let at = LOCKED.with(|l| *l.borrow_mut().entry((id, i)).or_insert_with(Instant::now));
    motion::pop(at.elapsed())
}

/// The light at a fetching slice's leading edge, crossing it in 1.4 s on the standard curve.
fn edge_sheen(f: f32) -> Option<AnyElement> {
    if crate::window::mirror::rtl() {
        return None;
    }
    let sweep = motion::SWEEP.as_millis();
    let linear = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
        % sweep) as f32
        / sweep as f32;
    let phase = motion::STANDARD.at(linear);
    Some(
        div()
            .absolute()
            .top_0()
            .left_0()
            .h_full()
            .w(relative(f.clamp(0.0, 1.0)))
            .overflow_hidden()
            // The bar's own soft bands, brightest in their middle.
            .children(super::cells::SHEEN_BANDS.iter().map(|(width, alpha)| {
                let left = phase * 1.4 - 0.4 + (0.4 - width) / 2.0;
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .w(relative(*width))
                    .left(relative(left))
                    .bg(gpui::Rgba {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: *alpha * 0.5, // half the plain bar's: the fill reads as solid colour
                    })
            }))
            .into_any_element(),
    )
}

/// How many even blocks a bar without slices is drawn as (the maintainer's picture,
/// 2026-12-15).
const BLOCKS: usize = 10;

/// The blocks' colours in turn, blue and teal, as the maintainer's picture draws them.
fn block_colour(i: usize, _theme: Theme) -> gpui::Hsla {
    if matches!(i % 5, 1 | 4) {
        gpui::rgb(SECOND).into()
    } else {
        gpui::rgb(FIRST).into()
    }
}

/// A download's bar as [`BLOCKS`] even blocks filled in turn, `f` of the way: those whole in
/// blue and teal, the one filling lighter with the sheen at its edge, the rest grey. Where `tint`
/// is given (stopped, failed), every filled block is that colour.
pub(crate) fn blocks_bar(
    id: u64,
    f: f32,
    tint: Option<gpui::Hsla>,
    moving: bool,
    theme: Theme,
) -> AnyElement {
    let f = f.clamp(0.0, 1.0);
    let blocks = (0..BLOCKS).map(|i| {
        let part = (f * BLOCKS as f32 - i as f32).clamp(0.0, 1.0);
        let whole = part >= 1.0;
        let colour = tint.unwrap_or_else(|| block_colour(i, theme));
        let colour = if whole {
            colour
        } else {
            colour.opacity(0.85 + 0.15 * super::cells::breath())
        };
        let key = id.wrapping_mul(1 << 8) ^ (0x80 | i as u64);
        div()
            .relative()
            .w(px(BLOCK_W))
            .h_full()
            .rounded(px(CORNER))
            .overflow_hidden()
            .bg(theme.separator)
            .when(crate::window::mirror::rtl(), |s| {
                s.flex().flex_row_reverse()
            })
            .child(super::cells::glided(key, part, div().h_full().bg(colour)))
            .when(moving && part > 0.0 && !whole, |s| {
                s.children(edge_sheen(part))
            })
    });
    div()
        .mt(px(crate::widgets::space::XXS))
        .h(px(HEIGHT))
        .flex()
        .gap(px(GAP))
        .children(blocks)
        .when(moving && !super::cells::still(), |bar| {
            bar.child(motion::next_frame(crate::widgets::motion::STEADY))
        })
        .into_any_element()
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
        let theme = Theme::of(gpui::WindowAppearance::Light);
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
            let bar = slices_bar(&self.0, Theme::of(gpui::WindowAppearance::Light)).unwrap();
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

    /// A row with 64 slices in a 300-point column draws them on one line, as high as one block.
    #[test]
    fn sixty_four_slices_stay_on_one_line() {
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
        assert!(h > 0.0 && h <= HEIGHT + 0.5, "bar is {h} high");
    }
}
