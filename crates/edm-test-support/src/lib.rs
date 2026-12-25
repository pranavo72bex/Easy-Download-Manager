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
    built("connector-stand-in", "-p edm-test-support")
}

/// The program cargo built at `name` in `target/<profile>`, or a panic that says to build it with
/// `cargo build <how>`. Looked for in each folder above the running test: it is in `deps` there,
/// and a newer cargo (Arch's, 2026-12-25) puts it deeper, in `build/<crate>/<hash>/out`.
pub fn built(name: &str, how: &str) -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap();
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    exe.ancestors()
        .skip(1)
        .map(|folder| folder.join(&name))
        .find(|program| program.is_file())
        .unwrap_or_else(|| panic!("no {name} above {}: cargo build {how}", exe.display()))
}
