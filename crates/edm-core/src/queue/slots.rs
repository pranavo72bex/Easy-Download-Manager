// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The rows of the queue, and what is remembered of them.

use super::*;

/// The rows, and whether any waits to run, remembered until they are next borrowed to be
/// changed: at rest it is asked by a clock, and a walk of a long list is most of what EDM
/// then does.
#[derive(Default)]
pub(super) struct Slots {
    rows: HashMap<Id, Slot>,
    waits: Option<bool>,
}

impl Slots {
    /// Whether a row is running, in line, or held for the schedule, the download limit or a
    /// connector.
    pub(super) fn any_waits(&mut self) -> bool {
        let rows = &self.rows;
        *self.waits.get_or_insert_with(|| {
            rows.values().any(|s| {
                matches!(s.entry.state, State::Queued | State::Running)
                    || s.entry.paused_by_schedule
                    || s.entry.needs_connector
            })
        })
    }
}

impl std::ops::Deref for Slots {
    type Target = HashMap<Id, Slot>;
    fn deref(&self) -> &Self::Target {
        &self.rows
    }
}

impl std::ops::DerefMut for Slots {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.waits = None;
        &mut self.rows
    }
}
