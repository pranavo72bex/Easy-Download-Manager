// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! `cargo xtask privacy` and `secrets`: EDM is free and private, and no credential is written into
//! a tracked file.

use crate::{is_test_file, read, root, walk, workspace};
use std::path::Path;

/* --------------------------------------------------------------- privacy */

/// Crates whose job is to send what happens on a machine somewhere else.
const REPORTERS: &[&str] = &[
    "sentry",
    "sentry-core",
    "opentelemetry",
    "posthog",
    "posthog-rs",
    "mixpanel",
    "segment",
    "bugsnag",
    "rollbar",
    "crashpad",
    "minidump-writer",
    "breakpad",
    "datadog",
    "newrelic",
    "amplitude",
    "honeycomb",
    "logrocket",
    "analytics",
    "telemetry",
    "appsignal",
];

/// The only addresses shipped code may hold: the project's own release
/// page (the update check and Help, both only when asked), and the two
/// stores EDM's extension is listed in, opened in the person's browser when
/// they click "add EDM to your browser".
const ALLOWED_HOSTS: &[&str] = &[
    "github.com",
    // Asked only for a YouTube video a person asked for (`youtube.rs`).
    "youtube.com",
    // Asked only for a Google Drive share address a person gave, as Drive's own Download
    // button asks it (`edm-core/src/filehost.rs`, gaps row W7).
    "drive.usercontent.google.com",
    "microsoftedge.microsoft.com",
    "addons.mozilla.org",
];

pub(crate) fn privacy() -> Result<(), String> {
    privacy_in(&root())
}

/// [`privacy`] over the workspace at `root`.
fn privacy_in(root: &Path) -> Result<(), String> {
    let mut wrong = Vec::new();
    // One lock file for the app and the extension.
    let lock = "Cargo.lock";
    for line in read(&root.join(lock))?.lines() {
        if let Some(name) = line.strip_prefix("name = ").map(|n| n.trim_matches('"')) {
            if REPORTERS.contains(&name) {
                wrong.push(format!("{lock} pulls in {name}, which reports to someone"));
            }
        }
    }
    let mut dirs = workspace::sources(root);
    dirs.push("extension".to_string());
    for dir in dirs {
        for file in walk(&root.join(dir)) {
            // A module's tests live in its `tests.rs` or a `*_tests.rs`, or start
            // at #[cfg(test)]; the window's tests and their harness are test modules of their
            // own (`edm-gpui/src/window_tests`, `harness`), whose files hold no #[cfg(test)].
            let test_only = is_test_file(&file)
                || file.components().any(|c| {
                    [
                        "tests.rs",
                        "window_tests",
                        "window_tests.rs",
                        "harness",
                        "harness.rs",
                    ]
                    .iter()
                    .any(|t| c.as_os_str() == *t)
                });
            if test_only {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            // Shipped code only.
            let shipped = text.split("#[cfg(test)]").next().unwrap_or("");
            for host in hosts_in(shipped) {
                let allowed = ALLOWED_HOSTS
                    .iter()
                    .any(|a| host == *a || host.ends_with(&format!(".{a}")));
                let local = host == "127.0.0.1" || host == "localhost";
                if !allowed && !local {
                    wrong.push(format!("{} reaches out to {host}", file.display()));
                }
            }
        }
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("\n"))
    }
}

/// Every tracked file is free of anything a secret scanner takes for a
/// leaked credential: a login written into an address, a Basic header's
/// token, a private key, a cloud or GitHub token. EDM's tests use made-up
/// logins, and one written out whole raised a "Basic Auth String" incident
/// on the published repository; they are now put together where they are
/// used, and this keeps it so.
pub(crate) fn secrets() -> Result<(), String> {
    let root = root();
    let listed = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(&root)
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    let mut wrong = Vec::new();
    for name in listed.stdout.split(|b| *b == 0).filter(|n| !n.is_empty()) {
        let name = String::from_utf8_lossy(name);
        if name.ends_with(".lock") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(root.join(&*name)) else {
            continue;
        };
        for (line, found) in secrets_in(&text) {
            wrong.push(format!("{name}:{line}: {found}"));
        }
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "credentials written out (build them where they are used instead):\n{}",
            wrong.join("\n")
        ))
    }
}

/// What in `text` reads as a credential, by line number.
fn secrets_in(text: &str) -> Vec<(usize, &'static str)> {
    // Spelled in pieces, so this file is not itself a finding.
    let key_header = format!("{} PRIVATE {}", "BEGIN", "KEY-----");
    let rsa_header = format!("{} RSA PRIVATE {}", "BEGIN", "KEY-----");
    let mut found = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        if login_in_address(line) {
            found.push((n, "a login written into an address"));
        }
        if basic_token(line) {
            found.push((n, "a Basic authorization token"));
        }
        if line.contains(&key_header) || line.contains(&rsa_header) {
            found.push((n, "a private key"));
        }
        if token_after(line, "AKIA", 16, |c| {
            c.is_ascii_uppercase() || c.is_ascii_digit()
        }) || ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"]
            .iter()
            .any(|p| token_after(line, p, 36, |c| c.is_ascii_alphanumeric()))
        {
            found.push((n, "an access token"));
        }
    }
    found
}

/// A scheme, `://`, a user, a colon, a password written out (not a `{…}`
/// placeholder filled in at run time) and `@`.
fn login_in_address(line: &str) -> bool {
    let user_char = |c: char| c.is_ascii_alphanumeric() || "%._-".contains(c);
    line.match_indices("://").any(|(at, _)| {
        let scheme = line[..at]
            .chars()
            .rev()
            .take_while(char::is_ascii_alphabetic)
            .count();
        if scheme < 2 {
            return false;
        }
        let rest = &line[at + 3..];
        let user = rest.chars().take_while(|c| user_char(*c)).count();
        let Some(after_user) = rest.get(user..).filter(|_| user > 0) else {
            return false;
        };
        let Some(after_colon) = after_user.strip_prefix(':') else {
            return false;
        };
        let password: String = after_colon
            .chars()
            .take_while(|c| !"@/ \"'`{\\".contains(*c))
            .collect();
        !password.is_empty() && after_colon[password.len()..].starts_with('@')
    })
}

/// `Basic ` and a base64 token: eight or more of its characters, holding a
/// digit or padding — which "Basic realm" and words in a sentence do not.
fn basic_token(line: &str) -> bool {
    line.match_indices("Basic ").any(|(at, word)| {
        let token: String = line[at + word.len()..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || "+/=".contains(*c))
            .collect();
        token.len() >= 8 && token.chars().any(|c| c.is_ascii_digit() || c == '=')
    })
}

/// `prefix` followed by at least `len` characters that `ok` accepts.
fn token_after(line: &str, prefix: &str, len: usize, ok: impl Fn(char) -> bool) -> bool {
    line.match_indices(prefix).any(|(at, _)| {
        line[at + prefix.len()..]
            .chars()
            .take_while(|c| ok(*c))
            .count()
            >= len
    })
}

/// Hosts named in `https://…` or `http://…` string literals.
fn hosts_in(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for scheme in ["\"https://", "\"http://"] {
        let mut rest = text;
        while let Some(at) = rest.find(scheme) {
            let after = rest.get(at + scheme.len()..).unwrap_or("");
            let host: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
                .collect();
            // A placeholder like "https://{host}" or "https://" + … names no host.
            if host.contains('.') {
                found.push(host.to_ascii_lowercase());
            }
            rest = after;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use edm_test_support::secrets as test_secrets;

    #[test]
    fn nothing_phones_home() {
        if let Err(why) = privacy() {
            panic!("{why}");
        }
    }

    #[test]
    fn no_credential_is_written_into_a_tracked_file() {
        if let Err(why) = secrets() {
            panic!("{why}");
        }
    }

    #[test]
    fn a_written_out_credential_would_be_caught() {
        let login = ["https://me:", &test_secrets::secret("password"), "@e.com/f"].concat();
        assert_eq!(secrets_in(&login), [(1, "a login written into an address")]);
        let placeholder = ["format!(\"http://me:", "{}", "@{addr}/f\")"].concat();
        assert!(secrets_in(&placeholder).is_empty());
        let header = ["Authorization: Basic ", &test_secrets::secret("token")].concat();
        assert_eq!(secrets_in(&header), [(1, "a Basic authorization token")]);
        assert!(secrets_in("Basic realm=\"x\"; Basic authentication").is_empty());
        let key = ["-----BEGIN ", "PRIVATE KEY-----"].concat();
        assert_eq!(secrets_in(&key), [(1, "a private key")]);
        let token = ["ghp_", &"a".repeat(36)].concat();
        assert_eq!(secrets_in(&token), [(1, "an access token")]);
        assert!(secrets_in("see http://[::1]:9/a and ftp://ftp.e.com/x").is_empty());
    }

    #[test]
    fn a_reporter_or_a_stray_address_would_be_caught() {
        assert_eq!(
            hosts_in(r#"let u = "https://stats.example.org/x";"#),
            ["stats.example.org"]
        );
        assert!(hosts_in(r#"format!("https://{host}/")"#).is_empty());
        assert!(REPORTERS.contains(&"sentry"));
    }

    /// A crate nobody listed (`workspace::crates` finds it by its folder) is read for an address
    /// it reaches out to, as every other is.
    #[test]
    fn a_crate_nobody_listed_is_read_for_addresses() {
        use crate::tests::Scratch;
        let dir = Scratch::new("privacy");
        std::fs::write(dir.0.join("Cargo.lock"), "").unwrap();
        let src = dir.0.join("crates/edm-new/src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            dir.0.join("crates/edm-new/Cargo.toml"),
            "[package]\nname = \"edm-new\"\n",
        )
        .unwrap();
        std::fs::write(
            src.join("lib.rs"),
            "const A: &str = \"https://stats.example.org/x\";\n",
        )
        .unwrap();
        let why = privacy_in(&dir.0).unwrap_err();
        assert!(why.contains("reaches out to stats.example.org"), "{why}");
        std::fs::write(
            src.join("lib.rs"),
            "const A: &str = \"https://github.com/x\";\n",
        )
        .unwrap();
        assert!(privacy_in(&dir.0).is_ok());
    }
}
