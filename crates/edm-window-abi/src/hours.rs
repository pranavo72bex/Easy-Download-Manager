// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Scheduler and the speed limiter of the Blood window: what they show, and Save.

use std::ops::RangeInclusive;
use std::str::FromStr;

use edm_core::MAIN_QUEUE;
use edm_desktop_base::scheduler::{slow_hours_problem, SchedulerDraft};
use edm_shell::app::power::WhenDone;
use edm_shell::Settings;

/// Both windows' answers as `name<TAB>value` lines. The hours are the Main queue's.
fn lines(s: &Settings) -> String {
    let on = |on: bool| if on { "1" } else { "0" }.to_string();
    let draft = SchedulerDraft::new(s, MAIN_QUEUE);
    let hours = &draft.schedule;
    // What this computer allows, by the schedule's own words.
    let can: Vec<&str> = ["sleep", "hibernate", "shutdown"]
        .into_iter()
        .filter(|word| edm_desktop_base::power::available(WhenDone::from_word(word)))
        .collect();
    [
        ("hours_on", on(hours.enabled)),
        ("hours_from", hours.from.clone()),
        ("hours_to", hours.to.clone()),
        ("hours_days", hours.days.iter().map(u8::to_string).collect()),
        ("hours_once", on(draft.once)),
        ("hours_date", draft.date.clone()),
        ("hours_after", hours.when_done.clone()),
        ("hours_can", can.join(" ")),
        ("hours_retries", hours.retries.to_string()),
        ("hours_program", hours.run_when_done.clone()),
        ("speed_limit", s.advanced.speed_limit.to_string()),
        ("limit_mb", s.limit_mb.to_string()),
        ("limit_hours", s.limit_hours.to_string()),
        ("slow_on", on(s.slow_hours.enabled)),
        ("slow_from", s.slow_hours.from.clone()),
        ("slow_to", s.slow_hours.to.clone()),
        ("slow_limit", s.slow_hours.limit.to_string()),
    ]
    .iter()
    .map(|(name, value)| format!("{name}\t{}\n", crate::plain(value)))
    .collect()
}

/// A typed number held to its range; what is not a number leaves `now`, as in the Rust window.
fn number<T: FromStr + Ord + Copy>(typed: &str, range: RangeInclusive<T>, now: T) -> T {
    typed
        .trim()
        .parse::<T>()
        .map_or(now, |n| n.clamp(*range.start(), *range.end()))
}

/// `now` with the sent lines put in, or why they cannot be kept. What was not sent stays, and
/// so do the queues' own hours, `wake` and `force`, which this window does not show.
fn changed(now: &Settings, text: &str) -> Result<Settings, String> {
    let mut wanted = now.clone();
    let mut draft = SchedulerDraft::new(now, MAIN_QUEUE);
    let (mut hours, mut limits) = (false, false);
    for line in text.lines() {
        let Some((name, value)) = line.split_once('\t') else {
            continue;
        };
        hours |= name.starts_with("hours_");
        limits |= name.starts_with("slow_");
        let schedule = &mut draft.schedule;
        match name {
            "hours_on" => schedule.enabled = value == "1",
            "hours_from" => schedule.from = value.into(),
            "hours_to" => schedule.to = value.into(),
            "hours_days" => {
                schedule.days = value
                    .bytes()
                    .filter(|b| (b'0'..=b'6').contains(b))
                    .map(|b| b - b'0')
                    .collect();
            }
            "hours_once" => draft.once = value == "1",
            "hours_date" => draft.date = value.into(),
            "hours_after" => schedule.when_done = value.into(),
            "hours_retries" => schedule.retries = number(value, 0..=5, 0),
            "hours_program" => schedule.run_when_done = value.into(),
            "speed_limit" => {
                let limit = &mut wanted.advanced.speed_limit;
                *limit = number(value, 0..=1024 * 1024, *limit);
            }
            "limit_mb" => wanted.limit_mb = number(value, 0..=1024 * 1024 * 1024, now.limit_mb),
            "limit_hours" => wanted.limit_hours = number(value, 1..=24 * 31, now.limit_hours),
            "slow_on" => wanted.slow_hours.enabled = value == "1",
            "slow_from" => wanted.slow_hours.from = value.into(),
            "slow_to" => wanted.slow_hours.to = value.into(),
            "slow_limit" => {
                wanted.slow_hours.limit = number(value, 1..=10_000_000, now.slow_hours.limit);
            }
            _ => {}
        }
    }
    if hours {
        draft.store();
        if let Some((_, why)) = draft.problem() {
            return Err(why);
        }
        wanted.schedule = draft.shared;
        wanted.queue_schedules = draft.queues;
    }
    if limits {
        if let Some(why) = slow_hours_problem(&wanted.slow_hours) {
            return Err(why);
        }
    }
    Ok(wanted)
}

/// Writes the Scheduler's and the speed limiter's answers into `out` and returns the bytes
/// needed; 0 when EDM is not open.
#[no_mangle]
pub extern "C" fn edm_window_hours_read(out: *mut u8, room: usize) -> i64 {
    std::panic::catch_unwind(|| match crate::backend() {
        Some(backend) => crate::hand_over(&lines(&backend.settings()), out, room),
        None => 0,
    })
    .unwrap_or(0)
}

/// Saves the sent `name<TAB>value` lines. 0 is saved; otherwise why not is written into `out`
/// and its length returned (-1 when there are no words).
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_hours_write(
    text: *const u8,
    len: usize,
    out: *mut u8,
    room: usize,
) -> i64 {
    std::panic::catch_unwind(|| {
        if text.is_null() {
            return -1;
        }
        // SAFETY: the caller passes a readable buffer of `len` bytes.
        let bytes = unsafe { std::slice::from_raw_parts(text, len) };
        let (Ok(text), Some(backend)) = (std::str::from_utf8(bytes), crate::backend()) else {
            return -1;
        };
        let saved = changed(&backend.settings(), text)
            .and_then(|wanted| backend.set_settings_from(wanted, false).0);
        match saved {
            Ok(_) => 0,
            Err(why) if why.is_empty() => -1,
            Err(why) => crate::hand_over(&crate::plain(&why), out, room),
        }
    })
    .unwrap_or(-1)
}
