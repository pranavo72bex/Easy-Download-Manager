// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

fn template() -> Vec<String> {
    ["Open", "{} of {}", "{} file||{} files", "Close"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[test]
fn a_complete_catalog_with_nothing_unread_has_nothing_to_do() {
    let catalog = r#"{
 "Open": "Öffnen",
 "{} of {}": "{} von {}",
 "{} file||{} files": "{} Datei||{} Dateien",
 "Close": "Schließen"
}"#;
    let r = check("de", &template(), catalog, None);
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    assert!(r.missing.is_empty() && r.unread.is_empty() && r.extra.is_empty());
    assert_eq!(r.wanted, 4);
}

#[test]
fn a_string_absent_or_empty_is_missing_and_one_the_template_lacks_is_extra() {
    let catalog = r#"{"Open": "Abrir", "Close": "  ", "Gone": "Ido"}"#;
    let r = check("es", &template(), catalog, None);
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    assert_eq!(r.missing, ["{} of {}", "{} file||{} files", "Close"]);
    assert_eq!(r.extra, ["Gone"]);
}

#[test]
fn the_unread_list_names_strings_with_their_translations() {
    let catalog = r#"{"Open": "Ouvrir", "Close": "Fermer", "{} of {}": ""}"#;
    let unread = "[\n \"Close\",\n \"{} of {}\"\n]";
    let r = check("fr", &template(), catalog, Some(unread));
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    // An empty one is missing, not unread.
    assert_eq!(r.unread, [("Close".to_string(), "Fermer".to_string())]);
}

#[test]
fn an_unread_list_naming_a_string_twice_or_one_the_catalog_lacks_is_malformed() {
    let catalog = r#"{"Open": "Apri"}"#;
    let unread = "[\n \"Open\",\n \"Open\",\n \"Shut\"\n]";
    let r = check("it", &template(), catalog, Some(unread));
    assert_eq!(r.problems.len(), 2, "{:?}", r.problems);
    assert!(r.problems[0].contains("line 3") && r.problems[0].contains("twice"));
    assert!(r.problems[1].contains("line 4") && r.problems[1].contains("not in it.json"));
    let r = check("it", &template(), catalog, Some("{\"Open\": \"x\"}"));
    assert!(r.problems[0].starts_with("unread/it.json: line 1: expected '['"));
}

#[test]
fn a_catalog_that_is_not_an_object_of_strings_is_malformed_with_its_line() {
    for (text, said) in [
        ("[]", "line 1: expected '{'"),
        ("{\"Open\": 1}", "expected a string"),
        (
            "{\n\"Open\": \"a\"\n\"Close\": \"b\"}",
            "line 3: expected ','",
        ),
        ("{\"Open\": \"a\"} x", "more after the end"),
        ("{\"Open\": \"a", "never ends"),
        ("{\"Open\": \"a\nb\"}", "control character"),
        ("{\"Open\": \"\\q\"}", "not a JSON escape"),
    ] {
        let r = check("nl", &template(), text, None);
        assert_eq!(r.problems.len(), 1, "{text}");
        assert!(r.problems[0].contains(said), "{text}: {:?}", r.problems);
    }
}

#[test]
fn a_string_given_twice_is_malformed() {
    let r = check(
        "pl",
        &template(),
        "{\"Open\": \"a\",\n\"Open\": \"b\"}",
        None,
    );
    assert_eq!(r.problems, ["pl.json: line 2: \"Open\" is given twice"]);
}

#[test]
fn a_translation_must_take_its_englishs_values_in_each_form() {
    let catalog = r#"{
 "{} of {}": "{1} из {0}",
 "{} file||{} files": "{} файл||{} файла||файлов"
}"#;
    let r = check("ru", &template(), catalog, None);
    assert_eq!(r.problems.len(), 1, "{:?}", r.problems);
    assert!(r.problems[0].contains("line 3"), "{:?}", r.problems);
    let r = check("tr", &template(), r#"{"Open": "Aç||Açın"}"#, None);
    assert!(r.problems[0].contains("has forms"), "{:?}", r.problems);
}

#[test]
fn placeholders_are_read_as_the_window_reads_them() {
    assert_eq!(placeholders("{} of {}"), [0, 1]);
    assert_eq!(placeholders("{1} of {0}"), [0, 1]);
    assert_eq!(placeholders("{name} {+1} { } {"), Vec::<usize>::new());
    assert_eq!(placeholders("{}{}%"), [0, 1]);
}

#[test]
fn json_escapes_are_read() {
    let entries = object(r#"{"a\"\\\/\n\t\u00e9\ud83d\ude00": "b"}"#).unwrap();
    assert_eq!(entries[0].0, "a\"\\/\n\té\u{1F600}");
    assert!(object(r#"{"\ud83d": "b"}"#).is_err());
    assert_eq!(object("\u{feff}{}").unwrap(), []);
    assert_eq!(array(" [ ] ").unwrap(), []);
}

#[test]
fn the_summary_detail_and_issue_say_what_is_left() {
    let catalog = r#"{"Open": "Ouvrir", "Close": "<Fermer> | `x`"}"#;
    let r = check("fr", &template(), catalog, Some(r#"["Close"]"#));
    let all = summary(&template(), std::slice::from_ref(&r));
    assert!(
        all.contains("fr               2/4        2        1"),
        "{all}"
    );
    assert!(
        all.contains("1 catalogs: 2 strings missing; 1 unread"),
        "{all}"
    );
    let one = detail(&r);
    assert!(one.contains("Missing (2):\n  \"{} of {}\""), "{one}");
    assert!(
        one.contains("Unread (1):\n  \"Close\"\n    \"<Fermer> | `x`\""),
        "{one}"
    );
    let text = issue(&r);
    assert!(
        text.starts_with("Title: French (fr): read 1 of EDM's strings"),
        "{text}"
    );
    assert!(
        text.contains("- [ ] `Close`\n  `` <Fermer> | `x` ``"),
        "{text}"
    );
    assert!(text.contains("assets/i18n/unread/fr.json"), "{text}");
    let done = check("fr", &template(), catalog, None);
    assert!(issue(&done).contains("no issue to post"));
}

#[test]
fn a_long_list_is_cut_into_issues_of_a_hundred() {
    let words: Vec<String> = (0..250).map(|i| format!("Word {i}")).collect();
    let catalog = format!(
        "{{{}}}",
        words
            .iter()
            .map(|w| format!("{w:?}: \"x\""))
            .collect::<Vec<_>>()
            .join(",")
    );
    let unread = format!("{words:?}");
    let r = check("ko", &words, &catalog, Some(&unread));
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    let text = issue(&r);
    let titles: Vec<&str> = text.lines().filter(|l| l.starts_with("Title:")).collect();
    assert_eq!(
        titles,
        [
            "Title: Korean (ko): read 100 of EDM's strings that no native speaker has read (part 1 of 3)",
            "Title: Korean (ko): read 100 of EDM's strings that no native speaker has read (part 2 of 3)",
            "Title: Korean (ko): read 50 of EDM's strings that no native speaker has read (part 3 of 3)",
        ]
    );
    assert_eq!(text.matches("- [ ] ").count(), 250);
}

#[test]
fn a_code_span_holds_backticks_and_line_breaks() {
    assert_eq!(code_span("a"), "`a`");
    assert_eq!(code_span("a``b"), "```a``b```");
    assert_eq!(code_span("`a"), "`` `a ``");
    assert_eq!(code_span("a\nb"), "`a\\nb`");
}

/// The real catalogs: each well formed, each the template's strings exactly, so a string
/// added to the window is added to the template a new language starts from, and an
/// unread list names only strings its catalog has.
#[test]
fn the_catalogs_the_template_and_the_unread_lists_agree() {
    let root = crate::root();
    let template = read_template(&root).unwrap();
    assert!(template.len() > 150, "{}", template.len());
    let languages = read_languages(&root, &template).unwrap();
    assert!(languages.len() >= 13, "{}", languages.len());
    for r in &languages {
        assert!(r.problems.is_empty(), "{}: {:?}", r.code, r.problems);
        assert!(
            r.missing.is_empty(),
            "{}: the template has {:?}",
            r.code,
            r.missing
        );
        assert!(
            r.extra.is_empty(),
            "{}: the template lacks {:?}",
            r.code,
            r.extra
        );
    }
    // The template's own translations are empty: a copy starts with every string missing.
    let text = read(&root.join(TEMPLATE)).unwrap();
    assert!(object(&text).unwrap().iter().all(|(_, v, _)| v.is_empty()));
    // Every unread list is a catalog's.
    for entry in std::fs::read_dir(root.join(UNREAD)).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let code = name.strip_suffix(".json").unwrap_or(&name);
        assert!(
            languages.iter().any(|r| r.code == code),
            "unread/{name} is no catalog's"
        );
    }
    assert!(run(&root, &[]).is_ok());
    assert!(run(&root, &["xx".to_string()]).is_err());
    assert!(run(&root, &["--issue".to_string()]).is_err());
}
