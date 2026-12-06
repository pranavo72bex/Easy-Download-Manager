// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Which crates the checks read. The list is the folders under `crates/` that hold a
//! `Cargo.toml`, not a list written out in each check: a crate added there is read by every rule
//! at once, and a rule that must skip one says so here, beside the others.

use std::path::Path;

/// Where the checks' own crate lives: read by the rules of the workspace's code, but not by the
/// ones about what a product crate may depend on.
pub(crate) const TOOLING: &str = "tooling/xtask";

/// The product crates, as `crates/<name>`, in name order: every folder under `crates/` with a
/// `Cargo.toml`.
pub(crate) fn crates(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root.join("crates"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().join("Cargo.toml").is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .map(|name| format!("crates/{name}"))
        .collect();
    found.sort();
    found
}

/// The product crates and the checks' own crate: what a rule about every Rust file of EDM's own
/// reads.
pub(crate) fn crates_and_tooling(root: &Path) -> Vec<String> {
    let mut found = crates(root);
    found.push(TOOLING.to_string());
    found
}

/// The source folder of each product crate, as `crates/<name>/src`.
pub(crate) fn sources(root: &Path) -> Vec<String> {
    crates(root)
        .into_iter()
        .map(|dir| format!("{dir}/src"))
        .collect()
}

/// The source folders the size gate measures: the product crates' and the checks' own.
pub(crate) fn measured_sources(root: &Path) -> Vec<String> {
    let mut found = sources(root);
    found.push(format!("{TOOLING}/src"));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Scratch;

    fn crate_in(root: &Path, name: &str) {
        let dir = root.join("crates").join(name);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\n"),
        )
        .unwrap();
    }

    #[test]
    fn a_crate_added_under_crates_is_in_every_list() {
        let dir = Scratch::new("workspace");
        crate_in(&dir.0, "edm-b");
        crate_in(&dir.0, "edm-a");
        // A folder without a manifest is not a crate.
        std::fs::create_dir_all(dir.0.join("crates/notes")).unwrap();
        assert_eq!(crates(&dir.0), ["crates/edm-a", "crates/edm-b"]);
        assert_eq!(
            crates_and_tooling(&dir.0),
            ["crates/edm-a", "crates/edm-b", "tooling/xtask"]
        );
        assert_eq!(sources(&dir.0), ["crates/edm-a/src", "crates/edm-b/src"]);
        assert_eq!(
            measured_sources(&dir.0),
            ["crates/edm-a/src", "crates/edm-b/src", "tooling/xtask/src"]
        );
    }

    #[test]
    fn the_real_workspace_is_read_whole() {
        let real = crates(&crate::root());
        for name in [
            "edm-core",
            "edm-js",
            "edm-test-support",
            "edm-gpui",
            "edm-catcher",
        ] {
            assert!(real.contains(&format!("crates/{name}")), "{name}");
        }
    }
}
