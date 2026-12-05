// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The unit tests of the extractor (`extract.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(windows)]
#[test]
fn windows_device_names_and_trailing_dots_are_not_extracted() {
    assert!(super::safe_path("docs/readme.txt").is_some());
    assert!(super::safe_path("docs/COM1").is_none());
    assert!(super::safe_path("aux.txt").is_none());
    assert!(super::safe_path("nul/x").is_none());
    assert!(super::safe_path("a/b.").is_none());
    assert!(super::safe_path("a/b ").is_none());
}

use super::*;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

fn build(dir: &Path, name: &str, f: impl FnOnce(&mut ZipWriter<File>)) -> PathBuf {
    let path = dir.join(name);
    let mut w = ZipWriter::new(File::create(&path).unwrap());
    f(&mut w);
    w.finish().unwrap();
    path
}

fn run(archive: &Path) -> Result<Extracted, Error> {
    extract(
        archive,
        &Limits::default(),
        &AtomicBool::new(false),
        None,
        &|_, _| {},
    )
}

fn opts() -> SimpleFileOptions {
    SimpleFileOptions::default()
}

/// The confined extraction gives what the plain one does, a second time beside the first as
/// well, into a chosen folder too (gaps row H9).
#[test]
fn a_confined_extraction_gives_what_a_plain_one_does() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "pics.zip", |w| {
        w.start_file("a.txt", opts()).unwrap();
        w.write_all(b"hello").unwrap();
        w.start_file("sub/b.txt", opts()).unwrap();
        w.write_all(b"world").unwrap();
    });
    let ask = |into: Option<&Path>| {
        extract_in_with_confined(
            &a,
            into,
            None,
            &Limits::default(),
            &AtomicBool::new(false),
            None,
        )
    };
    let (got, confined) = ask(None);
    let got = got.unwrap();
    assert_eq!(got.folder, t.path().join("pics"));
    assert_eq!(fs::read(got.folder.join("sub/b.txt")).unwrap(), b"world");
    let (again, _) = ask(None);
    assert_eq!(again.unwrap().folder, t.path().join("pics (1)"));
    let elsewhere = tempfile::tempdir().unwrap();
    let (there, _) = ask(Some(elsewhere.path()));
    let there = there.unwrap();
    assert_eq!(there.folder, elsewhere.path().join("pics"));
    assert_eq!(fs::read(there.folder.join("a.txt")).unwrap(), b"hello");
    // Said, not assumed: where the kernel holds a thread, it held this one.
    let (_, kernel_holds) =
        crate::sandbox::run_confined(&crate::sandbox::Allowed::default(), || ());
    assert_eq!(confined, kernel_holds);
}

#[test]
fn a_plain_archive_extracts_into_a_folder_of_its_own() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "pics.zip", |w| {
        w.start_file("a.txt", opts()).unwrap();
        w.write_all(b"hello").unwrap();
        w.add_directory("sub/", opts()).unwrap();
        w.start_file("sub/b.txt", opts()).unwrap();
        w.write_all(b"world").unwrap();
    });
    let got = run(&a).unwrap();
    assert_eq!(got.folder, t.path().join("pics"));
    assert_eq!((got.files, got.bytes), (2, 10));
    assert_eq!(fs::read(got.folder.join("sub/b.txt")).unwrap(), b"world");
    assert!(a.exists(), "the archive is kept");
    // A second time goes beside the first, replacing nothing.
    let again = run(&a).unwrap();
    assert_eq!(again.folder, t.path().join("pics (1)"));
    assert_eq!(fs::read(got.folder.join("a.txt")).unwrap(), b"hello");
}

#[test]
fn entries_that_leave_the_folder_fail_the_whole_archive_before_any_write() {
    for bad in [
        "../evil.txt",
        "a/../../evil.txt",
        "/etc/evil.txt",
        "\\evil.txt",
        "..\\evil.txt",
        "a\\..\\..\\evil.txt",
        "C:\\evil.txt",
        "c:/evil.txt",
        "file.txt:stream",
    ] {
        let t = tempfile::tempdir().unwrap();
        let a = build(t.path(), "z.zip", |w| {
            w.start_file("fine.txt", opts()).unwrap();
            w.write_all(b"x").unwrap();
            w.start_file(bad, opts()).unwrap();
            w.write_all(b"x").unwrap();
        });
        assert!(
            matches!(run(&a), Err(Error::Escapes(_))),
            "{bad} should be refused"
        );
        assert!(!t.path().join("z").exists(), "{bad}: nothing is made");
        assert!(!t.path().join("evil.txt").exists());
    }
}

#[test]
fn a_symbolic_link_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.add_symlink("link", "/etc/passwd", opts()).unwrap();
    });
    assert!(matches!(run(&a), Err(Error::Special(_))));
    assert!(!t.path().join("z").exists());
}

#[test]
fn only_files_and_folders_pass_the_mode_check() {
    assert!(plain_mode(None) && plain_mode(Some(0o100644)) && plain_mode(Some(0o040755)));
    for special in [0o120777, 0o020644, 0o060644, 0o010644, 0o140644] {
        assert!(!plain_mode(Some(special)), "{special:o}");
    }
}

#[test]
fn the_same_name_twice_or_in_another_case_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file("A.txt", opts()).unwrap();
        w.start_file("a.TXT", opts()).unwrap();
    });
    assert!(matches!(run(&a), Err(Error::Duplicate(_))));
}

#[test]
fn a_file_that_is_also_a_folder_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file("x", opts()).unwrap();
        w.add_directory("x/", opts()).unwrap();
    });
    assert!(run(&a).is_err());
    assert!(!t.path().join("z").exists());
}

#[test]
fn totals_past_the_limits_are_refused() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        for n in 0..5 {
            w.start_file(format!("{n}"), opts()).unwrap();
        }
    });
    let few = Limits {
        max_entries: 3,
        ..Limits::default()
    };
    let no = AtomicBool::new(false);
    assert!(matches!(
        extract(&a, &few, &no, None, &|_, _| {}),
        Err(Error::TooBig(_))
    ));
    let b = build(t.path(), "b.zip", |w| {
        w.start_file("big", opts()).unwrap();
        w.write_all(&[7u8; 4096]).unwrap();
    });
    let small = Limits {
        max_bytes: 1000,
        ..Limits::default()
    };
    assert!(matches!(
        extract(&b, &small, &no, None, &|_, _| {}),
        Err(Error::TooBig(_))
    ));
    assert!(!t.path().join("b").exists());
}

#[test]
fn a_bomb_is_refused_by_its_ratio() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file(
            "zeros",
            opts().compression_method(zip::CompressionMethod::Deflated),
        )
        .unwrap();
        w.write_all(&vec![0u8; 8 << 20]).unwrap();
    });
    let strict = Limits {
        max_ratio: 100,
        ratio_floor: 1 << 20,
        ..Limits::default()
    };
    assert!(matches!(
        extract(&a, &strict, &AtomicBool::new(false), None, &|_, _| {}),
        Err(Error::TooBig(_))
    ));
    assert!(!t.path().join("z").exists());
}

#[test]
fn a_truncated_or_garbage_file_is_unreadable_not_a_panic() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file("a", opts()).unwrap();
        w.write_all(&[1u8; 5000]).unwrap();
    });
    let bytes = fs::read(&a).unwrap();
    fs::write(&a, bytes.get(..bytes.len() / 2).unwrap()).unwrap();
    assert!(matches!(run(&a), Err(Error::Unreadable(_))));
    let g = t.path().join("g.zip");
    fs::write(&g, b"not a zip at all").unwrap();
    assert!(matches!(run(&g), Err(Error::Unreadable(_))));
    let e = t.path().join("e.zip");
    fs::write(&e, b"").unwrap();
    assert!(matches!(run(&e), Err(Error::Unreadable(_))));
}

#[test]
fn a_corrupt_entry_midway_removes_what_was_made() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file("first", opts()).unwrap();
        w.write_all(b"fine").unwrap();
        w.start_file(
            "second",
            opts().compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        w.write_all(&[9u8; 3000]).unwrap();
    });
    // Flip a stored byte of the second entry: its checksum fails.
    let mut bytes = fs::read(&a).unwrap();
    let at = bytes.windows(8).rposition(|w| w == [9u8; 8]).unwrap();
    *bytes.get_mut(at).unwrap() = 1;
    fs::write(&a, bytes).unwrap();
    assert!(run(&a).is_err());
    assert!(
        !t.path().join("z").exists(),
        "a failure leaves no half folder"
    );
}

#[test]
fn a_cancel_stops_and_removes_the_folder() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file("a", opts()).unwrap();
        w.write_all(b"x").unwrap();
    });
    let cancel = AtomicBool::new(true);
    assert!(matches!(
        extract(&a, &Limits::default(), &cancel, None, &|_, _| {}),
        Err(Error::Cancelled)
    ));
    assert!(!t.path().join("z").exists());
}

#[test]
fn a_file_already_in_the_way_is_never_replaced() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file("a", opts()).unwrap();
        w.write_all(b"new").unwrap();
    });
    let folder = t.path().join("chosen");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("a"), b"mine").unwrap();
    // `extract_into` wants a folder that is not there yet.
    assert!(extract_into(
        &a,
        &folder,
        &Limits::default(),
        &AtomicBool::new(false),
        None,
        &|_, _| {}
    )
    .is_err());
    assert_eq!(fs::read(folder.join("a")).unwrap(), b"mine");
}

#[test]
fn a_chosen_folder_gets_the_new_folder_and_a_missing_one_is_an_error() {
    let t = tempfile::tempdir().unwrap();
    let a = build(t.path(), "z.zip", |w| {
        w.start_file("a", opts()).unwrap();
        w.write_all(b"x").unwrap();
    });
    let elsewhere = t.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    let no = AtomicBool::new(false);
    let got = extract_in(
        &a,
        Some(&elsewhere),
        &Limits::default(),
        &no,
        None,
        &|_, _| {},
    )
    .unwrap();
    assert_eq!(got.folder, elsewhere.join("z"));
    let gone = t.path().join("nowhere");
    assert!(extract_in(&a, Some(&gone), &Limits::default(), &no, None, &|_, _| {}).is_err());
    assert!(!gone.exists());
}

#[test]
fn only_zip_names_are_offered() {
    assert!(is_zip("a.ZIP") && is_zip("x.y.zip"));
    assert!(!is_zip("a.zipx") && !is_zip("a.tar.gz") && !is_zip("zip"));
}
