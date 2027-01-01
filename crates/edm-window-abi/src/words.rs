// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The language in force, for the window to say its own words in.

use edm_desktop_base::i18n;

/// Writes the language in force into `out` (up to `room` bytes) and returns the number of bytes
/// it needs. The first line is its code, 1 where it reads from the right, and the plural form
/// of each count from 0 to 199, a digit each: past 199 a count takes the form of 100 more than
/// its last two digits. The second is the languages on offer, each a code and its own name.
/// Each line after is a sentence in English and in the language, in the order of the
/// English's bytes. Tabs divide a line's parts.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[no_mangle]
pub extern "C" fn edm_window_words(out: *mut u8, room: usize) -> i64 {
    std::panic::catch_unwind(|| crate::hand_over(&words(), out, room)).unwrap_or(0)
}

fn words() -> String {
    let code = i18n::code();
    let right = u8::from(i18n::Direction::of(code).is_rtl());
    let forms: String = (0..200).map(|n| i18n::form(code, n).to_string()).collect();
    let offered = i18n::LANGUAGES.map(|(code, name)| format!("{code}\t{name}"));
    let mut text = format!("{code}\t{right}\t{forms}\n{}\n", offered.join("\t"));
    for (english, said) in i18n::every() {
        text.extend([english, "\t", said, "\n"]);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_carry_each_language_whole() {
        for (code, _) in i18n::LANGUAGES {
            i18n::set(code);
            let text = words();
            let lines: Vec<Vec<&str>> = text.lines().map(|l| l.split('\t').collect()).collect();
            assert_eq!(lines[0][0], code);
            assert_eq!(lines[0][1] == "1", ["ar", "he"].contains(&code));
            for n in 0..2000 {
                let at = if n < 200 { n } else { 100 + n % 100 };
                let form = i18n::form(code, n).to_string();
                assert_eq!(&lines[0][2][at as usize..][..1], form, "{code} {n}");
            }
            assert_eq!(lines[1].len(), 32);
            assert_eq!(lines.len() - 2, i18n::every().len());
            assert!(lines[2..].iter().all(|l| l.len() == 2), "{code}");
            assert!(lines[2..].windows(2).all(|two| two[0][0] < two[1][0]));
        }
    }

    /// What the Blood window says through `t`, `tf` and `tn` is in the catalogs.
    #[test]
    fn the_window_says_nothing_the_catalogs_lack() {
        i18n::set("de");
        let known: Vec<&str> = i18n::every().iter().map(|(english, _)| *english).collect();
        let views = concat!(env!("CARGO_MANIFEST_DIR"), "/../../blood/edm-ui/edm/ui");
        let (mut found, mut lacking) = (0, Vec::new());
        for file in std::fs::read_dir(views).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if !name.ends_with(".blood") || name.ends_with("_tests.blood") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for call in [".t(\"", ".tf(\"", ".tn(\""] {
                for rest in text.split(call).skip(1) {
                    let said = rest.split('"').next().unwrap();
                    found += 1;
                    if !known.contains(&said) {
                        lacking.push(format!("{name}: {said}"));
                    }
                }
            }
        }
        assert!(found > 0);
        assert!(lacking.is_empty(), "in no catalog: {lacking:#?}");
    }
}
