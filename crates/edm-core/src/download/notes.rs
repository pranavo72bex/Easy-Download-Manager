// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Every note a download may put on its row ([`super::Update::Note`]), each by its name, so a
//! place that sends or reads one names the sentence it means rather than a place in [`NOTES`].

/// Higher qualities passed over as copy-protected (gaps row Y19).
pub const PROTECTED_ABOVE: &str =
    "higher qualities are copy-protected, so the best one that is not was taken";

/// Pieces of a live stream the playlist moved past before EDM fetched them, `{}` how many (gaps
/// row Y23).
pub const LIVE_PIECES_GONE: &str =
    "{} pieces of the live stream were gone before EDM could fetch them";

/// The note of a file checked against a checksum file found beside it (gaps row F5).
pub const CHECKED_BESIDE: &str = "checked against the checksum file published beside it";

/// [`CHECKED_BESIDE`] where the file and its checksum file came over plain `http://`: whoever is
/// on the way could have changed both (gaps row H6).
pub const CHECKED_BESIDE_PLAIN: &str =
    "checked against the checksum file beside it, fetched without encryption, so it could have been changed on the way";

/// An `http://` address to a host on the internet: not this computer's own, a private
/// network's or a one-word name, where nobody is on the way (gaps row H6).
pub fn is_plain_internet(url: &str) -> bool {
    let url = url.trim();
    let Some(rest) = url
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("http://"))
        .map(|_| &url[7..])
    else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("");
    let host = match host.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let near = match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Ok(std::net::IpAddr::V6(ip)) => ip.is_loopback(),
        Err(_) => {
            !host.contains('.')
                || ["localhost", "local", "lan", "internal", "home.arpa"]
                    .iter()
                    .any(|tld| host == *tld || host.ends_with(&format!(".{tld}")))
        }
    };
    !host.is_empty() && !near
}

/// The note of a file checked against a checksum file beside it, fetched from `url`.
pub fn checked_beside_note(url: &str) -> &'static str {
    if is_plain_internet(url) {
        CHECKED_BESIDE_PLAIN
    } else {
        CHECKED_BESIDE
    }
}

/// Parts of a stream in another format (an advert) left out, `{}` how many (gaps row Y18).
pub const PARTS_LEFT_OUT: &str =
    "{} parts of the stream in another format, such as an advert, were left out";

/// "Unpack when done" unpacked the archive and kept it (gaps row W14).
pub const UNPACKED: &str = "unpacked into a folder of its name";

/// "Unpack when done" unpacked the archive and sent it to the Trash (gaps row W14).
pub const UNPACKED_AND_TRASHED: &str =
    "unpacked into a folder of its name, and the archive sent to the Trash";

/// "Unpack when done" unpacked the archive, which could not be sent to the Trash (gaps row W14).
pub const UNPACKED_NOT_TRASHED: &str =
    "unpacked into a folder of its name, but the archive couldn’t be sent to the Trash";

/// "Unpack when done" left an archive with a password packed (gaps row W14).
pub const NOT_UNPACKED_PASSWORD: &str = "not unpacked: the archive has a password";

/// "Unpack when done" left the archive packed for another reason (gaps row W14).
pub const NOT_UNPACKED_REFUSED: &str = "not unpacked: Extract here on its menu says why";

/// A premiere waited for starts in `{}` hours, two or more (gaps row Y5).
pub const PREMIERE_IN_HOURS: &str = "the premiere starts in {} hours";

/// A premiere waited for starts in `{}` minutes, two or more (gaps row Y5).
pub const PREMIERE_IN_MINUTES: &str = "the premiere starts in {} minutes";

/// A premiere waited for starts in under two minutes (gaps row Y5).
pub const PREMIERE_IN_A_MOMENT: &str = "the premiere starts in a moment";

/// A premiere's time has come and its stream is not there yet (gaps row Y5).
pub const PREMIERE_NOT_BEGUN: &str = "the premiere has not begun yet";

/// What a premiere's wait says on its row, nearest last (`videopage::waits_for_premiere`).
pub const PREMIERE_NOTES: [&str; 4] = [
    PREMIERE_IN_HOURS,
    PREMIERE_IN_MINUTES,
    PREMIERE_IN_A_MOMENT,
    PREMIERE_NOT_BEGUN,
];

/// What "Unpack when done" made of a finished archive (edm-shell's `app::unpack`): five of
/// [`NOTES`] from the fifth, in its order.
pub const UNPACK_NOTES: [&str; 5] = [
    UNPACKED,
    UNPACKED_AND_TRASHED,
    UNPACKED_NOT_TRASHED,
    NOT_UNPACKED_PASSWORD,
    NOT_UNPACKED_REFUSED,
];

/// Every note a download may put on its row, so the window has each in every language; a note
/// with a number says it as `{}`. From the sixth come [`UNPACK_NOTES`], then
/// [`PREMIERE_NOTES`].
pub const NOTES: [&str; 14] = [
    PROTECTED_ABOVE,
    LIVE_PIECES_GONE,
    CHECKED_BESIDE,
    CHECKED_BESIDE_PLAIN,
    PARTS_LEFT_OUT,
    UNPACKED,
    UNPACKED_AND_TRASHED,
    UNPACKED_NOT_TRASHED,
    NOT_UNPACKED_PASSWORD,
    NOT_UNPACKED_REFUSED,
    PREMIERE_IN_HOURS,
    PREMIERE_IN_MINUTES,
    PREMIERE_IN_A_MOMENT,
    PREMIERE_NOT_BEGUN,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The unpack notes are five from the sixth, the premiere's the last four, and no two
    /// notes say the same.
    #[test]
    fn the_notes_are_named_once_each_in_order() {
        assert_eq!(NOTES[5..10], UNPACK_NOTES[..]);
        assert_eq!(NOTES[10..], PREMIERE_NOTES[..]);
        for (i, note) in NOTES.iter().enumerate() {
            assert!(!NOTES[i + 1..].contains(note), "{note}");
        }
    }
}

#[cfg(test)]
mod plain_tests {
    use super::is_plain_internet;

    #[test]
    fn only_http_to_the_internet_is_plain() {
        for far in [
            "http://example.com/a.zip",
            "HTTP://User@Example.com:8080/a",
            "http://8.8.8.8/x",
        ] {
            assert!(is_plain_internet(far), "{far}");
        }
        for near in [
            "https://example.com/a.zip",
            "http://127.0.0.1:9/a",
            "http://localhost/a",
            "http://192.168.1.5/a",
            "http://nas/a",
            "http://printer.local/a",
            "http://[::1]/a",
            "ftp://example.com/a",
            "",
        ] {
            assert!(!is_plain_internet(near), "{near}");
        }
    }
}
