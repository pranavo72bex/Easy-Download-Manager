// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A shared torrent's files put in the phone's Download folder once its sharing ends (gaps row
//! N9). While a finished torrent is shared its files stay in EDM's own folder, where its session
//! reads them (`queue/runner/finish.rs`); when the sharing ends by itself (the ratio reached or
//! the time up) nothing reads them any more, so they go where the phone's other apps see them,
//! as an unshared torrent's did from the start, and the row is pointed at them
//! ([`take_moved`], read by the queue). A sharing stopped because the row was removed or its
//! files deleted publishes nothing.

use std::path::PathBuf;
use std::sync::Mutex;

/// Where each torrent's files went, as (from, to): the row naming `from` is told.
static MOVED: Mutex<Vec<(PathBuf, PathBuf)>> = Mutex::new(Vec::new());

/// How many moves wait to be read: a queue that is not read (none open) does not grow it
/// without end.
#[cfg(any(target_os = "android", test))]
const MOST: usize = 256;

/// The sharing of the torrent at `path` over: no longer listed as shared where its token was
/// cancelled (by the end of the sharing, or by Remove).
pub(super) fn leave(path: &std::path::Path) {
    let mut all = super::shared();
    if all.get(path).is_some_and(|(_, t)| t.is_cancelled()) {
        all.remove(path);
    }
}

/// The moves made since the last call, as (from, to), taken.
pub(crate) fn take_moved() -> Vec<(PathBuf, PathBuf)> {
    std::mem::take(&mut *crate::lock(&MOVED))
}

/// Keeps a move for the queue to read.
#[cfg(any(target_os = "android", test))]
fn record(from: PathBuf, to: PathBuf) {
    let mut moved = crate::lock(&MOVED);
    if moved.len() >= MOST {
        moved.remove(0);
    }
    moved.push((from, to));
}

/// The finished torrent at `path` (one file, or a folder of them) handed to `publisher`, file
/// by file: a move is kept for the queue, and the reason is answered where a file could not be
/// published (those stay, whole, where they were). Blocking: a large file is a long copy.
#[cfg(any(target_os = "android", test))]
pub(super) fn publish(
    path: &std::path::Path,
    publisher: &(dyn Fn(&std::path::Path) -> Result<Option<PathBuf>, String>
          + Send
          + Sync
          + 'static),
) -> Option<String> {
    let (now, why) = if path.is_file() {
        crate::folders::published(path, publisher)
    } else if path.is_dir() {
        crate::folders::published_folder(path, publisher)
    } else {
        return None;
    };
    if now != path {
        record(path.to_path_buf(), now);
    }
    why
}

/// The files of a torrent whose sharing is over handed to the app's publisher, off the
/// runtime's threads (a large torrent is a long copy); what could not be published stays, and
/// the person is told why.
#[cfg(target_os = "android")]
pub(super) async fn after_sharing(path: PathBuf, ran_its_course: bool) {
    if ran_its_course {
        on_phone(path).await;
    }
}

/// A desktop hands in no publisher: its files are where the person put them.
#[cfg(not(target_os = "android"))]
#[allow(clippy::unused_async)]
pub(super) async fn after_sharing(_path: PathBuf, _ran_its_course: bool) {}

/// [`after_sharing`] where there is a publisher to ask.
#[cfg(target_os = "android")]
async fn on_phone(path: PathBuf) {
    let Some(publisher) = crate::folders::publisher() else {
        return;
    };
    let why = tokio::task::spawn_blocking(move || publish(&path, &*publisher))
        .await
        .ok()
        .flatten();
    if let Some(why) = why {
        crate::note!(warn, "{why}");
    }
}

#[cfg(test)]
mod tests;
