// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What the installers are built from, checked before a CI runner finds out.

/* Every icon the packager names has to exist, and be what it claims.
 *
 * A missing `.icns` or `.ico` fails the macOS or Windows job minutes into a
 * build on a machine nobody is watching — this project once had neither. A
 * missing file is something a test can see here in a millisecond. */
#[test]
fn the_icons_the_installers_name_are_all_there() {
    let manifest = include_str!("../Cargo.toml");
    let listed: Vec<&str> = manifest
        .split_once("icons = [")
        .expect("the packager names no icons")
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(|s| s.trim().trim_matches('"'))
        .filter(|s| !s.is_empty())
        .collect();

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut seen = Vec::new();
    for name in &listed {
        let bytes = std::fs::read(root.join(name))
            .unwrap_or_else(|e| panic!("{name} is named by the packager but {e}"));
        assert!(bytes.len() > 100, "{name} is empty");
        let kind = name.rsplit('.').next().unwrap();
        let magic: &[u8] = match kind {
            "png" => b"\x89PNG",
            "icns" => b"icns",
            "ico" => &[0x00, 0x00, 0x01, 0x00],
            other => panic!("{other} is not an icon format the packager reads"),
        };
        assert!(
            bytes.starts_with(magic),
            "{name} does not begin like a {kind} file"
        );
        seen.push(kind);
    }
    for needed in ["icns", "ico", "png"] {
        assert!(
            seen.contains(&needed),
            "no {needed} — that platform cannot be packaged"
        );
    }
}

/* The binary keeps the name everything else uses: the Makefile builds and
 * packages `$(WINDOW)`, edm-gpui, and the packager's main binary is it. */
#[test]
fn the_binary_is_named_what_the_installer_looks_for() {
    let manifest = include_str!("../Cargo.toml");
    assert!(manifest.contains("[[bin]]\nname = \"edm-gpui\""));
    assert!(manifest.contains("binaries = [{ path = \"edm-gpui\", main = true }]"));
    let makefile = include_str!("../../../Makefile");
    assert!(makefile.contains("BINARY := target/release/$(WINDOW)"));
    assert!(makefile.contains("\nWINDOW := edm-gpui\n"));
}

/// The Flatpak's sandbox (gaps row H31): the person's home and the whole disk are never
/// granted, the Download folder is, and the files that name the app agree with its id.
#[test]
fn the_flatpak_keeps_to_the_download_folder_and_its_files_agree() {
    let manifest = include_str!("../../../packaging/flatpak/io.github.pranavo72bex.EDM.yml");
    let rights: Vec<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("- --"))
        .collect();
    assert!(
        rights.contains(&"- --filesystem=xdg-download"),
        "{rights:?}"
    );
    for right in &rights {
        for wide in [
            "=home",
            "=host",
            "=/",
            "=~",
            "--device=all",
            "--socket=ssh-auth",
        ] {
            assert!(!right.contains(wide), "the Flatpak is given {right}");
        }
    }
    // Every filesystem right it has is the Download folder.
    let files: Vec<&&str> = rights
        .iter()
        .filter(|r| r.contains("--filesystem"))
        .collect();
    assert_eq!(files, [&"- --filesystem=xdg-download"]);

    let id = "io.github.pranavo72bex.EDM";
    assert!(manifest.contains(&format!("app-id: {id}\n")));
    assert!(manifest.contains("command: edm-gpui\n"));
    let desktop = include_str!("../../../packaging/flatpak/io.github.pranavo72bex.EDM.desktop");
    assert!(desktop.contains(&format!("Icon={id}\n")));
    assert!(desktop.contains("Exec=edm-gpui "));
    let info = include_str!("../../../packaging/flatpak/io.github.pranavo72bex.EDM.metainfo.xml");
    assert!(info.contains(&format!("<id>{id}</id>")));
    assert!(info.contains(&format!("<launchable type=\"desktop-id\">{id}.desktop")));
    // What the manifest installs is in the repository.
    for path in ["assets/app-icons/128x128.png", "assets/app-icons/icon.svg"] {
        assert!(manifest.contains(path), "{path}");
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(path)
                .exists(),
            "{path}"
        );
    }
}

/// Open and Open folder go through xdg-open on Linux, which comes with
/// xdg-utils: every Linux package has to bring it, or a minimal desktop
/// installs EDM and cannot open what it downloaded.
#[test]
fn every_linux_package_requires_what_opens_files() {
    for (package, text) in [
        (".deb", include_str!("../Cargo.toml")),
        (".rpm", include_str!("../../../packaging/nfpm.yaml")),
        ("Arch", include_str!("../../../packaging/PKGBUILD")),
    ] {
        assert!(
            text.contains("xdg-utils"),
            "the {package} does not require xdg-utils"
        );
    }
}
