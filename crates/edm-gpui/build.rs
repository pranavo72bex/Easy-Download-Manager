// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The Windows program's own description: its icon, and the product name and
//! version Explorer, SmartScreen and a code signature read off it. No manifest: GPUI links its own into
//! every program built on it (per-monitor DPI, asInvoker, the system's
//! common controls), and a second one is a duplicate resource the linker
//! refuses. On macOS a release's linker is asked to keep one copy of functions that came out the
//! same, as Windows' does by itself: 152 KB less (2026-12-24), and to leave out the list of where
//! functions begin, which only a debugger reads. Nothing is done for any other system.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icons/icon.ico");
    let system = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if system == "macos" && std::env::var("PROFILE").as_deref() == Ok("release") {
        println!("cargo:rustc-link-arg-bins=-O2");
        println!("cargo:rustc-link-arg-bins=-Wl,-no_function_starts");
    }
    if system != "windows" {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let mut parts = version
        .split(['.', '-'])
        .map(|p| p.parse::<u16>().unwrap_or(0));
    let (major, minor, patch) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let icon = std::path::Path::new(&dir)
        .join("..")
        .join("..")
        .join("assets")
        .join("app-icons")
        .join("icon.ico");
    let icon = icon.display().to_string().replace('\\', "\\\\");
    let rc = format!(
        r#"1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "EDM contributors"
      VALUE "FileDescription", "EDM download manager"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "edm-gpui"
      VALUE "LegalCopyright", "Copyright (C) 2026 pranavo72bex and the EDM contributors. GPL-3.0-or-later."
      VALUE "OriginalFilename", "edm-gpui.exe"
      VALUE "ProductName", "EDM"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    let path = std::path::Path::new(&out).join("EDM.rc");
    if let Err(e) = std::fs::write(&path, rc) {
        println!("cargo:warning=the program's description could not be written: {e}");
        return;
    }
    // A release is built on CI, which must not ship without it; a build
    // from another system with no resource compiler goes on without.
    if let Err(e) = embed_resource::compile(&path, embed_resource::NONE).manifest_optional() {
        if std::env::var_os("CI").is_some() {
            println!("cargo:warning=the program's description could not be compiled: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=built without the program's description: {e}");
    }
}
