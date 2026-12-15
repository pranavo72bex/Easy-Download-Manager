// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Pieces of a row's cells (`row_cells`): the name's words, and the bar of how far it is.

use gpui::relative;

use super::*;
use crate::window::a11y::Told;
use crate::window::theme::Theme;

/// A row's name as drawn: one run of words cut in its middle where it must be, so its start
/// and its extension both stay ("Ubuntu-24.04-de…amd64.iso"). It was two boxes, the stem cut
/// and the extension apart, which left a gap or read as four dots.
pub(crate) fn name_drawn(name: &SharedString, screen: &Screen) -> impl IntoElement {
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_middle()
        .child(screen.label(name.clone()))
}

/// The file-type badge beside a name: the extension in monospace, as the reference sheet's
/// Name cell (BIN, ZIP, PDF …). Empty where the file has no extension.
pub(crate) fn ext_badge(name: &SharedString, theme: &Theme) -> impl IntoElement {
    let ext = name
        .rsplit('.')
        .next()
        .filter(|ext| !ext.is_empty() && ext.len() <= 6)
        .map(|ext| ext.to_ascii_uppercase());
    let Some(ext) = ext else {
        return div().into_any_element();
    };
    div()
        .flex_none()
        // A control's face, not the muted words' colour: on a chosen row muted is the words'
        // own, and the letters vanished into it.
        .bg(theme.control)
        .border_1()
        .border_color(theme.separator)
        .rounded(px(crate::widgets::native::RADIUS - 2.0))
        .px(px(crate::widgets::space::XS - 1.0))
        .py(px(space::XXS - 1.0))
        .text_size(px(crate::widgets::native::CAPTION_TEXT))
        .font_family(if cfg!(target_os = "macos") {
            "Menlo"
        } else if cfg!(windows) {
            "Consolas"
        } else {
            "monospace"
        })
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.text)
        .child(ext)
        .into_any_element()
}

/// The bar under a running row's status, `f` of the way along.
pub(crate) fn progress_track(id: u64, f: f64, told: bool, theme: Theme) -> AnyElement {
    let track = track(id, f, theme).mt(px(space::XXS)).h(px(BAR));
    // How far it is, told to a screen reader as a bar's value.
    if told {
        track
            .id("bar")
            .progress_bar(t("Progress"), f)
            .into_any_element()
    } else {
        track.into_any_element()
    }
}

/// A bar's track and its gliding fill, `f` of the way along, as tall as it is put in.
fn track(id: u64, f: f64, theme: Theme) -> gpui::Div {
    let target = f.clamp(0.0, 1.0) as f32;
    // The bar's own colour (`Theme::bar`), on a chosen row too, whose soft tint it reads on; the
    // chosen row's own colours (`Theme::chosen`) would draw it in the words' colour.
    let fill = div().h_full().rounded_full().bg(theme.bar);
    div()
        .w_full()
        // A rounded 4-point bar, its fill gliding and a sheen sweeping it while it runs (the
        // maintainer, 2026-12-14: "animation of download should be modern").
        .rounded_full()
        .overflow_hidden()
        .bg(theme.separator)
        // Filled from the right where the window is mirrored (gaps row U35).
        .when(crate::window::mirror::rtl(), |track| {
            track.flex().flex_row_reverse()
        })
        .child(glided(id, target, fill))
}

/// A progress bar's height, in points.
pub(crate) const BAR: f32 = 4.0;

/// A download's bar as its state draws it: blue while it runs, the sheen sweeping it; grey
/// while it waits or is stopped; amber where it failed with some of it come; the fill and fade
/// of one just finished. None for a finished, cancelled or never-begun failed one.
pub(crate) fn row_bar(row: &Entry, theme: Theme) -> Option<AnyElement> {
    use edm_core::State;
    if let Some(settling) = finishing_bar(row, theme) {
        return Some(settling);
    }
    // Running in two or more ranges at once: its slices.
    if let Some(slices) = super::slices::slices_bar(row, theme) {
        return Some(slices);
    }
    let f = row.progress.fraction().unwrap_or(0.0);
    let bar = match &row.state {
        State::Running => theme.bar,
        State::Failed(_) if f > 0.0 => gpui::rgb(0xd97706),
        State::Paused | State::Queued => theme.muted,
        _ => return None,
    };
    let running = row.state == State::Running;
    Some(
        div()
            .relative()
            .w_full()
            .child(progress_track(row.id, f, false, Theme { bar, ..theme }))
            .when(running, |d| d.children(sheen(f)))
            .into_any_element(),
    )
}

/// How bright a running download's dot is now, 0.35 to 1, breathing once in 1.6 s: drawn on
/// the sheen's frames, not GPUI's display-rate animation (gaps row C0c).
fn breath() -> f32 {
    const PERIOD_MS: u128 = 1600;
    let t = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
        % PERIOD_MS) as f32
        / PERIOD_MS as f32;
    0.35 + 0.65 * (0.5 - 0.5 * (t * std::f32::consts::TAU).cos())
}

/// Whether the system asked for less motion: bars move straight to their width.
static STILL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the system asked for less motion.
pub(crate) fn still() -> bool {
    STILL.load(std::sync::atomic::Ordering::Relaxed)
}

/// Set as the window starts, from the system's own setting.
pub(crate) fn set_still(still: bool) {
    STILL.store(still, std::sync::atomic::Ordering::Relaxed);
}

thread_local! {
    /// Each bar's glide, by download: the width it glides from, the one it glides to, and when
    /// it set out.
    static GLIDES: std::cell::RefCell<
        std::collections::HashMap<u64, (f32, f32, std::time::Instant)>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// How long a bar's glide takes: 240 ms on a quick ease, the fill flowing to each new figure
/// and resting there until the next (the maintainer's animation reference, 2026-12-14; it was
/// linear over the whole tick, gaps row E21).
const GLIDE: std::time::Duration = crate::widgets::motion::FILL;

/// Where a glide from `from` to `to`, set out `elapsed` ago, stands now.
fn glide_at(from: f32, to: f32, elapsed: std::time::Duration) -> f32 {
    from + (to - from) * crate::widgets::motion::OUT.after(elapsed, GLIDE)
}

/// How often a gliding bar is drawn again: 60 times a second, for the 240 ms of its glide and
/// then not at all until the next figure (the maintainer, 2026-12-14: "animation needs
/// refinement"; 30 a second left a 240 ms glide seven steps, seen as a stutter). GPUI's own
/// animation drew the window at every refresh for as long as any download ran (gaps row C0c).
pub(crate) const GLIDE_FRAME: std::time::Duration = std::time::Duration::from_millis(16);

thread_local! {
    /// Whether a frame for the gliding bars is asked for already: one for them all.
    static GLIDE_FRAME_DUE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The gliding bars' frame asked for while this lives ([`GLIDE_FRAME_DUE`]).
struct FrameDue;

impl Drop for FrameDue {
    fn drop(&mut self) {
        GLIDE_FRAME_DUE.set(false);
    }
}

/// A bar's fill at `target` of its track, gliding there from where it is drawn now rather than
/// jumping at each tick: drawn where it stands at this moment, and while it moves
/// the window is drawn again [`GLIDE_FRAME`] later. None where the system asks for less motion.
pub(super) fn glided(id: u64, target: f32, fill: gpui::Div) -> AnyElement {
    let now = std::time::Instant::now();
    let (from, to, set_out) = GLIDES.with(|g| {
        let mut g = g.borrow_mut();
        let entry = g.entry(id).or_insert((target, target, now));
        if (entry.1 - target).abs() > 0.0005 {
            // From where the bar stands, not from the last figure: no jump back at a tick.
            let here = glide_at(entry.0, entry.1, now - entry.2);
            *entry = (here, target, now);
        }
        *entry
    });
    let elapsed = now - set_out;
    if STILL.load(std::sync::atomic::Ordering::Relaxed)
        || (to - from).abs() < 0.0005
        || elapsed >= GLIDE
    {
        return fill.w(relative(to)).into_any_element();
    }
    fill.w(relative(glide_at(from, to, elapsed)))
        .child(
            gpui::canvas(
                |_, window, cx| {
                    if GLIDE_FRAME_DUE.get() {
                        return;
                    }
                    GLIDE_FRAME_DUE.set(true);
                    // Asked for again by the next glide however this ends: a window closed
                    // before the frame drops the wait, and its guard with it.
                    let due = FrameDue;
                    window
                        .spawn(cx, async move |cx| {
                            cx.background_executor().timer(GLIDE_FRAME).await;
                            drop(due);
                            let _ = cx.update(|window, _| window.refresh());
                        })
                        .detach();
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_0(),
        )
        .into_any_element()
}

/// The sheen's bands, widest and faintest first, each a share of the bar: laid over each other
/// they rise from clear to 65% white in the middle.
pub(super) const SHEEN_BANDS: [(f32, f32); 4] =
    [(0.4, 0.12), (0.28, 0.16), (0.16, 0.2), (0.06, 0.17)];

thread_local! {
    /// Whether a frame for the sheen is asked for already: one for every running bar.
    static SHEEN_FRAME_DUE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

struct SheenDue;

impl Drop for SheenDue {
    fn drop(&mut self) {
        SHEEN_FRAME_DUE.set(false);
    }
}

/// A soft highlight sweeping along a running bar's fill (`f` of the track), over the track
/// that [`progress_track`] draws; the window is drawn again every 50 ms for it, 20 a second,
/// where a display-rate animation would draw it at every refresh. None where the system asks
/// for less motion or the window is mirrored.
pub(crate) fn sheen(f: f64) -> Option<AnyElement> {
    if STILL.load(std::sync::atomic::Ordering::Relaxed) || crate::window::mirror::rtl() {
        return None;
    }
    let sweep_ms = crate::widgets::motion::SWEEP.as_millis();
    let linear = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
        % sweep_ms) as f32
        / sweep_ms as f32;
    // On the standard curve: quick across the middle, easing at the ends.
    let phase = crate::widgets::motion::STANDARD.at(linear);
    Some(
        div()
            .absolute()
            .top(px(space::XXS))
            .left_0()
            .h(px(4.0))
            .w(relative(f.clamp(0.0, 1.0) as f32))
            .rounded_full()
            .overflow_hidden()
            // A soft-edged band, brightest in its middle (white at 65%), as a gradient from
            // clear to white and back.
            .children(SHEEN_BANDS.iter().map(|(width, alpha)| {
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
                        a: *alpha,
                    })
            }))
            .child(
                gpui::canvas(
                    |_, window, cx| {
                        if SHEEN_FRAME_DUE.get() {
                            return;
                        }
                        SHEEN_FRAME_DUE.set(true);
                        let due = SheenDue;
                        window
                            .spawn(cx, async move |cx| {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_millis(33))
                                    .await;
                                drop(due);
                                let _ = cx.update(|window, _| window.refresh());
                            })
                            .detach();
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0(),
            )
            .into_any_element(),
    )
}

/// The ids the list held at its last read, and for each row added since, when the read that
/// brought it was made.
#[derive(Default)]
struct Arrived {
    /// Every row's id at the last read; none before the first.
    known: Option<std::collections::HashSet<u64>>,
    /// Rows added by a read less than [`ARRIVING`] ago, by when.
    at: std::collections::HashMap<u64, std::time::Instant>,
}

thread_local! {
    /// What the list's reads said was added: a row the window opened with, one scrolled into
    /// sight, one a search or a heading brought back, are not.
    static ARRIVED: std::cell::RefCell<Arrived> = std::cell::RefCell::new(Arrived::default());
}

/// How long a row just added takes to fade in.
const ARRIVING: std::time::Duration = std::time::Duration::from_millis(150);

/// The list was read: `ids` are every row's, shown or not. A row whose id the last read did not
/// hold is one just added; the first read adds none (the window opened with those rows), and an
/// entry past its fade, or of a row gone, is dropped. Asked only where the rows were added,
/// taken away or moved, and at the first read.
pub(crate) fn list_read(ids: impl Iterator<Item = u64>) {
    let now = std::time::Instant::now();
    let still = STILL.load(std::sync::atomic::Ordering::Relaxed);
    ARRIVED.with(|a| {
        let mut a = a.borrow_mut();
        let ids: std::collections::HashSet<u64> = ids.collect();
        if let Some(known) = &a.known {
            if !still {
                let added: Vec<u64> = ids.difference(known).copied().collect();
                a.at.extend(added.into_iter().map(|id| (id, now)));
            }
        }
        a.at.retain(|id, at| ids.contains(id) && now.duration_since(*at) < ARRIVING);
        a.known = Some(ids);
    });
}

/// Whether the list has been read yet: the first read is told whatever moved.
pub(crate) fn list_known() -> bool {
    ARRIVED.with(|a| a.borrow().known.is_some())
}

/// Whether row `id` was added moments ago (and so fades in): a read brought it less than
/// [`ARRIVING`] ago. A row scrolled or searched into sight later does not fade.
pub(crate) fn just_added(id: u64) -> bool {
    if STILL.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    ARRIVED.with(|a| {
        a.borrow()
            .at
            .get(&id)
            .is_some_and(|at| at.elapsed() < ARRIVING)
    })
}

/// `row`, faded in over [`ARRIVING`] where it was just added, and out where it is being taken
/// off the list ([`leaving`]); as it is otherwise.
pub(crate) fn arriving<E: IntoElement + gpui::Styled + 'static>(id: u64, row: E) -> AnyElement {
    use gpui::{Animation, AnimationExt};
    if left(id).is_some() {
        return leaving(id, row);
    }
    if !just_added(id) {
        return row.into_any_element();
    }
    row.with_animation(
        gpui::ElementId::Name(format!("arrive-{id}").into()),
        // An enter eases out.
        Animation::new(ARRIVING).with_easing(gpui::ease_out_quint()),
        |row, delta| row.opacity(delta),
    )
    .into_any_element()
}

thread_local! {
    /// For each download: whether it was last seen running, and when it was first seen
    /// finished after that.
    static SETTLING: std::cell::RefCell<
        std::collections::HashMap<u64, (bool, Option<std::time::Instant>)>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// How long a finished bar stays: it fills, then fades out.
const SETTLE: std::time::Duration = std::time::Duration::from_millis(600);

/// Whether download `id`'s bar is settling: it was seen running and finished moments ago, so
/// its bar fills and fades rather than vanishing at once. Told each drawing whether it runs and
/// whether it is finished; none where the system asks for less motion.
pub(crate) fn settling(id: u64, running: bool, finished: bool) -> bool {
    // A bar that does not run does not glide: its glide's state goes with it (gaps row E49,
    // the maps kept an entry for every download ever drawn).
    if !running {
        GLIDES.with(|g| g.borrow_mut().remove(&id));
    }
    SETTLING.with(|s| {
        let mut s = s.borrow_mut();
        if running {
            s.insert(id, (true, None));
            return false;
        }
        if !finished {
            s.remove(&id);
            return false;
        }
        let Some(entry) = s.get_mut(&id) else {
            return false;
        };
        if entry.0 && entry.1.is_none() {
            entry.1 = Some(std::time::Instant::now());
        }
        entry.0 = false;
        let settles = entry.1.is_some_and(|at| at.elapsed() < SETTLE);
        // Settled, or finished without being seen run: nothing more to draw, nothing kept.
        if !settles {
            s.remove(&id);
        }
        settles && !STILL.load(std::sync::atomic::Ordering::Relaxed)
    })
}

/// `row`'s settling bar where it has just finished ([`settling`]), or none.
pub(crate) fn finishing_bar(row: &Entry, theme: Theme) -> Option<AnyElement> {
    use edm_core::State;
    let (running, finished) = (row.state == State::Running, row.state == State::Completed);
    settling(row.id, running, finished).then(|| settled_track(row.id, theme))
}

/// A just-finished download's bar: full (glided there from where it stood), then faded out
/// over the second half of [`SETTLE`].
pub(crate) fn settled_track(id: u64, theme: Theme) -> AnyElement {
    use gpui::{Animation, AnimationExt};
    div()
        .w_full()
        .h(px(BAR + space::XXS))
        .flex()
        .flex_col()
        .justify_end()
        .child(track(id, 1.0, theme).h(px(BAR)).with_animation(
            gpui::ElementId::Name(format!("settle-{id}").into()),
            Animation::new(SETTLE),
            |track, delta| {
                // A spring's pop as it locks full (the maintainer's animation reference), then
                // the fade.
                let elapsed = SETTLE.mul_f32(delta);
                let pop = if STILL.load(std::sync::atomic::Ordering::Relaxed) {
                    1.0
                } else {
                    crate::widgets::motion::pop(elapsed)
                };
                track.h(px(BAR * pop)).opacity(if delta < 0.5 {
                    1.0
                } else {
                    2.0 * (1.0 - delta)
                })
            },
        ))
        .into_any_element()
}

thread_local! {
    /// The rows being taken off the list, and when each began to fade out.
    static LEAVING: std::cell::RefCell<std::collections::HashMap<u64, std::time::Instant>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// How long a row taken off the list takes to fade out: shorter than it took to come in
/// (`ARRIVING`), as an exit is.
const LEAVING_FOR: std::time::Duration = std::time::Duration::from_millis(100);

/// Rows `ids` begin to fade out; when they will have. Now, where the system asks
/// for less motion: nothing fades and nothing waits.
pub(crate) fn leave(ids: &[u64]) -> std::time::Instant {
    let now = std::time::Instant::now();
    if STILL.load(std::sync::atomic::Ordering::Relaxed) {
        return now;
    }
    LEAVING.with(|l| {
        let mut l = l.borrow_mut();
        for &id in ids {
            l.insert(id, now);
        }
    });
    now + LEAVING_FOR
}

/// Rows `ids` read off the list: forgotten as leaving, so one put back (Undo) is seen again.
pub(crate) fn gone(ids: &[u64]) {
    LEAVING.with(|l| {
        let mut l = l.borrow_mut();
        for id in ids {
            l.remove(id);
        }
    });
}

/// How far row `id` has faded out, from 0 to 1, where it is leaving.
fn left(id: u64) -> Option<f32> {
    LEAVING.with(|l| {
        l.borrow()
            .get(&id)
            .map(|at| (at.elapsed().as_secs_f32() / LEAVING_FOR.as_secs_f32()).min(1.0))
    })
}

/// `row` fading out where it is being taken off the list, and gone from sight once it has
/// until the list is read again; as it is otherwise.
fn leaving<E: IntoElement + gpui::Styled + 'static>(id: u64, row: E) -> AnyElement {
    use gpui::{Animation, AnimationExt};
    match left(id) {
        None => row.into_any_element(),
        Some(done) if done >= 1.0 => row.opacity(0.0).into_any_element(),
        Some(done) => row
            .with_animation(
                gpui::ElementId::Name(format!("leave-{id}").into()),
                Animation::new(LEAVING_FOR.mul_f32(1.0 - done)).with_easing(gpui::ease_out_quint()),
                move |row, delta| row.opacity((1.0 - done) * (1.0 - delta)),
            )
            .into_any_element(),
    }
}

/// A download's state as a mark told by its shape: a play mark while it runs,
/// pause bars when paused, a clock while it waits, a tick once done, a ring with "!" when it
/// failed; none for one cancelled. In the colour the row's words take.
pub(crate) fn state_mark(state: &edm_core::State, theme: Theme) -> Option<AnyElement> {
    use edm_core::State;
    let colour = if theme.is_chosen() {
        theme.text
    } else {
        match state {
            State::Failed(_) => theme.warning,
            State::Completed => theme.success,
            State::Running => theme.accent_text,
            _ => theme.muted,
        }
    };
    let picture = |path: &'static str| {
        gpui::svg()
            .path(path)
            .size(px(crate::widgets::native::ICON_SMALL))
            .flex_none()
            .text_color(colour)
            .into_any_element()
    };
    match state {
        // A breathing dot while it runs, still where the system asks for less motion.
        State::Running => Some(
            div()
                .flex_none()
                .size(px(8.0))
                .mx(px(space::XXS))
                .rounded_full()
                .bg(colour)
                .when(!STILL.load(std::sync::atomic::Ordering::Relaxed), |d| {
                    d.opacity(breath())
                })
                .into_any_element(),
        ),
        State::Paused => Some(picture("icons/stop.svg")),
        State::Queued => Some(picture("icons/place-unfinished.svg")),
        State::Completed => Some(picture("icons/place-finished.svg")),
        State::Failed(_) => Some(
            div()
                .flex_none()
                .size(px(12.0))
                .rounded_full()
                .border_1()
                .border_color(colour)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(crate::widgets::native::MARK_TEXT - 1.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(colour)
                .child("!")
                .into_any_element(),
        ),
        State::Cancelled => None,
    }
}

#[cfg(test)]
mod glide_tests;

/// Whether a row in `state` lets its Status words run on over the empty cells after it: the
/// states that say nothing in Time left and Transfer rate. A running row's cells are full and a
/// finished row's words are short.
pub(super) fn borrows_room(state: &State) -> bool {
    matches!(
        state,
        State::Failed(_) | State::Queued | State::Paused | State::Cancelled
    )
}

/// The width of the columns straight after Status whose cells say nothing for `row`: a failed
/// row's Time left and Transfer rate are empty, and its reason may use their room.
fn room_after_status(
    columns: &[Column],
    row: &Entry,
    widths: &Widths,
    whens: &format::Whens,
) -> f32 {
    columns
        .iter()
        .skip_while(|&&c| c != Column::Status)
        .skip(1)
        .take_while(|&&c| {
            !matches!(c, Column::Name | Column::Queue) && words(c, row, whens).is_empty()
        })
        .filter_map(|&c| width_of(c, widths))
        .sum()
}

/// `cell` made `extra` points wider over the cells after it, its outer width unchanged (a
/// negative margin on its trailing side), so every column still stands where it did.
fn borrow<E: Styled>(cell: E, column: Column, widths: &Widths, extra: f32) -> E {
    let Some(w) = width_of(column, widths) else {
        return cell;
    };
    let cell = if widths.contains_key(column.key()) {
        cell.w(px(w + extra))
    } else {
        cell.flex_basis(px(w + extra))
            .min_w(px(w + extra))
            .max_w(px(w * STATUS_GROWS_TO + extra))
    };
    if crate::window::mirror::rtl() {
        cell.ml(px(-extra))
    } else {
        cell.mr(px(-extra))
    }
}

/// A row's Status cell: its mark and words in its state's colour, the bar of a running one,
/// and its whole words on hover where they are cut or the engine said more.
pub(super) fn status_cell(
    row: &Entry,
    place: usize,
    layout: Layout<'_>,
    whens: &format::Whens,
    theme: Theme,
    screen: &Screen,
) -> AnyElement {
    let Layout {
        columns,
        widths,
        told,
        name_room,
    } = layout;
    let column = Column::Status;
    // The words of a failed, waiting, stopped or cancelled row run on over the cells after Status
    // that say nothing for it (Time left, Transfer rate): "This link no l…" and "Waiting for
    // Start qu…" were cut beside two empty cells (unslop review; ui-design rule 7). A running
    // row's cells are full, and a finished row's words are short.
    let borrowed = if borrows_room(&row.state) {
        room_after_status(columns, row, widths, whens)
    } else {
        0.0
    };
    // Its percentage in figures of one width, as the other figures are.
    let said = words(column, row, whens);
    // The whole words on hover, and the engine's own where the row says them in
    // plainer ones: a cut failure could not be read.
    let whole = match edm_desktop_base::rows::failure_as_said(row) {
        Some(raw) => format!("{said}\n{raw}"),
        None => said.clone(),
    };
    cell(column, widths)
        .font_features(crate::widgets::native::figures())
        .id(("status", row.id))
        .when(told, |c| told_cell(c, place, said.clone()))
        .flex_col()
        .items_start()
        // Against the right where the window is mirrored (gaps row U35).
        .when(crate::window::mirror::rtl(), |c| c.items_end())
        .justify_center()
        .when(borrowed > 0.0, |c| borrow(c, column, widths, borrowed))
        // Its mark and the gap after it beside the words.
        .when(
            whole != said
                || cut(
                    &said,
                    words_room(column, widths, name_room) + borrowed - 18.0,
                ),
            |c| {
                c.tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(SharedString::from(whole.clone()))
                        .build(window, cx)
                })
            },
        )
        // Its state in its colour: a failure in the warning's, one going in the accent, what
        // needs nothing more in the secondary colour, its tick in the success colour
        // (`state_mark`): a list of finished rows was a column of green words, as loud as the
        // failure among them. On a chosen row, the choice's own text colour.
        .when(!theme.is_chosen(), |c| match row.state {
            State::Failed(_) => c.text_color(theme.warning),
            State::Completed => c.text_color(theme.muted),
            State::Running => c.text_color(theme.accent_text),
            _ => c,
        })
        // A mark told by its shape, then the words: a state is
        // never told by colour alone (`docs/ui-design.md`, rule 5).
        .child(
            div()
                .flex()
                .map(crate::window::mirror::row)
                .items_center()
                .gap(px(space::XS))
                .max_w_full()
                .children(cells::state_mark(&row.state, theme))
                .child(fitted(screen.label(said))),
        )
        .into_any_element()
}

#[cfg(test)]
mod room_tests;

/// A row's one action at its end (gaps row D10): Stop, Resume or Stop sharing as a phone's card
/// has it (`quick_of`), Open for a finished file; a picture button, its words told.
pub(crate) fn row_action(
    row: &Entry,
    theme: Theme,
    screen: &Screen,
    cx: &mut Context<Downloads>,
) -> AnyElement {
    use crate::window::narrow::cards::{quick_of, Quick};
    use edm_shell::app::commands::Command;
    let quick = quick_of(row).or_else(|| {
        (row.state == State::Completed && !row.path.is_empty()).then(|| {
            (
                Quick::Run(Command::OpenFile),
                "icons/open.svg",
                edm_desktop_base::i18n::t("Open"),
            )
        })
    });
    let id = row.id;
    let slot = div()
        .w(px(super::ROW_ACTION))
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .justify_center();
    let Some((quick, picture, words)) = quick else {
        return slot.into_any_element();
    };
    slot.child(
        div()
            .id(("row-action", id as usize))
            .role(Role::Button)
            .aria_label(SharedString::from(words))
            .size(px(26.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(crate::widgets::space::CORNER_L))
            .cursor_pointer()
            .hover(move |b| b.bg(theme.pressed_soft()))
            .on_click(cx.listener(move |view, _, _, cx| {
                cx.stop_propagation();
                view.click_row(id, false, false);
                match &quick {
                    Quick::Run(command) => view.run(*command, cx),
                    Quick::StopSharing(path) => edm_core::stop_sharing(std::path::Path::new(path)),
                }
                cx.notify();
            }))
            .child(
                screen.mark(
                    words,
                    gpui::svg()
                        .path(picture)
                        .size(px(crate::widgets::native::ICON_SMALL))
                        .text_color(theme.muted),
                ),
            ),
    )
    .into_any_element()
}
