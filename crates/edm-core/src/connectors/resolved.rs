// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a connector answered about a link, checked: it says which file is fetched, with what, and
//! what it is called, and it may be wrong or mean ill.

use super::process::Trouble;
use super::rpc::{Bad, Resolved, Target};
use crate::probe::sanitize;

/// The most rows one link may become.
const MOST: usize = 5_000;

/// The one connector that hands over a page as it was read.
pub const READS_PAGES: &str = "edm.video";

/// The one that runs torrents, where none a person added takes them.
pub const RUNS_TORRENTS: &str = "edm.torrent";

/// The one that reads a site's pages and copies them for offline reading.
pub const READS_SITES: &str = "edm.crawl";

/// The `answer` of the connector `id` about `link`, its files' names made safe; refused where EDM
/// should not do as it says.
pub(super) fn checked(id: &str, link: &str, mut answer: Resolved) -> Result<Resolved, Trouble> {
    let refused = |why: &str| Err(Trouble::Rubbish(Bad::Shape(why.into())));
    match &mut answer {
        Resolved::Targets(all) if all.is_empty() => return refused("targets is empty"),
        Resolved::Targets(all) if all.len() > MOST => return refused("more than 5,000 targets"),
        Resolved::Targets(all) => {
            for target in all {
                if let Err(why) = check(link, target) {
                    return refused(why);
                }
            }
        }
        Resolved::Choices(all) if all.is_empty() => return refused("choices is empty"),
        Resolved::Choices(_) => {}
        Resolved::Reading(_) if id == READS_PAGES => {}
        Resolved::Card(card) if id == READS_PAGES => {
            card.thumbnail = card.thumbnail.take().filter(|a| is_fetched(a));
        }
        Resolved::Reading(_) | Resolved::Card(_) => {
            return refused("reading and card are for EDM's own video connector")
        }
    }
    Ok(answer)
}

fn check(link: &str, target: &mut Target) -> Result<(), &'static str> {
    let sound = target.audio_track_url.as_deref();
    if !is_fetched(&target.url) || !sound.is_none_or(is_fetched) {
        return Err("an address that is not http, https or ftp");
    }
    // The connector may only repeat what a page out on the internet named. A magnet link names no
    // server, so its file may well be on a machine at home.
    let inside = |to: &str| is_fetched(link) && crate::redirects::named_inside(link, to);
    if inside(&target.url) || sound.is_some_and(inside) {
        return Err("an address inside your own network, for a link that is not");
    }
    let split = |text: &String| text.contains(['\r', '\n', '\0']);
    if target.headers.0.iter().any(|(k, v)| split(k) || split(v)) {
        return Err("a header with a line break");
    }
    let name = target.filename.take();
    target.filename = name.map(|n| sanitize(&n)).filter(|n| !n.is_empty());
    Ok(())
}

/// Whether EDM fetches `address` for a connector. `file:` above all is not: it would be a way to
/// this computer's own files.
fn is_fetched(address: &str) -> bool {
    url::Url::parse(address)
        .is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "ftp") && u.has_host())
}

#[cfg(test)]
mod tests;
