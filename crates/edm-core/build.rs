// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! With the `blood` feature, builds `blood/edm-core` as a static library and links it.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_BLOOD").is_none() {
        return;
    }
    let target = std::env::var("TARGET").expect("cargo sets TARGET");
    let source = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets it"))
        .join("../../blood/edm-core");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    println!("cargo:rerun-if-changed={}", source.display());

    let installed =
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".blood/bin/blood"));
    let blood = installed
        .filter(|path| path.exists())
        .unwrap_or_else(|| PathBuf::from("blood"));
    let built = Command::new(blood)
        .current_dir(&source)
        .args(["build", "edm.core.abi", "--release", "--emit", "staticlib"])
        .args(["--target", &target, "-o"])
        .arg(out.join("libedm_blood.a"))
        .status()
        .expect("the `blood` feature needs the Blood compiler");
    assert!(
        built.success(),
        "Blood could not build edm.core.abi for {target}"
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=edm_blood");
}
