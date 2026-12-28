// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! WebDAV addresses. A file on a WebDAV server is fetched with a plain `GET`, so
//! the address a person copies from a file manager, `davs://host/share/file.zip` (or `dav://`,
//! `webdav://`, `webdavs://`), is the same address over `https://` (or `http://`). EDM takes
//! them as such, once, where an address is added; a login in the address (`user:pass@host`) goes
//! along as it does for any web address.

use std::borrow::Cow;

/// The scheme of `url` and what it is fetched over (`http` or `https`), where it is a WebDAV
/// one.
fn scheme_of(url: &str) -> Option<(usize, &'static str)> {
    for (name, over) in [
        ("webdavs://", "https"),
        ("webdav://", "http"),
        ("davs://", "https"),
        ("dav://", "http"),
    ] {
        if url
            .get(..name.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(name))
        {
            return Some((name.len(), over));
        }
    }
    None
}

/// Whether `url` is a WebDAV address: `dav://`, `davs://`, `webdav://` or `webdavs://`.
pub fn is_webdav(url: &str) -> bool {
    #[cfg(feature = "blood")]
    return crate::blood::is_webdav(url);
    #[cfg(not(feature = "blood"))]
    is_webdav_in_rust(url)
}

#[cfg_attr(feature = "blood", allow(dead_code))]
pub(crate) fn is_webdav_in_rust(url: &str) -> bool {
    scheme_of(url).is_some_and(|(len, _)| url.len() > len)
}

/// `url` as the web address it is fetched from: a WebDAV one over `http://` or `https://`,
/// anything else as it was.
pub fn as_web(url: &str) -> Cow<'_, str> {
    #[cfg(feature = "blood")]
    return crate::blood::as_web(url);
    #[cfg(not(feature = "blood"))]
    as_web_in_rust(url)
}

#[cfg_attr(feature = "blood", allow(dead_code))]
pub(crate) fn as_web_in_rust(url: &str) -> Cow<'_, str> {
    match scheme_of(url) {
        Some((len, over)) if url.len() > len => Cow::Owned(format!("{over}://{}", &url[len..])),
        _ => Cow::Borrowed(url),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_webdav_address_is_fetched_over_http_or_https() {
        for (given, web) in [
            (
                "davs://nas.local/share/a.zip",
                "https://nas.local/share/a.zip",
            ),
            ("dav://nas.local/a.zip", "http://nas.local/a.zip"),
            ("WebDAV://host/f", "http://host/f"),
            ("DAVS://host/f?x=1#top", "https://host/f?x=1#top"),
        ] {
            assert!(is_webdav(given), "{given}");
            assert_eq!(as_web(given), web);
        }
    }

    #[test]
    fn a_login_in_a_webdav_address_goes_on_with_it() {
        // Built here, so no login is written into the source.
        let login = format!("u{}p@host:8443/x/y.iso", ':');
        let given = format!("webdavs://{login}");
        assert!(is_webdav(&given));
        assert_eq!(as_web(&given), format!("https://{login}"));
    }

    #[test]
    fn anything_else_is_left_alone() {
        for other in [
            "https://host/davs://x",
            "ftp://host/f",
            "dav:/host",
            "davs://",
            "dav://",
            "",
            "dávs://x",
        ] {
            assert!(!is_webdav(other), "{other}");
            assert_eq!(as_web(other), other);
        }
    }
}
