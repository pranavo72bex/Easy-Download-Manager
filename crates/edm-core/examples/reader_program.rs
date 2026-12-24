// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connector for video pages as a program, with a stand-in for its JavaScript engine: what
//! `tests/youtube_cover.rs` has asked in place of EDM's own.

fn main() -> std::io::Result<()> {
    if let Some(program) = std::env::var_os("TEST_ENGINE") {
        edm_core::javascript::set_host(Some(edm_core::javascript::Host {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
        }));
    }
    edm_connector_video::run()
}
