// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

/// What kind of address a string is is asked in several places, each with its own list of
/// schemes. This table records what each says today for every scheme, so a change to one list is
/// seen against the others (gaps row Z19): one row per scheme, one column per asker. A cell that
/// differs from its neighbours is one to look at, not a mistake the test hides. `ftps://` and the
/// WebDAV schemes were taken by the command line and the engine but not by Add URL, the clipboard
/// or pasted text, until the maintainer's word of 2026-12-06 put them in `links::SCHEMES`.
#[test]
fn every_asker_says_what_it_says_about_every_scheme() {
    // scheme, the clipboard and pasted text (`links::looks_downloadable`), the command line
    // (`args::is_link`), `ftp::is_ftp`, `webdav::is_webdav`, `live::is_live`, and whether
    // `shell::unusable` checks the scheme's addresses at all (it refuses an empty site).
    let table: [(&str, [bool; 6]); 19] = [
        ("http", [true, true, false, false, false, true]),
        ("https", [true, true, false, false, false, true]),
        ("ftp", [true, true, true, false, false, true]),
        ("ftps", [true, true, true, false, false, true]),
        ("dav", [true, true, false, true, false, true]),
        ("davs", [true, true, false, true, false, true]),
        ("webdav", [true, true, false, true, false, true]),
        ("webdavs", [true, true, false, true, false, true]),
        ("rtmp", [true, false, false, false, true, false]),
        ("rtmps", [true, false, false, false, true, false]),
        ("rtmpe", [true, false, false, false, true, false]),
        ("rtmpt", [true, false, false, false, true, false]),
        ("rtsp", [true, false, false, false, true, false]),
        ("rtsps", [true, false, false, false, true, false]),
        ("mms", [true, false, false, false, true, false]),
        ("mmsh", [true, false, false, false, true, false]),
        ("mmst", [true, false, false, false, true, false]),
        ("sftp", [false, false, false, false, false, false]),
        ("file", [false, false, false, false, false, false]),
    ];
    for (scheme, expected) in table {
        let address = format!("{scheme}://example.com/a.bin");
        let got = [
            crate::app::links::looks_downloadable(&address).is_some(),
            is_link(&address),
            edm_core::ftp::is_ftp(&address),
            edm_core::webdav::is_webdav(&address),
            edm_core::live::is_live(&address),
            unusable(&format!("{scheme}://")).is_some(),
        ];
        assert_eq!(got, expected, "{scheme}");
    }
    // A magnet is a link to the first two askers and a torrent to the engine, with or without
    // the `?` the watcher wants after its colon.
    let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
    assert!(crate::app::links::looks_downloadable(magnet).is_some() && is_link(magnet));
    assert!(edm_core::is_torrent(magnet) && unusable(magnet).is_none());
    assert!(crate::app::links::looks_downloadable("magnet:xt=urn:btih:x").is_none());
    assert!(unusable("magnet:?dn=no-hash").is_some());
}
