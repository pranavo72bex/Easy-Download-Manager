// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Two small readers of text the extension and the app both need, written once (gaps row Z29):
//! an address's percent escapes, and a page's character references.

/// `text` with its `%XX` escapes read, the bytes taken as UTF-8 where they make it (anything else
/// becomes U+FFFD). A `%` not followed by two hex digits stays as written, and `+` stays a plus:
/// this is an address's reading, not a form's.
pub fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let hex = |b: u8| (b as char).to_digit(16);
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        match (byte, bytes.get(at + 1), bytes.get(at + 2)) {
            (b'%', Some(&h), Some(&l)) => match (hex(h), hex(l)) {
                (Some(h), Some(l)) => {
                    out.push((h * 16 + l) as u8);
                    at += 3;
                }
                _ => {
                    out.push(byte);
                    at += 1;
                }
            },
            _ => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `raw` with its character references read, in one pass: `&amp;`, `&lt;`, `&gt;`, `&quot;`,
/// `&apos;` and the numeric `&#39;` and `&#x27;`. A reference it does not know stays as written,
/// and what a reference reads to is not read again (`&amp;lt;` is `&lt;`).
pub fn html_unescaped(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(rest.get(..amp).unwrap_or_default());
        let after = rest.get(amp + 1..).unwrap_or_default();
        let end = after.find(';').filter(|&e| e <= 10);
        let named = end.and_then(|e| {
            let name = after.get(..e)?;
            let c = match name {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                _ => {
                    let number = name.strip_prefix('#')?;
                    let code = match number.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                        None => number.parse().ok()?,
                    };
                    char::from_u32(code)?
                }
            };
            Some((c, e))
        });
        match named {
            Some((c, e)) => {
                out.push(c);
                rest = after.get(e + 1..).unwrap_or_default();
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What every copy this one replaced read the same way.
    #[test]
    fn percent_escapes_are_read_as_every_old_copy_read_them() {
        for (written, read) in [
            ("", ""),
            ("plain", "plain"),
            ("a%20b", "a b"),
            ("%3D%3d", "=="),
            ("a+b", "a+b"),
            ("%E2%82%AC", "€"),
            ("100%", "100%"),
            ("%zz", "%zz"),
            ("%4", "%4"),
            ("%%41", "%A"),
            ("a%2", "a%2"),
            ("%FF", "\u{fffd}"),
            ("x%26y", "x&y"),
        ] {
            assert_eq!(percent_decoded(written), read, "{written:?}");
        }
    }

    #[test]
    fn character_references_are_read_once() {
        for (written, read) in [
            ("", ""),
            ("a &amp; b", "a & b"),
            ("&lt;b&gt;", "<b>"),
            ("&quot;x&quot; &apos;y&apos;", "\"x\" 'y'"),
            ("it&#39;s &#x27;ok&#X27;", "it's 'ok'"),
            // Read once: what a reference reads to is not read again.
            ("&amp;lt;", "&lt;"),
            ("&amp;amp;", "&amp;"),
            // Not references: left as written.
            ("a & b", "a & b"),
            (
                "&nbsp; &unknown; &#zz; &#xZZ;",
                "&nbsp; &unknown; &#zz; &#xZZ;",
            ),
            ("&amp", "&amp"),
            ("&#1114112;", "&#1114112;"),
            ("https://e.com/?a=1&amp;b=2", "https://e.com/?a=1&b=2"),
        ] {
            assert_eq!(html_unescaped(written), read, "{written:?}");
        }
    }
}
