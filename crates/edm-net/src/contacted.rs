// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Which hosts EDM's web requests went to this run, so a person can see for themselves that it
//! asked nobody but the sites they downloaded from (gaps row H25). In memory only, nothing
//! written, no address or path kept: the host and how many times alone. Torrent peers and
//! trackers are not web requests and are not listed here.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// How many different hosts are kept; a run that asks more forgets the longest unused.
const MOST: usize = 500;

/// One host: how many requests, and when the first and the last were made (Unix seconds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contact {
    /// The host name or address.
    pub host: String,
    /// How many requests were sent to it.
    pub requests: u64,
    /// When the first was sent.
    pub first: u64,
    /// When the last was sent.
    pub last: u64,
}

static HOSTS: Mutex<Option<HashMap<String, Contact>>> = Mutex::new(None);

/// Notes one request to `host`.
pub fn note(host: &str) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut guard = crate::lock(&HOSTS);
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() >= MOST && !map.contains_key(host) {
        if let Some(oldest) = map.values().min_by_key(|c| c.last).map(|c| c.host.clone()) {
            map.remove(&oldest);
        }
    }
    let host = host.to_ascii_lowercase();
    let entry = map.entry(host.clone()).or_insert(Contact {
        host,
        requests: 0,
        first: now,
        last: now,
    });
    entry.requests += 1;
    entry.last = now;
}

/// The hosts asked so far, the most recently asked first.
pub fn recent() -> Vec<Contact> {
    let guard = crate::lock(&HOSTS);
    let mut all: Vec<Contact> = guard
        .as_ref()
        .map(|map| map.values().cloned().collect())
        .unwrap_or_default();
    all.sort_by(|a, b| b.last.cmp(&a.last).then_with(|| a.host.cmp(&b.host)));
    all
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_host_is_counted_by_name_and_no_path_is_kept() {
        super::note("Mirror.Example.test");
        super::note("mirror.example.test");
        let found = super::recent()
            .into_iter()
            .find(|c| c.host == "mirror.example.test")
            .expect("the host was not noted");
        assert!(found.requests >= 2);
        assert!(found.last >= found.first);
    }
}
