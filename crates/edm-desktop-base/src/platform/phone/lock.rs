// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! "Lock EDM" (gaps row H19): with it on, EDM opens behind the phone's own screen lock (its
//! fingerprint, face, pattern or PIN), and its window is kept out of the recent-apps picture and
//! of screenshots. Anyone holding the unlocked phone then sees no download until they pass the
//! lock the phone itself has.
//!
//! This is the decision, which has no phone in it: the window asks [`Lock::step`] on each wake
//! with the setting, whether EDM is in front and the time, and does what it answers (draw the
//! cover, hide the window from the picture, ask the phone). The phone's answer comes back
//! through [`answered`]. A computer has no phone handed in, so the lock never closes there.

use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

/// How long EDM may be out of the person's sight before it locks again: long enough to look at
/// another app and come back, short enough that a phone put down is locked.
pub const GRACE: Duration = Duration::from_secs(30);

/// What one wake of the window is to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Gate {
    /// Whether the window is covered (nothing of the list shown).
    pub locked: bool,
    /// Tell the phone to hide (`Some(true)`) or show the window in the recent apps and in
    /// screenshots, where that changed.
    pub secure: Option<bool>,
    /// Ask the phone for its screen lock now.
    pub ask: bool,
}

/// Whether EDM is locked, and what it has asked of the phone.
#[derive(Debug, Default)]
pub struct Lock {
    /// What the setting said at the last wake; `None` before the first.
    setting: Option<bool>,
    locked: bool,
    /// Since when EDM has been out of sight, while it is.
    away_since: Option<Instant>,
    /// The phone was asked and has not answered.
    asking: bool,
    /// The phone answered that it was not the person: not asked again by itself until they ask
    /// (the Unlock button) or leave and come back.
    declined: bool,
    /// The window was told to hide from the recent apps.
    secured: bool,
}

impl Lock {
    /// A lock that has not looked at the setting yet.
    #[must_use]
    pub fn new() -> Lock {
        Lock::default()
    }

    /// Whether the window is covered now.
    #[must_use]
    pub fn locked(&self) -> bool {
        self.locked
    }

    /// One wake: `on` is the setting, `front` whether EDM's window is in front, `now` the time.
    /// Locked at EDM's start with the setting on, and again once EDM was out of sight for
    /// [`GRACE`]; turned on while EDM is in use, it stays open (the person is there), and turned
    /// off it opens at once.
    pub fn step(&mut self, on: bool, front: bool, now: Instant) -> Gate {
        let before = self.setting.replace(on);
        if !on {
            *self = Lock {
                setting: Some(false),
                secured: self.secured,
                ..Lock::default()
            };
            return Gate {
                secure: self.secured.then(|| {
                    self.secured = false;
                    false
                }),
                ..Gate::default()
            };
        }
        match before {
            // EDM has just opened with the lock on.
            None => self.locked = true,
            // Turned on by a person who is using EDM.
            Some(false) => self.locked = false,
            Some(true) => {}
        }
        if front {
            if let Some(since) = self.away_since.take() {
                self.declined = false;
                if now.saturating_duration_since(since) >= GRACE {
                    self.locked = true;
                    self.asking = false;
                }
            }
        } else if self.away_since.is_none() {
            self.away_since = Some(now);
        }
        let secure = (!self.secured).then(|| {
            self.secured = true;
            true
        });
        let ask = self.locked && front && !self.asking && !self.declined;
        if ask {
            self.asking = true;
        }
        Gate {
            locked: self.locked,
            secure,
            ask,
        }
    }

    /// The phone answered: `ok` where it was the person, who now sees the list; else the cover
    /// stays and is not lifted by asking again of itself.
    pub fn answer(&mut self, ok: bool) {
        self.asking = false;
        // The phone's own prompt took EDM out of sight: that is no absence of the person's.
        self.away_since = None;
        if ok {
            self.locked = false;
            self.declined = false;
        } else {
            self.declined = true;
        }
    }

    /// The phone could not be asked (it has no screen lock set, or no way to ask): there is
    /// nothing to hold the list behind, so it is shown, as it is with the setting off.
    pub fn unavailable(&mut self) {
        self.answer(true);
    }

    /// The person pressed Unlock on the cover: the phone is asked again at the next wake.
    pub fn retry(&mut self) {
        self.asking = false;
        self.declined = false;
    }
}

/// What the phone last answered to a request to unlock: 0 nothing, 1 the person, 2 not.
static ANSWER: AtomicU8 = AtomicU8::new(0);

/// The phone's answer to a request to unlock (called by the app, from the thread that has it).
pub fn answered(ok: bool) {
    ANSWER.store(if ok { 1 } else { 2 }, Ordering::SeqCst);
}

/// The phone's answer since the last call, if it gave one.
#[must_use]
pub fn take_answer() -> Option<bool> {
    match ANSWER.swap(0, Ordering::SeqCst) {
        0 => None,
        answer => Some(answer == 1),
    }
}

#[cfg(test)]
mod tests;
