// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Options' Browser page, and on Windows who opens magnet links and
//! `.torrent` files.

use super::*;
use edm_core::connectors::RUNS_TORRENTS;

/// BitTorrent: the peers' blocklist and sharing a finished torrent.
pub(super) fn bittorrent(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    p.section(t("BitTorrent"));
    let mut all = o.connectors.iter().flatten();
    if all.any(|one| one.found.id == RUNS_TORRENTS && !one.choice.enabled) {
        p.note(t("BitTorrent is switched off on the Connectors page."));
    }
    let blocklist = input(
        o,
        window,
        cx,
        "peer_blocklist",
        "Block the peers listed at this address (optional)",
        360.0,
        true,
        false,
        |o| o.draft.peer_blocklist.clone(),
    );
    p.labelled(
        t("Block the peers listed at this address (optional)"),
        true,
        blocklist,
    );
    p.hint(t("A list in the P2P format, plain or gzipped, on the web or on this computer. One on the web is fetched through the proxy and read again once a day; a torrent stops, saying why, if the list can’t be read."));
    // Off unless turned on: sharing sends from the person's connection.
    let share = o.draft.torrent_share;
    check(
        p,
        cx,
        "torrent-share",
        t("Keep sharing a finished torrent"),
        share,
        true,
        |s| s.torrent_share = !s.torrent_share,
    );
    p.hint(t("Its files stay where they are, and other peers are sent them until it has sent the times its size below, or for the minutes below, whichever comes first. Off, a torrent stops once its files are whole."));
    for (key, words) in [
        ("torrent_share_ratio", "Until it has sent (times its size)"),
        ("torrent_share_minutes", "For at most (minutes)"),
        (
            "torrent_upload_limit",
            "Send at most (KB/s, 0 for no limit)",
        ),
    ] {
        let field = input(
            o,
            window,
            cx,
            key,
            words,
            NUMBER,
            share,
            false,
            move |o| match key {
                "torrent_share_ratio" => o.draft.torrent_share_ratio.to_string(),
                "torrent_share_minutes" => o.draft.torrent_share_minutes.to_string(),
                _ => o.draft.torrent_upload_limit.to_string(),
            },
        );
        p.setting(t(words), share, field);
    }
    // What a torrent tells peers, trackers and the router (contract row B91).
    check(
        p,
        cx,
        "torrent-hide-identity",
        t("Tell peers as little as possible about EDM"),
        o.draft.torrent_hide_identity,
        true,
        |s| s.torrent_hide_identity = !s.torrent_hide_identity,
    );
    p.hint(t("Peers and trackers are given a plain name and a random id, with no version, instead of EDM’s own. A tracker that refuses unknown clients may then refuse the torrent."));
    check(
        p,
        cx,
        "torrent-upnp",
        t("Ask the router to open a port for torrents"),
        !o.draft.torrent_no_upnp,
        true,
        |s| s.torrent_no_upnp = !s.torrent_no_upnp,
    );
    p.hint(t("Lets peers reach EDM through the router, so torrents go faster. Off, EDM still downloads, reaching peers itself. Not used behind a proxy or with no public discovery."));
    // Windows' firewall question alone: no other system asks it.
    if cfg!(windows) {
        p.note(t("The first torrent makes Windows ask whether EDM may use public and private networks. Allowed, other peers can reach EDM and torrents go faster; refused, EDM still downloads, reaching peers itself. Change it later in Windows Security, Firewall, Allow an app through firewall."));
    }
}
