// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The hints EDM gives once ever: when each is due, and the setting that
//! marks it given. What a hint says, and where, is the presentation's.

use std::sync::Arc;

use edm_core::{Entry, State};

use crate::Settings;

/// A download this big (5 GiB) is worth scheduling for the night.
pub const BIG: u64 = 5 << 30;

/// A hint given once ever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    /// A big download is running: the Scheduler can run it at night.
    BigDownload,
}

impl Hint {
    /// Whether the hint is due now: not given before, and the rows call
    /// for it.
    pub fn due(self, settings: &Settings, rows: &[Arc<Entry>]) -> bool {
        match self {
            Hint::BigDownload => {
                !settings.hinted_big
                    && rows.iter().any(|r| {
                        r.state == State::Running && r.progress.total.is_some_and(|t| t >= BIG)
                    })
            }
        }
    }

    /// Marks the hint given in `settings`, to be saved.
    pub fn mark(self, settings: &mut Settings) {
        match self {
            Hint::BigDownload => settings.hinted_big = true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(state: State, total: Option<u64>) -> Arc<Entry> {
        Arc::new(
            serde_json::from_value(serde_json::json!({
                "id": 1,
                "url": "http://example.com/f.bin",
                "state": serde_json::to_value(state).unwrap(),
                "progress": {"downloaded": 0, "total": total, "speed": 0.0, "eta": null},
                "filename": "f.bin",
            }))
            .unwrap(),
        )
    }

    #[test]
    fn the_big_download_hint_is_due_once_for_a_running_download_of_five_gigabytes() {
        let mut settings = Settings::default();
        let big = [row(State::Running, Some(BIG))];
        assert!(Hint::BigDownload.due(&settings, &big));
        assert!(!Hint::BigDownload.due(&settings, &[row(State::Running, Some(BIG - 1))]));
        assert!(!Hint::BigDownload.due(&settings, &[row(State::Paused, Some(BIG))]));
        assert!(!Hint::BigDownload.due(&settings, &[row(State::Running, None)]));
        Hint::BigDownload.mark(&mut settings);
        assert!(!Hint::BigDownload.due(&settings, &big), "given once");
    }
}
