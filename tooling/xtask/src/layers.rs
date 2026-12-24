// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! `cargo xtask layers`: the crates are held to the shape they are meant to have (what each may
//! depend on, no window toolkit or sockets where none belong) and each source file to its layout,
//! its spacing, where it reads folders from and its size.

use crate::{doubles, env_check, is_test_file, read, root, sizes, vendor_marks, walk, workspace};
use std::path::{Path, PathBuf};

/* ---------------------------------------------------------------- layers */

/// A crate's manifest, and which of its dependencies are EDM's own.
struct Crate {
    name: String,
    deps: Vec<String>,
    /// Dependencies of any kind (tests' and the build's too) whose version or path the crate
    /// writes itself rather than taking the workspace's (`x.workspace = true`).
    own_versions: Vec<String>,
}

/// The dependencies in `value` (a manifest) not written as `workspace = true`.
fn own_versions(value: &toml::Table) -> Vec<String> {
    let mut tables = vec![value];
    if let Some(targets) = value.get("target").and_then(|t| t.as_table()) {
        tables.extend(targets.values().filter_map(|t| t.as_table()));
    }
    let mut own = Vec::new();
    for table in tables {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(deps) = table.get(kind).and_then(|d| d.as_table()) else {
                continue;
            };
            for (name, spec) in deps {
                let inherited = spec.get("workspace").and_then(|w| w.as_bool()) == Some(true);
                if !inherited {
                    own.push(name.clone());
                }
            }
        }
    }
    own
}

fn manifest(path: &Path) -> Result<Crate, String> {
    let text = read(path)?;
    // A whole document is a table: since toml 1.0, parsing text as a `Value` reads a single
    // value, and a manifest is refused at its first line.
    let value: toml::Table = text
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let own_versions = own_versions(&value);
    let name = value
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or_default()
        .to_string();
    let mut deps = Vec::new();
    // Normal dependencies, including per-target ones; dev-dependencies are
    // tests' and may reach further.
    if let Some(table) = value.get("dependencies").and_then(|d| d.as_table()) {
        deps.extend(table.keys().cloned());
    }
    if let Some(targets) = value.get("target").and_then(|t| t.as_table()) {
        for target in targets.values() {
            if let Some(table) = target.get("dependencies").and_then(|d| d.as_table()) {
                deps.extend(table.keys().cloned());
            }
        }
    }
    Ok(Crate {
        name,
        deps,
        own_versions,
    })
}

const GUI: &[&str] = &[
    "eframe",
    "egui",
    "egui_extras",
    "winit",
    "tray-icon",
    "gtk",
    "rfd",
    "notify-rust",
    "arboard",
    // GPUI, under the names EDM's manifests give it (docs/gaps.md G6).
    "gpui",
    "gpui_platform",
    "gpui-component",
    "gpui-base",
    // GPUI's Android platform, EDM's copy of gpui-mobile's (edm-android alone).
    "gpui-android",
];
const SOCKETS: &[&str] = &["tokio", "reqwest", "librqbit", "hyper"];

pub(crate) fn layers() -> Result<(), String> {
    let root = root();
    let mut wrong = manifest_rules(&root)?;
    wrong.extend(source_rules(&root));
    // A file that grows into a monolith, or a function into a page, is split before it is
    // changed again (`sizes.rs`): `dialogs/`, `app/`, `download/` and `queue/`
    // were each one file of thousands of lines.
    wrong.extend(sizes::check(&root)?);
    // A crate built in more than one version only becomes rarer (`doubles.rs`):
    // no new double in Cargo.lock, and none in more versions than its baseline lists.
    wrong.extend(doubles::check(&root)?);
    wrong.extend(path_rules(&root));
    wrong.extend(migration_rules(&root));
    // Every `EDM_` switch is read through `edm_core::env`'s table.
    wrong.extend(env_check::problems(&root));
    // Every `EDM(<tag>):` change in vendor/ is a row of its README's table (A17, X5).
    wrong.extend(vendor_marks::problems(&root));
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("\n"))
    }
}

/// What the manifests break: a version written in a crate, a dependency a crate may not have, a
/// window toolkit or sockets where none belong.
fn manifest_rules(root: &Path) -> Result<Vec<String>, String> {
    let crates = workspace::crates(root)
        .iter()
        .map(|dir| manifest(&root.join(dir).join("Cargo.toml")))
        .collect::<Result<Vec<_>, _>>()?;

    let mut wrong = Vec::new();
    // Every version once, at the workspace's root: a crate of the desktop
    // workspace (the extension's too) names a dependency with `x.workspace = true`
    // and adds only its own features.
    for member in workspace::crates_and_tooling(root)
        .iter()
        .map(|dir| format!("{dir}/Cargo.toml"))
    {
        for d in manifest(&root.join(&member))?.own_versions {
            wrong.push(format!(
                "{member} writes {d}'s version itself: put it in Cargo.toml's \
                 [workspace.dependencies] and write `{d}.workspace = true`"
            ));
        }
    }
    for c in &crates {
        let own: Vec<&str> = c
            .deps
            .iter()
            .map(String::as_str)
            .filter(|d| d.starts_with("edm-"))
            .collect();
        let (may, no_gui, no_sockets): (&[&str], bool, bool) = match c.name.as_str() {
            // The words both sides speak; nothing else.
            "edm-protocol" => (&[], true, true),
            // EDM's files that are not code, as bytes: nothing else.
            "edm-assets" => (&[], true, true),
            // EDM's own JavaScript: the language alone, no window and no sockets.
            "edm-js" => (&[], true, true),
            // What a connector is, decided without files, sockets or processes.
            "edm-connector" => (&[], true, true),
            // EDM's own media code: files in, files out; nothing of EDM's, no window,
            // no sockets and no async runtime.
            "edm-media" => (&[], true, true),
            // BitTorrent's engine behind EDM's words: the one crate that names
            // librqbit; its sockets are the swarm's, and nothing of EDM's.
            "edm-torrent" => (&[], true, false),
            // EDM's network: how a server is reached, whatever is fetched; edm-js
            // runs the proxy script. No window.
            "edm-net" => (&["edm-js"], true, false),
            // BitTorrent as a connector: no window, and nothing of the core's.
            "edm-connector-torrent" => (
                &["edm-connector", "edm-js", "edm-net", "edm-torrent"],
                true,
                false,
            ),
            // The reader of video pages: no window, and nothing of the core's.
            "edm-connector-video" => (
                &["edm-connector", "edm-js", "edm-media", "edm-net"],
                true,
                false,
            ),
            // What the tests share: nothing of EDM's, and no crate may ship it, as
            // none lists it among those it may depend on (only `[dev-dependencies]` name it).
            "edm-test-support" => (&[], true, true),
            // The engine: no window, no browser.
            "edm-core" => (
                &[
                    "edm-connector",
                    "edm-js",
                    "edm-media",
                    "edm-net",
                    "edm-torrent",
                ],
                true,
                false,
            ),
            // Around the window but not the window.
            "edm-shell" => (&["edm-assets", "edm-core", "edm-protocol"], true, false),
            // What the desktop program does that is not drawing: any window
            // may use it, so it uses none.
            "edm-desktop-base" => (
                &[
                    "edm-assets",
                    "edm-connector-torrent",
                    "edm-connector-video",
                    "edm-core",
                    "edm-protocol",
                    "edm-shell",
                ],
                true,
                false,
            ),
            // The window.
            "edm-gpui" => (
                &[
                    "edm-assets",
                    "edm-core",
                    "edm-protocol",
                    "edm-shell",
                    "edm-desktop-base",
                ],
                false,
                false,
            ),
            // The phone's app (N16): edm-gpui's window on gpui-android, with
            // the phone's services handed to edm-desktop-base's seam, so a window toolkit is
            // allowed here; edm-shell for the running EDM's inbox, which a notification's Retry
            // and Stop All are left in (N6).
            "edm-android" => (
                &["edm-core", "edm-desktop-base", "edm-gpui", "edm-shell"],
                false,
                false,
            ),
            // The extension: only the protocol, and no sockets of its own.
            "edm-catcher" => (&["edm-protocol"], true, true),
            // Safari's extension's program: it starts EDM's host for each message
            // and links nothing of EDM's, no window and no sockets.
            "edm-safari" => (&[], true, true),
            other => {
                wrong.push(format!("{other} is not a crate the layering knows"));
                continue;
            }
        };
        for d in &own {
            if !may.contains(d) {
                wrong.push(format!("{} may not depend on {d}", c.name));
            }
        }
        for d in &c.deps {
            if no_gui && GUI.contains(&d.as_str()) {
                wrong.push(format!("{} may not use a window toolkit ({d})", c.name));
            }
            if no_sockets && SOCKETS.contains(&d.as_str()) {
                wrong.push(format!("{} may not open connections ({d})", c.name));
            }
            // BitTorrent's engine is named in one crate; a test may still
            // run a peer of its own with it.
            if d == "librqbit" && c.name != "edm-torrent" {
                wrong.push(format!(
                    "{} may not use librqbit: BitTorrent's engine is edm-torrent's",
                    c.name
                ));
            }
        }
    }
    Ok(wrong)
}

/// What each product source file breaks: its layout, an inline test module past its limit, a
/// spacing literal or a folder read where it may not be.
fn source_rules(root: &Path) -> Vec<String> {
    let mut wrong = Vec::new();
    // Each product source file's layout and inline tests; then, test files (`tests.rs`,
    // `*_tests.rs`) aside, what it may write.
    for dir in workspace::sources(root) {
        for file in walk(&root.join(&dir)) {
            if file.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let shown = file.strip_prefix(root).unwrap_or(&file).display();
            // One layout: a module with children is `foo.rs` beside `foo/`.
            if file.file_name().is_some_and(|n| n == "mod.rs") {
                wrong.push(format!(
                    "{shown}: a module with children is `foo.rs` beside `foo/`, not `foo/mod.rs`"
                ));
            }
            for (name, lines) in long_inline_tests(&text) {
                wrong.push(format!(
                    "{shown}: its test module `{name}` is {lines} lines inline: move it to a file \
                     of its own (`mod {name};`), as the limit is {MAX_INLINE_TEST_LINES}"
                ));
            }
            if is_test_file(&file) {
                continue;
            }
            // The window's spacing is a step of `widgets/space.rs`.
            if dir == "crates/edm-gpui/src" {
                for (line, written) in spacing_literals(&text) {
                    wrong.push(format!(
                        "{shown}:{line} writes {written}: a gap, padding or margin on the scale is \
                         named in edm-gpui's widgets/space.rs"
                    ));
                }
            }
            // Where a person's files live is worked out in one place.
            if !is_folders_module(&file) {
                for (line, what) in folder_reads(&text) {
                    wrong.push(format!(
                        "{shown}:{line} reads {what}: where a person's files live is \
                         `edm_core::folders`'s to say"
                    ));
                }
            }
        }
    }
    wrong
}

/// A `#[path]` out of a crate's folder.
fn path_rules(root: &Path) -> Vec<String> {
    let mut wrong = Vec::new();
    // No `#[path]` out of a crate's folder: what tests share is the
    // `edm-test-support` crate, named in `[dev-dependencies]`.
    for krate in workspace::crates_and_tooling(root) {
        let home = root.join(&krate);
        for sub in ["src", "tests", "benches", "examples"] {
            for file in walk(&home.join(sub)) {
                if file.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&file).unwrap_or_default();
                for (line, target) in paths_out_of(&text, &file, &home) {
                    let shown = file.strip_prefix(root).unwrap_or(&file).display();
                    wrong.push(format!(
                        "{shown}:{line} includes {target} by `#[path]` from outside {krate}: \
                         put what is shared in `edm-test-support`"
                    ));
                }
            }
        }
    }
    wrong
}

/// A comment or a name that tells the window's migration.
fn migration_rules(root: &Path) -> Vec<String> {
    let mut wrong = Vec::new();
    // The window's move to GPUI is over: no comment or name in a crate says
    // the earlier toolkit or the migration plan's phases. xtask itself is not read: its list of
    // window crates names them to refuse them.
    for krate in workspace::crates(root) {
        let home = root.join(&krate);
        let mut files = vec![home.join("Cargo.toml")];
        for sub in ["src", "tests", "benches", "examples"] {
            files.extend(
                walk(&home.join(sub))
                    .into_iter()
                    .filter(|f| f.extension().is_some_and(|e| e == "rs")),
            );
        }
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let shown = file.strip_prefix(root).unwrap_or(&file).display();
            for (line, word) in migration_words(&text) {
                wrong.push(format!(
                    "{shown}:{line} says {word}: say what the code does and why now, and leave \
                     the window's migration to git history"
                ));
            }
        }
    }
    wrong
}

/// The `#[path = "..."]` attributes of `file` (whose text is `text`) naming a file outside the
/// crate folder `home`, each with its line (from 1) and the path written. The path is taken
/// against `file`'s folder and `..` resolved by its words, without asking the disk.
fn paths_out_of(text: &str, file: &Path, home: &Path) -> Vec<(usize, String)> {
    let base = file.parent().unwrap_or(Path::new(""));
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let Some(target) = line
            .trim()
            .strip_prefix("#[path = \"")
            .and_then(|rest| rest.strip_suffix("\"]"))
        else {
            continue;
        };
        let joined = base.join(target);
        let mut at: Vec<std::path::Component> = Vec::new();
        for part in joined.components() {
            match part {
                std::path::Component::ParentDir => {
                    at.pop();
                }
                std::path::Component::CurDir => {}
                other => at.push(other),
            }
        }
        let resolved: PathBuf = at.iter().collect();
        if !resolved.starts_with(home) {
            found.push((i + 1, target.to_string()));
        }
    }
    found
}

/// The lines of `text` that name the window's earlier toolkit (`egui`, `eframe`) or a phase of
/// the migration plan (`Phase B`), case aside, by line number. Words are split at anything but
/// a letter or digit, so `egui_extras` and a test named `…_egui_…` are found, and a word that
/// only holds the letters (`DecodeFrame`, an installer's `dmReplaceEguiWindow`) is not.
fn migration_words(text: &str) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        let words: Vec<&str> = lower
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        if words.iter().any(|w| *w == "egui" || *w == "eframe") {
            found.push((n + 1, "the earlier window toolkit"));
        } else if words
            .windows(2)
            .any(|pair| pair[0] == "phase" && matches!(pair[1], "a" | "b" | "c" | "d" | "e"))
        {
            found.push((n + 1, "a phase of the migration"));
        }
    }
    found
}

/// What only `edm-core/src/folders.rs` may read: the `dirs` crate, and the
/// variables and paths that say where a person's folders are. AppRun's `XDG_DATA_DIRS`
/// (`processes.rs`) names a variable a child is given, not a folder read, and is not here.
const FOLDER_READS: &[&str] = &[
    "dirs::",
    "\"HOME\"",
    "\"USERPROFILE\"",
    "\"APPDATA\"",
    "\"LOCALAPPDATA\"",
    "\"XDG_CONFIG_HOME\"",
    "\"XDG_DATA_HOME\"",
    "\"Library/Application Support\"",
    "\"Library/LaunchAgents\"",
];

/// The methods that space a window's parts: gaps, paddings, margins.
const SPACING_METHODS: &[&str] = &[
    "gap", "gap_x", "gap_y", "p", "px", "py", "pt", "pb", "pl", "pr", "m", "mx", "my", "mt", "mb",
    "ml", "mr",
];

/// edm-gpui's spacing scale (`widgets/space.rs`), as a literal is written.
const SPACING_SCALE: &[&str] = &[
    "2.0", "4.0", "6.0", "8.0", "10.0", "12.0", "16.0", "20.0", "24.0",
];

/// The lines of `text` (from 1) that space a part by a literal on the scale, with what each
/// writes. Comments are passed over; a value off the scale is a control's own measure.
fn spacing_literals(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for method in SPACING_METHODS {
            for px in ["px(", "crate::window::zoom::px(", "gpui::px("] {
                for value in SPACING_SCALE {
                    let written = format!(".{method}({px}{value}))");
                    if line.contains(&written) {
                        found.push((i + 1, written));
                    }
                }
            }
        }
    }
    found
}

/// Whether `file` is `edm_core::folders` itself, or its tests.
fn is_folders_module(file: &Path) -> bool {
    let shown = file.to_string_lossy().replace('\\', "/");
    shown.ends_with("edm-core/src/folders.rs")
        || shown.contains("edm-core/src/folders/")
        // Safari's extension's program reads no folder: it gives the host it starts the
        // person's own `HOME`, which the extension's sandbox replaced, and the host then asks
        // `edm_core::folders` as it always does.
        || shown.ends_with("edm-safari/src/relay.rs")
}

/// The lines of `text` (numbered from 1) that read one of [`FOLDER_READS`], with what each
/// reads. Comments are passed over: they may name a folder.
fn folder_reads(text: &str) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let code = line.trim_start();
        if code.starts_with("//") {
            continue;
        }
        if let Some(what) = FOLDER_READS.iter().find(|w| code.contains(**w)) {
            found.push((i + 1, *what));
        }
    }
    found
}

/// The most lines a test module may have written inside a product file.
const MAX_INLINE_TEST_LINES: usize = 100;

/// The `#[cfg(test)] mod name { ... }` blocks of `text` longer than
/// [`MAX_INLINE_TEST_LINES`], each with its length. A block is one opened at the start of a line
/// and closed by the first `}` alone at the start of a line, as rustfmt writes a module.
fn long_inline_tests(text: &str) -> Vec<(String, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(name) = line
            .strip_prefix("mod ")
            .and_then(|rest| rest.strip_suffix(" {"))
        else {
            continue;
        };
        if i == 0 || lines[i - 1].trim() != "#[cfg(test)]" {
            continue;
        }
        let length = lines[i + 1..]
            .iter()
            .position(|l| *l == "}")
            .unwrap_or(lines.len() - i - 1);
        if length > MAX_INLINE_TEST_LINES {
            found.push((name.to_string(), length));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Scratch;

    #[test]
    fn the_crates_are_layered_as_they_should_be() {
        if let Err(why) = layers() {
            panic!("{why}");
        }
    }

    #[test]
    fn the_windows_migration_is_not_told_in_the_crates() {
        let text = "// as in the egui window\n\
                    fn the_egui_windows_menus() {}\n\
                    // egui_extras's table\n\
                    // Phase B check 1\n\
                    fn decode() { VTDecompressionSessionDecodeFrame(); }\n\
                    Section \"dmReplaceEguiWindow\"\n\
                    // a phase by phase plan; Phase F\n";
        let lines: Vec<usize> = migration_words(text).into_iter().map(|(n, _)| n).collect();
        assert_eq!(lines, [1, 2, 3, 4]);
    }

    #[test]
    fn spacing_on_the_scale_is_named() {
        let text =
            "    .gap(px(4.0))\n    .px(px(space::L))\n    // .p(px(8.0))\n    .pl(px(9.0))\n";
        assert_eq!(spacing_literals(text), [(1, ".gap(px(4.0))".to_string())]);
    }

    #[test]
    fn a_path_attribute_stays_inside_its_crate() {
        let home = Path::new("/r/crates/edm-core");
        let file = home.join("tests/live.rs");
        let text = "#[path = \"common/mp4_samples.rs\"]\nmod a;\n\
                    #[path = \"../../../test-support/secrets.rs\"]\nmod b;\n";
        assert_eq!(
            paths_out_of(text, &file, home),
            [(3, "../../../test-support/secrets.rs".to_string())]
        );
        let inside = home.join("src/media.rs");
        assert!(paths_out_of("#[path = \"media/tests.rs\"]", &inside, home).is_empty());
    }

    #[test]
    fn a_folder_is_read_in_edm_core_folders_alone() {
        let text = "// dirs::home_dir() in a comment is passed over\n\
                    let a = 1;\n\
                    let h = std::env::var_os(\"HOME\");\n\
                    let d = dirs::download_dir();\n\
                    let x = std::env::var_os(\"XDG_DATA_DIRS\");\n";
        assert_eq!(folder_reads(text), [(3, "\"HOME\""), (4, "dirs::")]);
        assert!(is_folders_module(Path::new(
            r"C:\EDM\crates/edm-core/src\folders.rs"
        )));
        assert!(!is_folders_module(Path::new(
            "crates/edm-shell/src/settings.rs"
        )));
    }

    #[test]
    fn a_long_inline_test_module_is_found_and_a_short_one_or_a_file_is_not() {
        let short = "fn a() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn b() {}\n}\n";
        assert!(long_inline_tests(short).is_empty());
        let body = "    // a line\n".repeat(MAX_INLINE_TEST_LINES + 1);
        let long = format!("#[cfg(test)]\nmod more_tests {{\n{body}}}\n");
        assert_eq!(
            long_inline_tests(&long),
            [("more_tests".to_string(), MAX_INLINE_TEST_LINES + 1)]
        );
        // Not a test's, or a file of its own.
        assert!(long_inline_tests(&format!("mod inner {{\n{body}}}\n")).is_empty());
        assert!(long_inline_tests("#[cfg(test)]\nmod tests;\n").is_empty());
    }

    #[test]
    fn a_manifest_names_its_crate_and_every_dependency_but_the_tests() {
        let dir = Scratch::new("manifest");
        let path = dir.0.join("Cargo.toml");
        std::fs::write(
            &path,
            "[package]\nname = \"edm-x\"\n\n[dependencies]\nedm-core = \"1\"\n\n\
             [dev-dependencies]\ntempfile = \"3\"\n\n\
             [target.'cfg(windows)'.dependencies]\nwindows-sys = \"1\"\n",
        )
        .unwrap();
        let read = manifest(&path).unwrap();
        assert_eq!(read.name, "edm-x");
        assert_eq!(read.deps, ["edm-core", "windows-sys"]);
        assert_eq!(read.own_versions, ["edm-core", "tempfile", "windows-sys"]);

        // Taken from the workspace, with or without features of its own: none written here.
        std::fs::write(
            &path,
            "[package]\nname = \"edm-x\"\n\n[dependencies]\nedm-core.workspace = true\n\
             tokio = { workspace = true, features = [\"fs\"] }\n\n\
             [build-dependencies]\nembed-resource = { version = \"3\" }\n",
        )
        .unwrap();
        assert_eq!(manifest(&path).unwrap().own_versions, ["embed-resource"]);

        std::fs::write(&path, "[package\n").unwrap();
        assert!(manifest(&path).err().unwrap().contains("Cargo.toml"));
        assert!(manifest(&dir.0.join("none.toml")).is_err());
    }

    /// A crate added under `crates/` that the layering does not know is refused, and a crate that
    /// writes its own dependency version is found, as the listed ones are.
    #[test]
    fn a_crate_nobody_listed_breaks_the_layering() {
        let dir = Scratch::new("layering");
        let home = dir.0.join("crates/edm-new");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(
            home.join("Cargo.toml"),
            "[package]\nname = \"edm-new\"\n\n[dependencies]\nserde = \"1\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.0.join("tooling/xtask")).unwrap();
        std::fs::write(
            dir.0.join("tooling/xtask/Cargo.toml"),
            "[package]\nname = \"xtask\"\n",
        )
        .unwrap();
        let wrong = manifest_rules(&dir.0).unwrap().join("\n");
        assert!(
            wrong.contains("edm-new is not a crate the layering knows"),
            "{wrong}"
        );
        assert!(
            wrong.contains("crates/edm-new/Cargo.toml writes serde's version itself"),
            "{wrong}"
        );
    }
}
