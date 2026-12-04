// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

fn at(seconds: u64, from: Instant) -> Instant {
    from + Duration::from_secs(seconds)
}

/// Off, EDM is never covered and the window is not hidden from the recent apps.
#[test]
fn with_the_setting_off_nothing_is_covered_or_hidden() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    assert_eq!(lock.step(false, true, t0), Gate::default());
    assert!(!lock.locked());
    assert_eq!(lock.step(false, false, at(500, t0)), Gate::default());
    assert_eq!(lock.step(false, true, at(900, t0)), Gate::default());
}

/// Opened with the lock on: covered, hidden from the picture, and the phone asked once.
#[test]
fn opened_with_the_lock_on_it_is_covered_and_the_phone_asked_once() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    let first = lock.step(true, true, t0);
    assert_eq!(
        first,
        Gate {
            locked: true,
            secure: Some(true),
            ask: true
        }
    );
    // Waiting for the phone: not asked again, nor told again.
    let waiting = lock.step(true, true, at(1, t0));
    assert_eq!(
        waiting,
        Gate {
            locked: true,
            secure: None,
            ask: false
        }
    );
}

/// The person passes the phone's lock: the list shows, and stays shown.
#[test]
fn the_phones_yes_uncovers_the_list() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    lock.step(true, true, t0);
    lock.answer(true);
    let gate = lock.step(true, true, at(1, t0));
    assert!(!gate.locked && !gate.ask);
    assert!(!lock.locked());
}

/// Cancelled or refused: the cover stays and the phone is not asked again by itself, which
/// would be a prompt that never goes away; the Unlock button asks again.
#[test]
fn a_no_keeps_the_cover_and_is_not_asked_again_until_the_person_asks() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    lock.step(true, true, t0);
    lock.answer(false);
    for s in 1..5 {
        let gate = lock.step(true, true, at(s, t0));
        assert!(gate.locked && !gate.ask, "second {s}");
    }
    lock.retry();
    assert!(lock.step(true, true, at(6, t0)).ask);
}

/// The phone's own prompt takes EDM out of sight while it is shown; coming back from it, even
/// after a refusal, does not ask again of itself.
#[test]
fn coming_back_from_the_phones_own_prompt_does_not_ask_again() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    assert!(lock.step(true, true, t0).ask);
    // The prompt is over EDM for two minutes, then cancelled.
    assert!(!lock.step(true, false, at(1, t0)).ask);
    lock.answer(false);
    let back = lock.step(true, true, at(120, t0));
    assert!(back.locked && !back.ask);
}

/// A short look at another app does not lock; a long one does, and asks on return.
#[test]
fn out_of_sight_for_a_while_locks_again_and_a_moment_does_not() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    lock.step(true, true, t0);
    lock.answer(true);
    // Away ten seconds, back: still open.
    lock.step(true, false, at(5, t0));
    let back = lock.step(true, true, at(15, t0));
    assert!(!back.locked && !back.ask);
    // Away a minute, back: covered and asked.
    lock.step(true, false, at(20, t0));
    let later = lock.step(true, true, at(20 + GRACE.as_secs() + 1, t0));
    assert!(later.locked && later.ask);
}

/// While EDM is out of sight the phone is not asked (it would show its prompt over another app).
#[test]
fn the_phone_is_asked_only_while_edm_is_in_front() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    let behind = lock.step(true, false, t0);
    assert!(behind.locked && !behind.ask);
    assert!(lock.step(true, true, at(1, t0)).ask);
}

/// A person who turns the lock on is using EDM: it stays open until they leave. Turned off, it
/// opens at once and the window is shown in the recent apps again.
#[test]
fn turned_on_in_use_it_stays_open_and_turned_off_it_opens() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    lock.step(false, true, t0);
    let on = lock.step(true, true, at(1, t0));
    assert!(!on.locked && !on.ask);
    assert_eq!(on.secure, Some(true));
    // Away past the grace and back: covered.
    lock.step(true, false, at(2, t0));
    assert!(lock.step(true, true, at(100, t0)).locked);
    let off = lock.step(false, true, at(101, t0));
    assert_eq!(
        off,
        Gate {
            locked: false,
            secure: Some(false),
            ask: false
        }
    );
    assert!(!lock.locked());
}

/// A phone with no screen lock has nothing to hold the list behind: shown, not locked out.
#[test]
fn a_phone_that_cannot_be_asked_does_not_lock_the_person_out() {
    let mut lock = Lock::new();
    let t0 = Instant::now();
    lock.step(true, true, t0);
    lock.unavailable();
    assert!(!lock.step(true, true, at(1, t0)).locked);
}

/// The phone's answer is kept for the window to take once.
#[test]
fn the_phones_answer_is_taken_once() {
    // The answer is the process's: this test is the only one that sets it.
    assert_eq!(take_answer(), None);
    answered(true);
    assert_eq!(take_answer(), Some(true));
    assert_eq!(take_answer(), None);
    answered(false);
    assert_eq!(take_answer(), Some(false));
}
