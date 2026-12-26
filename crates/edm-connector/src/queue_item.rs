// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

/// How the connector a row needs stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Standing {
    /// On and working.
    Active,
    /// Switched off.
    Disabled,
    /// Not on this computer.
    Missing,
    /// On, and it keeps failing.
    Broken,
}

/// What is asked of the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Wish {
    /// Download it.
    Run,
    /// Show it in the list.
    Show,
    /// Pause it.
    Pause,
    /// Take it off the list.
    Remove,
}

/// What the queue does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Does what was asked.
    Go,
    /// Paused, saying which connector is not there; goes on by itself once it is Active.
    ConnectorUnavailable,
    /// Removes it, with or without its connector.
    Remove,
}

/// What the queue does when `wish` is asked of a row whose connector is `standing`: only running
/// needs the connector.
#[cfg_attr(kani, kani::ensures(|act: &Act|
    (*act == Act::Remove) == (wish == Wish::Remove)
    && (*act == Act::ConnectorUnavailable) == (wish == Wish::Run && standing != Standing::Active)))]
pub fn plan_item_action(standing: Standing, wish: Wish) -> Act {
    match (wish, standing) {
        (Wish::Remove, _) => Act::Remove,
        (Wish::Run, Standing::Disabled | Standing::Missing | Standing::Broken) => {
            Act::ConnectorUnavailable
        }
        (Wish::Run | Wish::Show | Wish::Pause, _) => Act::Go,
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof_for_contract(plan_item_action)]
    fn verify_plan_item_action() {
        let standing: Standing = kani::any();
        let act = plan_item_action(standing, kani::any());
        kani::cover!(
            act == Act::ConnectorUnavailable && standing == Standing::Missing,
            "held"
        );
        kani::cover!(
            act == Act::Remove && standing == Standing::Missing,
            "still removable"
        );
        kani::cover!(act == Act::Go, "goes");
    }
}
