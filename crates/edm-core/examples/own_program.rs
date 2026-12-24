// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The connectors that come with EDM as a program, `--connector <id>` as EDM's own is asked, and
//! with a stand-in for the JavaScript engine: what the tests have asked in place of EDM's own.

fn main() -> std::io::Result<()> {
    if std::env::args().any(|arg| arg == "edm.torrent") {
        return edm_connector_torrent::run();
    }
    if let Some(program) = std::env::var_os("TEST_ENGINE") {
        edm_core::javascript::set_host(Some(edm_core::javascript::Host {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
        }));
    }
    edm_connector_video::run()
}
