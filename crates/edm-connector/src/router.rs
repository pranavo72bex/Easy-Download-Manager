// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

/// One connector as routing sees it. The caller lists them sorted by ID, so a lower place is an
/// earlier ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub struct Candidate {
    /// Whether its manifest takes the link.
    pub matches: bool,
    /// Whether it is switched on.
    pub enabled: bool,
    /// The highest wins.
    pub priority: i32,
}

/// The place of the connector a link goes to: of those enabled that match, the highest priority,
/// then the earliest ID.
pub fn pick(all: &[Candidate]) -> Option<usize> {
    let mut best: Option<(usize, i32)> = None;
    for (at, c) in all.iter().enumerate() {
        if c.matches && c.enabled && best.is_none_or(|(_, top)| c.priority > top) {
            best = Some((at, c.priority));
        }
    }
    best.map(|(at, _)| at)
}

#[cfg(kani)]
fn is_right_pick(all: &[Candidate], got: Option<usize>) -> bool {
    let mut at = 0;
    while at < all.len() {
        let c = all[at];
        if c.matches && c.enabled {
            let Some(won) = got else { return false };
            if won >= all.len() || c.priority > all[won].priority {
                return false;
            }
            if c.priority == all[won].priority && at < won {
                return false;
            }
        }
        at += 1;
    }
    got.is_none_or(|won| won < all.len() && all[won].matches && all[won].enabled)
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(6)]
    fn verify_pick() {
        let all: [Candidate; 4] = kani::any();
        let some = kani::slice::any_slice_of_array(&all);
        let got = pick(some);
        assert!(is_right_pick(some, got));
        kani::cover!(got.is_none() && some.len() == 4, "none of four");
        kani::cover!(got == Some(3), "the last wins");
        kani::cover!(
            some.len() > 1
                && got == Some(0)
                && some[1].enabled
                && some[1].matches
                && some[0].priority == some[1].priority,
            "a tie goes to the earlier ID"
        );
    }
}
