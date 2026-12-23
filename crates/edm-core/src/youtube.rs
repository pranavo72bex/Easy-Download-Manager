// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! YouTube, as the core uses it: the reader is `edm-connector-video`, called as a library until
//! it is asked as a program (docs/gaps.md, CN5g); fetching a framed stream is the core's own.

pub use edm_connector_video::youtube::*;

#[doc(hidden)]
pub mod framed;

pub use crate::videopage::provider::{read, read_at, read_for, read_for_without_numbered};
