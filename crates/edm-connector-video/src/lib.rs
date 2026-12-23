// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! EDM's reader of video pages: a watch page or a list's address in, what it offers out. No
//! window, and nothing of the core's: the core fetches what a reading names.

use edm_net::{clock, cookies, env, javascript, lock, note, redirects, Error};

mod program;
pub mod youtube;

pub use program::run;

/// What the connector says of itself: it has no folder, so EDM reads it from here.
pub const MANIFEST: &str = include_str!("../manifest.json");
