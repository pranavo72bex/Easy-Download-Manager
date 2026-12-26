// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use crate::manifest::{Manifest, Matchers};

/// One connector on this computer, as a link finds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Connector {
    /// What it says of itself.
    pub manifest: Manifest,
    /// Whether it is switched on.
    pub enabled: bool,
    /// Its place in the person's own order, from 0; those come before every other.
    pub place: Option<u16>,
}

/// The connector `url` goes to; none, and EDM fetches the link itself.
pub fn route_url<'a>(url: &str, all: &'a [Connector]) -> Option<&'a Connector> {
    let mut sorted: Vec<&Connector> = all.iter().collect();
    sorted.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    let candidates: Vec<Candidate> = sorted
        .iter()
        .map(|c| Candidate {
            matches: matches(url, &c.manifest.matchers),
            enabled: c.enabled,
            // The highest numbers are kept for the person's order, whatever a manifest asks for.
            priority: match c.place {
                Some(place) => i32::MAX - i32::from(place),
                None => c
                    .manifest
                    .matchers
                    .priority
                    .min(i32::MAX - i32::from(u16::MAX) - 1),
            },
        })
        .collect();
    pick(&candidates).and_then(|at| sorted.get(at).copied())
}

/// Whether `url`'s scheme, its path's ending or its site is one of `wanted`, whatever their case.
pub fn matches(url: &str, wanted: &Matchers) -> bool {
    let is = |list: &[String], found: &str| {
        !found.is_empty() && list.iter().any(|one| one.eq_ignore_ascii_case(found))
    };
    // One letter before the `:` is a Windows drive, not a scheme.
    let (scheme, rest) = match url.split_once(':') {
        Some((scheme, rest)) if scheme.len() > 1 && !scheme.contains(['/', '\\', '?', '#']) => {
            (scheme, rest)
        }
        _ => ("", url),
    };
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    // A browser reads `\` as `/`, so `https://a.com\@b.com` is a.com's here too.
    let (host, path) = match rest.strip_prefix("//") {
        Some(rest) => {
            let end = rest.find(['/', '\\']).unwrap_or(rest.len());
            (host_of(&rest[..end]), &rest[end..])
        }
        None => ("", rest),
    };
    let file = path.rsplit(['/', '\\']).next().unwrap_or_default();
    let extension = file.rsplit_once('.').map_or("", |(_, ending)| ending);
    is(&wanted.schemes, scheme)
        || is(&wanted.extensions, extension)
        || wanted.domains.iter().any(|domain| is_under(host, domain))
}

/// The site in `name:password@site:port`.
fn host_of(authority: &str) -> &str {
    let host = authority.rsplit('@').next().unwrap_or_default();
    host.split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
}

/// Whether `host` is `domain` or a part of it, as `www.example.com` is of `example.com`.
fn is_under(host: &str, domain: &str) -> bool {
    let (host, domain) = (host.to_ascii_lowercase(), domain.to_ascii_lowercase());
    !domain.is_empty()
        && host
            .strip_suffix(&domain)
            .is_some_and(|before| before.is_empty() || before.ends_with('.'))
}

/// One connector as routing sees it. The caller lists them sorted by ID, so a lower place is an
/// earlier ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub struct Candidate {
    /// Whether its manifest takes the link.
    pub matches: bool,
    /// Whether it is switched on.
    pub enabled: bool,
    /// The highest wins.
    pub priority: i32,
}

/// The place of the connector a link goes to: of those enabled that match, the highest priority,
/// then the earliest ID.
pub fn pick(all: &[Candidate]) -> Option<usize> {
    let mut best: Option<(usize, i32)> = None;
    for (at, c) in all.iter().enumerate() {
        if c.matches && c.enabled && best.is_none_or(|(_, top)| c.priority > top) {
            best = Some((at, c.priority));
        }
    }
    best.map(|(at, _)| at)
}

#[cfg(kani)]
fn is_right_pick(all: &[Candidate], got: Option<usize>) -> bool {
    let mut at = 0;
    while at < all.len() {
        let c = all[at];
        if c.matches && c.enabled {
            let Some(won) = got else { return false };
            if won >= all.len() || c.priority > all[won].priority {
                return false;
            }
            if c.priority == all[won].priority && at < won {
                return false;
            }
        }
        at += 1;
    }
    got.is_none_or(|won| won < all.len() && all[won].matches && all[won].enabled)
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(6)]
    fn verify_pick() {
        let all: [Candidate; 4] = kani::any();
        let some = kani::slice::any_slice_of_array(&all);
        let got = pick(some);
        assert!(is_right_pick(some, got));
        kani::cover!(got.is_none() && some.len() == 4, "none of four");
        kani::cover!(got == Some(3), "the last wins");
        kani::cover!(
            some.len() > 1
                && got == Some(0)
                && some[1].enabled
                && some[1].matches
                && some[0].priority == some[1].priority,
            "a tie goes to the earlier ID"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(priority: i32) -> Candidate {
        Candidate {
            matches: true,
            enabled: true,
            priority,
        }
    }

    #[test]
    fn a_tie_goes_to_the_earlier_id() {
        assert_eq!(pick(&[at(50), at(100), at(100)]), Some(1));
    }

    #[test]
    fn one_that_is_off_or_does_not_match_is_passed_over() {
        let off = Candidate {
            enabled: false,
            ..at(100)
        };
        let other = Candidate {
            matches: false,
            ..at(100)
        };
        assert_eq!(pick(&[off, other, at(1)]), Some(2));
        assert_eq!(pick(&[off, other]), None);
        assert_eq!(pick(&[]), None);
    }
    fn connector(id: &str, matchers: &str) -> Connector {
        let text = format!(r#"{{"name": "a", "entrypoint": "a.py", "matchers": {matchers}}}"#);
        Connector {
            manifest: crate::manifest::validate_manifest(&text, id).unwrap(),
            enabled: true,
            place: None,
        }
    }

    #[test]
    fn a_link_goes_where_it_should() {
        let mut off = connector("my.off", r#"{"domains": ["off.example"]}"#);
        off.enabled = false;
        let all = [
            connector("my.site", r#"{"domains": ["Example.com"]}"#),
            off,
            connector(
                "edm.torrent",
                r#"{"schemes": ["magnet"], "extensions": ["torrent"], "priority": 100}"#,
            ),
        ];
        let table = [
            ("magnet:?xt=urn:btih:abc", Some("edm.torrent")),
            ("MAGNET:?xt=urn:btih:abc", Some("edm.torrent")),
            ("https://a.org/x.torrent?x=1", Some("edm.torrent")),
            ("https://a.org/x.TORRENT#y", Some("edm.torrent")),
            ("https://example.com/x.torrent", Some("edm.torrent")),
            (r"C:\Downloads\x.torrent", Some("edm.torrent")),
            ("https://a.org/x?name=y.torrent", None),
            ("https://a.torrent", None),
            ("https://example.com", Some("my.site")),
            ("https://www.EXAMPLE.com:8080/x", Some("my.site")),
            ("https://example.com./x", Some("my.site")),
            ("https://badexample.com/x", None),
            ("https://example.com.evil.org/x", None),
            ("https://example.com@evil.org/x", None),
            (r"https://evil.org\@example.com/x", None),
            ("https://evil.org/https://example.com/x", None),
            ("https://off.example/x", None),
            ("", None),
        ];
        for (url, goes) in table {
            let got = route_url(url, &all).map(|c| c.manifest.id.as_str());
            assert_eq!(got, goes, "{url}");
        }
    }

    #[test]
    fn a_persons_order_comes_before_priority() {
        let top = format!(r#"{{"schemes": ["magnet"], "priority": {}}}"#, i32::MAX);
        let mut all = [
            connector("my.first", &top),
            connector("my.second", r#"{"schemes": ["magnet"]}"#),
        ];
        let id = |all: &[Connector]| route_url("magnet:?x", all).map(|c| c.manifest.id.clone());
        assert_eq!(id(&all).as_deref(), Some("my.first"));
        all[1].place = Some(u16::MAX);
        assert_eq!(id(&all).as_deref(), Some("my.second"));
    }
}
