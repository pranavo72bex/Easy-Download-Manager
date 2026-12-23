// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use std::io::Write;
use zip::write::SimpleFileOptions;

const MANIFEST: &str = r#"{"id": "my.site", "name": "My site", "entrypoint": "a.py",
    "matchers": {"domains": ["a.example"]}}"#;

/// A home, and beside it a folder with a connector that names itself.
fn made() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let all = tempfile::tempdir().unwrap();
    let (home, from) = (all.path().join("home"), all.path().join("Downloaded (1)"));
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(from.join("lib")).unwrap();
    fs::write(from.join("manifest.json"), MANIFEST).unwrap();
    fs::write(from.join("a.py"), "a").unwrap();
    fs::write(from.join("lib/b.py"), "b").unwrap();
    (all, home, from)
}

fn zipped(to: &Path, files: &[(&str, &str)]) {
    let mut zip = zip::ZipWriter::new(fs::File::create(to).unwrap());
    for (name, text) in files {
        let mode = SimpleFileOptions::default().unix_permissions(0o744);
        zip.start_file(*name, mode).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

/// What `home` holds, all the way down.
fn names(home: &Path) -> Vec<String> {
    let mut all = Vec::new();
    for entry in fs::read_dir(home).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        all.extend(names(&entry.path()).iter().map(|n| format!("{name}/{n}")));
        all.push(name);
    }
    all.sort();
    all
}

#[test]
fn one_is_added_from_a_folder_and_taken_away() {
    let (_all, home, from) = made();
    assert_eq!(install(&from, &home), Ok("my.site".into()));
    let own = home.join(CONNECTORS).join("my.site");
    assert_eq!(names(&own), names(&from));
    assert_eq!(names(&home).len(), 6, "{:?}", names(&home));

    let again = install(&from, &home).unwrap_err();
    assert_eq!(again, "my.site is there already; remove it first");

    fs::write(home.join(CONNECTORS).join("my.site.log"), "said").unwrap();
    let data = super::super::data_folder(&home, "my.site");
    fs::create_dir_all(&data).unwrap();
    let found = crate::connectors::found(&[], &home.join(CONNECTORS));
    uninstall(&found[0], &home).unwrap();
    assert_eq!(names(&home), ["connector-data", CONNECTORS]);
}

#[test]
fn a_zip_file_holds_it_or_a_folder_with_it() {
    let (all, home, _) = made();
    let (flat, deep) = (all.path().join("flat.zip"), all.path().join("deep.zip"));
    zipped(&flat, &[("manifest.json", MANIFEST), ("a.py", "a")]);
    zipped(
        &deep,
        &[
            ("__MACOSX/site-main/._a.py", ""),
            (
                "site-main/manifest.json",
                &MANIFEST.replace("my.site", "my.other"),
            ),
            ("site-main/a.py", "a"),
        ],
    );
    assert_eq!(install(&flat, &home), Ok("my.site".into()));
    assert_eq!(install(&deep, &home), Ok("my.other".into()));
    let own = home.join(CONNECTORS);
    assert_eq!(names(&own.join("my.other")), ["a.py", "manifest.json"]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let program = own.join("my.site/a.py").metadata().unwrap();
        assert_eq!(program.permissions().mode() & 0o777, 0o755);
    }
}

#[test]
fn a_failed_add_leaves_nothing() {
    let (all, home, from) = made();
    let zip = all.path().join("a.zip");
    let refused = |from: &Path, why: &str| {
        let said = install(from, &home).unwrap_err();
        assert!(said.contains(why), "{said}");
        assert_eq!(names(&home), [""; 0], "{why}");
    };
    for name in ["../a.py", "/a.py", "C:/a.py", "lib/../../a.py", "lib\\a.py"] {
        zipped(
            &zip,
            &[("manifest.json", MANIFEST), ("a.py", "a"), (name, "x")],
        );
        refused(&zip, "is not a place inside a folder");
    }
    zipped(&zip, &[("manifest.json", MANIFEST)]);
    refused(&zip, "a.py");
    fs::write(&zip, "not a zip file").unwrap();
    refused(&zip, "a.zip");
    refused(&all.path().join("gone"), "gone");
    refused(&home, "manifest.json");

    // Too large is seen by its length alone, so the file can be a hole.
    let large = fs::File::create(from.join("large")).unwrap();
    large.set_len(200 << 20).unwrap();
    refused(&from, "it is over 200 MiB");
    fs::remove_file(from.join("large")).unwrap();
    for n in 0..2_000 {
        fs::write(from.join("lib").join(n.to_string()), "").unwrap();
    }
    refused(&from, "it holds over 2,000 files");
}

#[test]
#[cfg(unix)]
fn a_link_is_left_out() {
    let (all, home, from) = made();
    let secret = all.path().join("secret");
    fs::create_dir(&secret).unwrap();
    fs::write(secret.join("key"), "k").unwrap();
    for (to, name) in [
        (&secret, "folder"),
        (&secret.join("key"), "file"),
        (&from, "round"),
    ] {
        std::os::unix::fs::symlink(to, from.join(name)).unwrap();
    }
    install(&from, &home).unwrap();
    let own = home.join(CONNECTORS).join("my.site");
    assert_eq!(names(&own), ["a.py", "lib", "lib/b.py", "manifest.json"]);
}
