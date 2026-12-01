// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Whether each of a list of links is live, asked as a download would ask (gaps row C4a).

use futures_util::stream::{self, StreamExt};

/// What a link's server said of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Health {
    /// It answers: the file's name and size, where the server says.
    Online {
        /// What the server calls the file, or the address's last part.
        name: String,
        /// Its size in bytes, where the server says.
        size: Option<u64>,
    },
    /// Gone (404, 410), or the host is not found or does not answer.
    Offline,
    /// It wants a sign-in first (401, 403).
    NeedsSignIn,
    /// The server is too busy now (429, 503); worth asking again later.
    Busy,
}

/// Asks each of `links` with [`edm_core::probe`], `at_once` at a time (at least one), and
/// gives each one's [`Health`] in the order given.
pub async fn check_links(
    client: &edm_core::reqwest::Client,
    links: &[String],
    at_once: usize,
) -> Vec<Health> {
    // Each its own client handle and address: a closure lending them left the future not `Send`
    // for `check_later`'s spawn ("FnOnce is not general enough").
    stream::iter(links.iter().cloned())
        .map(|link| {
            let client = client.clone();
            async move { health(edm_core::probe(&client, &link, None, None).await) }
        })
        .buffered(at_once.max(1))
        .collect()
        .await
}

fn health(probed: Result<edm_core::Probe, edm_core::Error>) -> Health {
    match probed {
        Ok(p) => Health::Online {
            name: p.filename,
            size: p.size,
        },
        Err(edm_core::Error::Refused {
            status: 401 | 403, ..
        }) => Health::NeedsSignIn,
        Err(edm_core::Error::Refused {
            status: 429 | 503, ..
        }) => Health::Busy,
        // shortcut: any other refusal or failure (404, 410, a host not found, a timeout) is
        // Offline; split out a "could not tell" if the Grabber needs one.
        Err(_) => Health::Offline,
    }
}
