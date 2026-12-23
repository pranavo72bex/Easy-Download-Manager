// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What EDM's crates' tests share: each crate names it in its
//! `[dev-dependencies]`, so it is never built into the program, and no test
//! reaches into another crate's folder by `#[path]` (`cargo xtask layers`).

pub mod load;
pub mod secrets;

pub use load::allowing_for_load;

/// The connector to test with (`src/bin/connector-stand-in.rs`). Cargo builds it beside the tests
/// when the whole workspace is tested; for one crate, `cargo build -p edm-test-support` first.
pub fn connector_stand_in() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap();
    // target/<profile>/deps/<test>
    let beside = exe.ancestors().nth(2).unwrap();
    let program = beside.join(format!(
        "connector-stand-in{}",
        std::env::consts::EXE_SUFFIX
    ));
    assert!(
        program.exists(),
        "{} is not built: cargo build -p edm-test-support",
        program.display()
    );
    program
}
