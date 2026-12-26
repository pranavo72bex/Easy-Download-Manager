// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The settings of the BitTorrent connector: under it on the Connectors page, and on a phone,
//! which has no such page, on Advanced. On Windows also who opens magnet links and `.torrent`
//! files.

use super::*;

/// BitTorrent: the peers' blocklist and sharing a finished torrent.
pub(super) fn bittorrent(
    o: &mut Options,
    p: &mut Page,
    window: &mut Window,
    cx: &mut Context<Options>,
) {
    // Who opens them, Windows keeps.
    #[cfg(windows)]
    handlers(o, p, cx);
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

/// Who opens magnet links and `.torrent` files on this computer (Windows),
/// each with a button that makes it EDM where
/// it is not, and one that gives it back to the program that had it. Read
/// beside the window as the page opens, and again after a change.
#[cfg(windows)]
fn handlers(o: &mut Options, p: &mut Page, cx: &mut Context<Options>) {
    use edm_shell::register::{self, Owner};
    let screen = p.screen.clone();
    if o.handlers.is_none() && !o.handlers_asked {
        o.handlers_asked = true;
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async {
                    (
                        register::magnet_owner(register::run_reg),
                        register::torrent_owner(register::run_reg),
                    )
                })
                .await;
            let _ = this.update(cx, |o, cx| {
                o.handlers = Some(found);
                cx.notify();
            });
        })
        .detach();
    }
    let home = edm_shell::settings::home();
    for magnet in [true, false] {
        let owner = o.handlers.map(|(m, t)| if magnet { m } else { t });
        let backup = if magnet {
            register::magnet_backup(&home)
        } else {
            register::torrent_backup(&home)
        };
        let said = match owner {
            None => t("Looking…"),
            Some(Owner::Dm) => "EDM",
            Some(Owner::Other) => t("another program"),
            Some(Owner::Nobody) => t("nothing yet"),
            Some(Owner::WindowsChoice) => t("the app chosen in Windows’ Default apps"),
        };
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(native::LABEL_GAP))
            .child(screen.label(if magnet {
                t("Magnet links open with:")
            } else {
                t(".torrent files open with:")
            }))
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(screen.label(said)),
            );
        if matches!(owner, Some(Owner::Other | Owner::Nobody)) {
            let take = if magnet {
                t("Use EDM for magnet links")
            } else {
                t("Use EDM for .torrent files")
            };
            let backup = backup.clone();
            row = row.child(
                button(p, ("take-handler", usize::from(magnet)), take).on_click(cx.listener(
                    move |o, _, _, cx| {
                        let done =
                            std::env::current_exe()
                                .map_err(|e| e.to_string())
                                .and_then(|exe| {
                                    if magnet {
                                        register::take_magnet_windows(
                                            &exe,
                                            &backup,
                                            register::run_reg,
                                        )
                                    } else {
                                        register::take_torrent_windows(
                                            &exe,
                                            &backup,
                                            register::run_reg,
                                        )
                                    }
                                });
                        o.handlers_changed(done, cx);
                    },
                )),
            );
        }
        if owner == Some(Owner::Dm) && backup.is_file() {
            let give = if magnet {
                t("Give magnet links back")
            } else {
                t("Give .torrent files back")
            };
            row = row.child(
                button(p, ("give-handler", usize::from(magnet)), give).on_click(cx.listener(
                    move |o, _, _, cx| {
                        let done = if magnet {
                            register::give_back_magnet_windows(&backup, register::run_reg)
                        } else {
                            register::give_back_torrent_windows(&backup, register::run_reg)
                        };
                        o.handlers_changed(done, cx);
                    },
                )),
            );
        }
        p.add(row);
    }
    p.note(t("EDM keeps what another program had, and can give it back. Where Windows’ Default apps has a choice, that choice decides: change it in Settings, Apps, Default apps."));
    // Windows' own chooser at a first magnet click is its question, not EDM's.
    p.note(t("The first magnet link you click may make Windows ask which app opens it: choose EDM there. EDM can’t answer for you."));
}
