// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector as a program of its own, for its tests: EDM ships it as its own program started
//! again (`docs/how-it-works.md`, "Why connectors are built so").

fn main() -> std::io::Result<()> {
    edm_connector_torrent::run()
}
