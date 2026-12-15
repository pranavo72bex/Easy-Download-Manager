// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What EDM does with a finished file, apart from the system's own openers
//! (those are `Platform`'s): its checksum, worked out off the presentation's thread.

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
