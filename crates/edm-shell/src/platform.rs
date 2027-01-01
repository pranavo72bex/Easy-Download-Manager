// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What edm-shell asks of the system it runs on, each system its own way: `opener` (opening a
//! finished file and showing it in its folder, reached by `shell`), `access` (EDM's home kept to this account on
//! Windows, reached by `instance`), `bundle` (EDM.app changed for a newer one on macOS, reached by
//! `update::silent`) and `programs` (the system's own programs edm-shell runs: `ps`,
//! macOS's `open`, Windows' `reg.exe`). A system's files sit here, chosen in this
//! module.

pub(crate) mod access;
pub(crate) mod bundle;
pub(crate) mod opener;
pub(crate) mod programs;
