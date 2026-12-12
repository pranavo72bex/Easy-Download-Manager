// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What EDM does with a finished file, apart from the system's own openers
//! (those are `Platform`'s): a ZIP extracted off the presentation's thread.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// What the hashing of a finished file has found, by algorithm name: `None`
/// while it works, then the digest or why there is none.
pub type Sums = Arc<Mutex<std::collections::HashMap<&'static str, Option<Result<String, String>>>>>;

/// Starts hashing the finished file at `path` with `algorithm` in the
/// background, unless that is already under way or done: a large file takes
/// a while, and the presentation must not.
pub fn hash_later(
    backend: &crate::app::backend::Backend,
    sums: &Sums,
    path: &str,
    algorithm: edm_core::Algorithm,
) {
    let name = algorithm.name();
    {
        let mut held = edm_core::lock(sums);
        if held.contains_key(name) {
            return;
        }
        held.insert(name, None);
    }
    let (sums, path) = (Arc::clone(sums), PathBuf::from(path));
    backend.runtime.spawn(async move {
        let found = edm_core::digest(&path, algorithm)
            .await
            .map_err(|e| e.to_string());
        edm_core::lock(&sums).insert(name, Some(found));
    });
}

/// What has been found for `algorithm`: still working (`None`), the digest,
/// or why not.
pub fn sum_of(sums: &Sums, algorithm: edm_core::Algorithm) -> Option<Result<String, String>> {
    edm_core::lock(sums)
        .get(algorithm.name())
        .cloned()
        .flatten()
}

/// Extracts the finished archive (ZIP, tar, 7z or RAR) at `path` (fetched from `url`, which it is
/// checked against) into a new folder beside it, or inside `into`, on a
/// thread of its own, once a turn at the computer's heavy work is free
/// (`edm_core::heavy`); nothing in it is opened or run. `done` is given what
/// was extracted, or why not, when it is over. Err if the thread could not
/// be started (then `done` is never called).
pub fn extract_later(
    path: PathBuf,
    url: String,
    into: Option<PathBuf>,
    done: impl FnOnce(Result<edm_core::extract::Extracted, String>) + Send + 'static,
) -> Result<(), crate::Error> {
    extract_later_with(path, url, into, None, move |answer| {
        done(answer.map_err(|e| e.to_string()))
    })
}

/// [`extract_later`] with the archive's `password` (gaps row F10): a ZIP's AES or older
/// cipher, a 7z's AES. `done` is given EDM's own error, so that a window can tell an archive
/// that wants a password (`Error::Encrypted`, as `None` gives for one) from a password that
/// is not its own (`Error::WrongPassword`), and ask again. The password goes with the
/// extracting thread and is dropped with it, kept nowhere.
pub fn extract_later_with(
    path: PathBuf,
    url: String,
    into: Option<PathBuf>,
    password: Option<String>,
    done: impl FnOnce(Result<edm_core::extract::Extracted, edm_core::extract::Error>) + Send + 'static,
) -> Result<(), crate::Error> {
    std::thread::Builder::new()
        .name("edm-extract".into())
        .spawn(move || {
            // A turn at the computer's heavy work, as digests and joins take one, so ten ZIPs
            // extracted at once do not take every core.
            let _turn = edm_core::heavy::turn();
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let origin = (!url.is_empty()).then_some(url.as_str());
            let limits = edm_core::extract::Limits::default();
            // On a thread the kernel holds to the archive's folder and the one it goes into
            // (gaps row H9); `done` below runs as before.
            let (answer, _) = edm_core::extract::extract_in_with_confined(
                &path,
                into.as_deref(),
                password.as_deref(),
                &limits,
                &cancel,
                origin,
            );
            done(answer);
        })
        .map(|_| ())
        .map_err(|e| crate::Error::from(e.to_string()))
}

/// [`extract_later_with`] for an archive whose password is not known: first with none, then,
/// where it has one, with each of `passwords` in turn until one opens it (gaps row C2). `done`
/// is given the answer and the password that opened it, if one did; an archive none of them
/// opens is the last answer, a password's (`Error::WrongPassword`) or none's (`Encrypted`).
pub fn extract_later_trying(
    path: PathBuf,
    url: String,
    into: Option<PathBuf>,
    passwords: Vec<String>,
    done: impl FnOnce(Result<edm_core::extract::Extracted, edm_core::extract::Error>, Option<String>)
        + Send
        + 'static,
) -> Result<(), crate::Error> {
    std::thread::Builder::new()
        .name("edm-extract".into())
        .spawn(move || {
            let _turn = edm_core::heavy::turn();
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let origin = (!url.is_empty()).then_some(url.as_str());
            let limits = edm_core::extract::Limits::default();
            let attempt = |password: Option<&str>| {
                edm_core::extract::extract_in_with_confined(
                    &path,
                    into.as_deref(),
                    password,
                    &limits,
                    &cancel,
                    origin,
                )
                .0
            };
            let mut answer = attempt(None);
            for password in &passwords {
                if !matches!(
                    answer,
                    Err(edm_core::extract::Error::Encrypted(_)
                        | edm_core::extract::Error::WrongPassword(_))
                ) {
                    break;
                }
                answer = attempt(Some(password));
                if answer.is_ok() {
                    done(answer, Some(password.clone()));
                    return;
                }
            }
            done(answer, None);
        })
        .map(|_| ())
        .map_err(|e| crate::Error::from(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_a_zip_is_said_and_nothing_is_made() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("not.zip");
        std::fs::write(&path, b"not a zip").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        extract_later(path, String::new(), None, move |answer| {
            tx.send(answer).unwrap();
        })
        .unwrap();
        let answer = rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
        assert!(answer.is_err(), "{answer:?}");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_zip_with_a_password_says_which_answer_it_wants() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("locked.zip");
        let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../edm-core/tests/fixtures/archives/zip/aes256.zip");
        std::fs::copy(fixtures, &path).unwrap();
        let ask = |password: Option<&str>| {
            let (tx, rx) = std::sync::mpsc::channel();
            let pw = password.map(str::to_string);
            extract_later_with(path.clone(), String::new(), None, pw, move |answer| {
                tx.send(answer).unwrap();
            })
            .unwrap();
            rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap()
        };
        use edm_core::extract::Error;
        assert!(matches!(ask(None), Err(Error::Encrypted(_))));
        assert!(matches!(ask(Some("no")), Err(Error::WrongPassword(_))));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        let done = ask(Some("dm secret")).unwrap();
        let hello = std::fs::read(done.folder.join("docs/a.txt")).unwrap();
        assert_eq!(hello, b"hello, zip\n");
    }

    /// An archive with a password is opened by the one of those kept that is its own, tried in
    /// turn after none, and which one is said (gaps row C2); one none opens stays packed.
    #[test]
    fn a_zip_with_a_password_is_opened_by_the_one_kept_that_fits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("locked.zip");
        let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../edm-core/tests/fixtures/archives/zip/aes256.zip");
        std::fs::copy(fixtures, &path).unwrap();
        let tried = |passwords: &[&str]| {
            let (tx, rx) = std::sync::mpsc::channel();
            let kept = passwords.iter().map(|p| p.to_string()).collect();
            extract_later_trying(
                path.clone(),
                String::new(),
                None,
                kept,
                move |answer, used| {
                    tx.send((answer, used)).unwrap();
                },
            )
            .unwrap();
            rx.recv_timeout(std::time::Duration::from_secs(60)).unwrap()
        };
        let (answer, used) = tried(&["no", "nor this"]);
        assert!(answer.is_err() && used.is_none());
        assert_eq!(
            std::fs::read_dir(dir.path()).unwrap().count(),
            1,
            "nothing made"
        );
        let (answer, used) = tried(&["no", "dm secret", "after it"]);
        assert_eq!(used.as_deref(), Some("dm secret"));
        let done = answer.unwrap();
        assert_eq!(
            std::fs::read(done.folder.join("docs/a.txt")).unwrap(),
            b"hello, zip\n"
        );
    }
}
