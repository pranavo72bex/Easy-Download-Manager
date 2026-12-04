// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Extracting a finished archive (a ZIP here; a tar in `extract/tar.rs`, a 7z in
//! `extract/sevenz.rs`, a RAR in `extract/rar.rs`) into a folder of its own.
//!
//! An archive is outside input, so it is read before it is trusted: every
//! entry is checked first, and nothing is written unless all of them pass.
//! An entry that would land outside the folder (`..`, an absolute or drive
//! path, a backslash trick), a symbolic link, a device file, a password-
//! protected entry when no password is given, two names that are one on a
//! case-folding disk, or totals past the limits fail the whole archive. With a
//! password (`extract_in_with`), a ZIP's AES or older PKWARE cipher and a 7z's
//! AES are undone (`extract/crypt.rs`), and the password is proved on one entry
//! before anything is written: a wrong one is said as such, never unpacked
//! into nonsense. Nothing is repaired, nothing extracted is opened or run,
//! and the archive is left where it was.
//!
//! The destination is always a new folder beside the archive (`name`, then
//! `name (1)`…), so no file already on disk is ever replaced. Declared
//! sizes are not believed: the bytes actually written are counted against
//! the limits as well. A failure or a cancel removes the folder it made.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// How much an archive may ask for.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Bytes of all files together, once extracted.
    pub max_bytes: u64,
    /// Files and folders together.
    pub max_entries: usize,
    /// Extracted size over stored size, for an archive past `ratio_floor`
    /// bytes (a small file may compress very well without being a bomb).
    pub max_ratio: u64,
    /// Bytes an archive may have before the ratio limit is applied.
    pub ratio_floor: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_bytes: 64 << 30,
            max_entries: 200_000,
            max_ratio: 1000,
            ratio_floor: 1 << 30,
        }
    }
}

/// The largest dictionary (the window of bytes a match copies from) EDM unpacks with, for LZMA,
/// LZMA2 and RAR 5 (gaps rows H35c to H35e): 1.5 GiB, which is 7-Zip's largest choosable
/// (1536 MB) and above RAR 5's own largest (1 GiB). The formats allow 4 GiB, and a window
/// grows to its dictionary as bytes are unpacked, so a crafted archive of zeros could hold
/// 4 GiB of memory; one asking for more than this is refused before anything is unpacked.
/// The maintainer's standing word (take the recommended option), 2026-11-27.
pub(crate) const MOST_DICTIONARY: u64 = 1536 << 20;

/// What a refusal of a dictionary over [`MOST_DICTIONARY`] says.
pub(crate) const DICTIONARY_TOO_LARGE: &str = "its dictionary is over 1.5 GiB";

/// What an extraction made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extracted {
    /// The new folder the files were put in.
    pub folder: PathBuf,
    /// How many files were extracted.
    pub files: usize,
    /// How many bytes they came to.
    pub bytes: u64,
}

/// What one extraction is given beside its archive and folder.
struct Job<'a> {
    password: Option<&'a str>,
    limits: &'a Limits,
    cancel: &'a AtomicBool,
    origin: Option<&'a str>,
    progress: &'a dyn Fn(u64, u64),
}

/// Why an archive was not extracted.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The file is not an archive EDM can read.
    #[error("this is not an archive that can be read: {0}")]
    Unreadable(String),
    /// An entry would land outside the folder.
    #[error("the archive has an entry that would leave its folder: {0}")]
    Escapes(String),
    /// An entry is a link or a special file.
    #[error("the archive holds a link or special file, which EDM does not extract: {0}")]
    Special(String),
    /// An entry is protected by a password and none was given: the caller may ask for one
    /// and call [`extract_in_with`]. Its words are those it had before EDM could use one.
    #[error("the archive is password-protected, which EDM does not extract: {0}")]
    Encrypted(String),
    /// The password given is not the archive's (for a 7z or a ZIP's older cipher, whose
    /// bytes carry no check of their own, also what damaged encrypted bytes look like).
    #[error("wrong password for {0}")]
    WrongPassword(String),
    /// The archive is packed with a method EDM does not unpack; the text names it.
    #[error("the archive is packed with {0}, which EDM does not unpack")]
    Method(String),
    /// Two entries have the same name.
    #[error("the archive lists the same name twice: {0}")]
    Duplicate(String),
    /// The archive is past a limit; the text names which.
    #[error("the archive is larger than EDM will extract ({0})")]
    TooBig(&'static str),
    /// The person stopped it.
    #[error("the archive was stopped")]
    Cancelled,
    /// The disk refused; the text says how.
    #[error("{0}")]
    Io(String),
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}

/// Whether a file name is a ZIP.
pub fn is_zip(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".zip")
}

mod crypt;
pub mod passwords;
mod rar;
mod sevenz;
mod tar;
mod zipcrypt;
pub use rar::is_rar;
pub use sevenz::is_7z;
pub use tar::is_tar;

/// Whether a file name is an archive this extracts: a ZIP, a tar plain or gzipped, a 7z or
/// a RAR.
pub fn is_archive(name: &str) -> bool {
    is_zip(name) || is_tar(name) || is_7z(name) || is_rar(name)
}

/// Whether a Unix mode, if the entry has one, is a file or a folder: not a
/// link, a device, a pipe or a socket.
fn plain_mode(mode: Option<u32>) -> bool {
    matches!(mode.map_or(0, |m| m & 0o170000), 0 | 0o100000 | 0o040000)
}

/// The first entry, of `paths`, that would sit inside an entry that is a file: `seen` holds
/// each entry's path in lower case and whether it is a folder. Without this a file `a` and a
/// file `a/b` would pass the first pass and fail only once `a` was written.
fn inside_a_file<'a>(
    paths: impl IntoIterator<Item = &'a Path>,
    seen: &std::collections::HashMap<String, bool>,
) -> Option<String> {
    paths.into_iter().find_map(|path| {
        path.ancestors()
            .skip(1)
            .filter(|a| !a.as_os_str().is_empty())
            .any(|a| seen.get(&a.to_string_lossy().to_lowercase()) == Some(&false))
            .then(|| path.display().to_string())
    })
}

/// A path inside the archive that stays inside the folder: relative, with
/// no `..`, no drive, no stream suffix, no empty or NUL-bearing part, under
/// either slash; and on Windows no device name or trailing dot or space.
fn safe_path(raw: &str) -> Option<PathBuf> {
    if raw.is_empty() || raw.contains('\0') || raw.starts_with('/') || raw.starts_with('\\') {
        return None;
    }
    let mut out = PathBuf::new();
    for part in raw.split(['/', '\\']) {
        match part {
            "" | "." => continue,
            ".." => return None,
            p if p.contains(':') => return None,
            // Names Windows reads as devices, or strips a trailing dot or space
            // from, are not files it can write under that name.
            p if cfg!(windows)
                && (crate::probe::reserved_on_windows(p)
                    || p.ends_with('.')
                    || p.ends_with(' ')) =>
            {
                return None;
            }
            p => out.push(p),
        }
    }
    // Only plain parts: a prefix or root can come from nothing else, but
    // this is the check the folder's safety rests on.
    if out.as_os_str().is_empty() || out.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    Some(out)
}

/// Extracts `archive` into a new folder beside it. `progress` is told bytes
/// done and bytes expected. `origin`, a URL, is written as the Mark of the
/// Web on each file where the system has one.
pub fn extract(
    archive: &Path,
    limits: &Limits,
    cancel: &AtomicBool,
    origin: Option<&str>,
    progress: &dyn Fn(u64, u64),
) -> Result<Extracted, Error> {
    extract_in(archive, None, limits, cancel, origin, progress)
}

/// [`extract`] into a new folder inside `parent`, which must exist; `None`
/// is beside the archive.
pub fn extract_in(
    archive: &Path,
    parent: Option<&Path>,
    limits: &Limits,
    cancel: &AtomicBool,
    origin: Option<&str>,
    progress: &dyn Fn(u64, u64),
) -> Result<Extracted, Error> {
    extract_in_with(archive, parent, None, limits, cancel, origin, progress)
}

/// [`extract_in`] with the archive's `password`, for a ZIP (AES or the older PKWARE cipher)
/// or a 7z (AES, its list of files too) or a RAR 5 (AES, its list of files too) that has one; a
/// tar has none, and an old-format RAR's is not one EDM undoes. With `None` an entry
/// with a password is [`Error::Encrypted`], as [`extract_in`] says; a password that is not
/// the archive's is [`Error::WrongPassword`], found before anything is written. The
/// password is used for this call alone and kept nowhere.
pub fn extract_in_with(
    archive: &Path,
    parent: Option<&Path>,
    password: Option<&str>,
    limits: &Limits,
    cancel: &AtomicBool,
    origin: Option<&str>,
    progress: &dyn Fn(u64, u64),
) -> Result<Extracted, Error> {
    let folder = match parent {
        Some(parent) => destination_in(archive, parent),
        None => destination_for(archive),
    };
    extract_into_with(archive, &folder, password, limits, cancel, origin, progress)
}

/// [`extract_in_with`] on a thread the kernel holds to the archive's folder (to read, so an
/// archive in parts finds its other parts) and the folder it is extracted into (to write): a
/// reader a crafted archive takes over can touch nothing else of the person's files and open no
/// connection (gaps row H9, `crate::sandbox`). Where the kernel cannot hold it, as
/// [`extract_in_with`]; the bool says which. No progress is told.
pub fn extract_in_with_confined(
    archive: &Path,
    parent: Option<&Path>,
    password: Option<&str>,
    limits: &Limits,
    cancel: &AtomicBool,
    origin: Option<&str>,
) -> (Result<Extracted, Error>, bool) {
    let beside = archive
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let into = parent.unwrap_or(beside);
    crate::sandbox::run_confined(
        &crate::sandbox::Allowed {
            read: &[beside],
            write: &[into],
        },
        || {
            extract_in_with(
                archive,
                parent,
                password,
                limits,
                cancel,
                origin,
                &|_, _| {},
            )
        },
    )
}

/// [`extract`] into `folder`, which must not exist yet.
pub fn extract_into(
    archive: &Path,
    folder: &Path,
    limits: &Limits,
    cancel: &AtomicBool,
    origin: Option<&str>,
    progress: &dyn Fn(u64, u64),
) -> Result<Extracted, Error> {
    extract_into_with(archive, folder, None, limits, cancel, origin, progress)
}

/// [`extract_into`] with the archive's `password`, as [`extract_in_with`] has it.
pub fn extract_into_with(
    archive: &Path,
    folder: &Path,
    password: Option<&str>,
    limits: &Limits,
    cancel: &AtomicBool,
    origin: Option<&str>,
    progress: &dyn Fn(u64, u64),
) -> Result<Extracted, Error> {
    // A tar, plain or gzipped, by EDM's own reader under the same rules (gaps row F10).
    if is_tar(&archive.to_string_lossy()) {
        return tar::extract_into(archive, folder, limits, cancel, origin, progress);
    }
    // A 7z, by EDM's own reader and LZMA decoders under the same rules (gaps row F10).
    if is_7z(&archive.to_string_lossy()) {
        let job = Job {
            password,
            limits,
            cancel,
            origin,
            progress,
        };
        return sevenz::extract_into(archive, folder, &job);
    }
    // A RAR, by EDM's own reader and RAR 5 decompressor under the same rules (gaps row F10).
    // A RAR 5's password is undone (gaps row C2d); an old-format RAR's is not.
    if is_rar(&archive.to_string_lossy()) {
        let job = Job {
            password,
            limits,
            cancel,
            origin,
            progress,
        };
        return rar::extract_into(archive, folder, &job);
    }
    let file = File::open(archive)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| Error::Unreadable(e.to_string()))?;
    if zip.len() > limits.max_entries {
        return Err(Error::TooBig("too many entries"));
    }

    // First pass: every entry is judged before anything is written.
    let mut plan: Vec<Planned> = Vec::with_capacity(zip.len());
    let (mut total, mut stored) = (0u64, 0u64);
    let mut seen: HashSet<String> = HashSet::new();
    for i in 0..zip.len() {
        let entry = zip
            .by_index_raw(i)
            .map_err(|e| Error::Unreadable(e.to_string()))?;
        // An entry whose name is not text cannot be placed, so the archive is
        // refused rather than guessed at.
        let raw = entry
            .name()
            .map_err(|e| {
                Error::Unreadable(format!("an entry has a name that cannot be read: {e}"))
            })?
            .to_string();
        let shown = raw.chars().take(120).collect::<String>();
        let Some(path) = safe_path(&raw) else {
            return Err(Error::Escapes(shown));
        };
        // `enclosed_name` is the zip crate's own opinion; both must agree.
        if entry.enclosed_name().is_none() {
            return Err(Error::Escapes(shown));
        }
        // Without a password a locked entry fails the archive, as it always has; with one,
        // its cipher is one EDM undoes or the archive is refused here.
        if entry.encrypted() && password.is_none() {
            return Err(Error::Encrypted(shown));
        }
        let lock = zipcrypt::lock_of(&entry)?;
        if entry.is_symlink() || !plain_mode(entry.unix_mode()) {
            return Err(Error::Special(shown));
        }
        let key = path.to_string_lossy().to_lowercase();
        if !seen.insert(key) {
            return Err(Error::Duplicate(shown));
        }
        let dir = entry.is_dir();
        total = total.saturating_add(entry.size());
        stored = stored.saturating_add(entry.compressed_size());
        if total > limits.max_bytes {
            return Err(Error::TooBig("too many bytes"));
        }
        plan.push(Planned {
            index: i,
            path,
            dir,
            size: entry.size(),
            stored: entry.compressed_size(),
            lock,
        });
    }
    if total > limits.ratio_floor && total / stored.max(1) > limits.max_ratio {
        return Err(Error::TooBig("it compresses far beyond anything real"));
    }

    // A file may not also be the folder of another entry.
    let dirs: HashSet<&Path> = plan
        .iter()
        .filter(|p| p.dir)
        .map(|p| p.path.as_path())
        .collect();
    for p in &plan {
        if !p.dir && dirs.contains(p.path.as_path()) {
            return Err(Error::Duplicate(p.path.display().to_string()));
        }
    }

    // The password proved on one locked file before the folder is made.
    let files = plan.iter().filter(|p| !p.dir);
    zipcrypt::prove(
        &mut zip,
        files.map(|p| {
            (
                p.index,
                p.lock,
                p.stored,
                p.size,
                p.path.display().to_string(),
            )
        }),
        password,
        cancel,
    )?;

    fs::create_dir(folder)?;
    let job = Job {
        password,
        limits,
        cancel,
        origin,
        progress,
    };
    let made = write_all(&mut zip, folder, &plan, total, &job);
    match made {
        Ok(files) => Ok(Extracted {
            folder: folder.to_path_buf(),
            files,
            bytes: total,
        }),
        Err(e) => {
            // The folder is one this call made, so it is this call's to remove.
            let _ = fs::remove_dir_all(folder);
            Err(e)
        }
    }
}

/// One ZIP entry as it will be written.
struct Planned {
    index: usize,
    path: PathBuf,
    dir: bool,
    /// Bytes once unpacked, as the header says, and as stored.
    size: u64,
    stored: u64,
    lock: zipcrypt::Lock,
}

fn write_all(
    zip: &mut zip::ZipArchive<File>,
    folder: &Path,
    plan: &[Planned],
    expected: u64,
    job: &Job,
) -> Result<usize, Error> {
    let (limits, cancel, origin, progress) = (job.limits, job.cancel, job.origin, job.progress);
    let (mut done, mut files) = (0u64, 0usize);
    let mut buf = vec![0u8; 256 * 1024];
    progress(0, expected);
    for p in plan {
        let declared = &p.size;
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let target = folder.join(&p.path);
        if p.dir {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let shown = p.path.display().to_string();
        let mut entry = zipcrypt::open(zip, p.index, p.lock, job.password, &shown)?;
        // `create_new`: never replaces, never follows a link that is there.
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)?;
        let mut wrote = 0u64;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
            let n = entry
                .read(&mut buf)
                .map_err(|e| Error::Unreadable(e.to_string()))?;
            if n == 0 {
                break;
            }
            wrote += n as u64;
            // The header's size is a claim; the bytes are the fact.
            if wrote > *declared || done + wrote > limits.max_bytes {
                return Err(Error::TooBig("an entry is larger than it said"));
            }
            out.write_all(buf.get(..n).unwrap_or_default())?;
            progress(done + wrote, expected);
        }
        out.flush()?;
        drop(out);
        done += wrote;
        files += 1;
        if let Some(url) = origin {
            crate::motw::mark(&target, url, "");
        }
    }
    Ok(files)
}

mod destination;
#[cfg(test)]
mod password_tests;
pub use destination::{destination_for, destination_in};

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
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
}
