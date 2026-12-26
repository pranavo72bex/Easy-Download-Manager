// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::Mode;

fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(String::from).collect()
}

fn typo(words: &[&str]) -> Mode {
    Mode::Typo(words.iter().map(|w| w.to_string()).collect())
}

#[test]
fn connector_is_read_first() {
    for line in [
        "--connector edm.video",
        "--connector edm.video --headless",
        "--connector edm.video --version lst",
    ] {
        assert_eq!(
            Mode::parse(&words(line)),
            Mode::Connector("edm.video".into())
        );
    }
    for line in ["--connector", "--connector my.own"] {
        let args = words(line);
        assert_eq!(Mode::parse(&args).run(&args), Some(2), "{line:?}");
    }
}

/// Each command line, and the one mode it asks for: the first that fits,
/// as `main` sent them before there was one `Mode`.
#[test]
fn each_command_line_is_one_mode() {
    let table = [
        // The window, with what it is given.
        ("", Mode::Window),
        ("https://example.com/file.zip", Mode::Window),
        (
            "--save-to Videos --name talk.mp4 https://example.com/v.mp4",
            Mode::Window,
        ),
        (
            "--later https://example.com/a.iso --later https://example.com/b.iso",
            Mode::Window,
        ),
        ("--start-queue --when-done shutdown", Mode::Window),
        ("--hidden", Mode::Window),
        ("--quiet --new-download", Mode::Window),
        ("magnet:?xt=urn:btih:abc", Mode::Window),
        // No window at all, anywhere on the line.
        ("--headless", Mode::Headless),
        ("--control 0 --headless", Mode::Headless),
        ("--warm-reading --headless", Mode::Headless),
        // The warm page reader: its word alone.
        ("--warm-reading", Mode::Warm),
        // The browser's host.
        ("--native-host", Mode::BrowserHost),
        ("chrome-extension://abcdefghijklmnop/", Mode::BrowserHost),
        (
            "chrome-extension://abcdefghijklmnop/ --parent-window=0",
            Mode::BrowserHost,
        ),
        ("moz-extension://abcdefghijklmnop/", Mode::BrowserHost),
        // The first word's own commands.
        ("--version", Mode::Version),
        ("-V", Mode::Version),
        ("--version --headless", Mode::Version),
        ("--help", Mode::Help),
        ("-h", Mode::Help),
        ("/?", Mode::Help),
        ("--register", Mode::Register),
        (
            "--register abcdefghijklmnopabcdefghijklmnop",
            Mode::Register,
        ),
        ("--unregister", Mode::Unregister),
        // A word that is no link, file or command, before any window.
        ("lst", typo(&["lst"])),
        ("--headless lst", typo(&["lst"])),
        ("lst stauts", typo(&["lst", "stauts"])),
        ("--save-to lst https://example.com/a.zip", Mode::Window),
    ];
    for (line, mode) in table {
        assert_eq!(Mode::parse(&words(line)), mode, "{line:?}");
    }
}

/// The two modes with a window are the window's `main`'s to start: running
/// them here does nothing.
#[test]
fn the_window_and_headless_are_left_to_main() {
    assert_eq!(Mode::Window.run(&[]), None);
    assert_eq!(Mode::Headless.run(&words("--headless")), None);
}

/// Every switch the command line's `orders` reads is named in `--help`: read off `orders`'s
/// own code, so a switch added there without a line here fails (`--queue`).
#[test]
fn the_usage_names_every_switch_orders_reads() {
    let source = include_str!("../../../../edm-shell/src/shell/args.rs");
    let start = source.find("pub fn orders(").expect("orders is in args.rs");
    let body = &source[start..];
    let body = &body[..body.find("\n}\n").expect("orders ends")];
    let switches: Vec<&str> = body
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|word| word.starts_with("--") && word.len() > 2)
        .collect();
    assert!(switches.contains(&"--queue"), "{switches:?}");
    for switch in switches {
        assert!(
            super::USAGE.contains(switch),
            "--help does not name {switch}"
        );
    }
}

/// The contract's B126: scripts rely on these from 1.0 on. A word may be added here, never taken
/// out or renamed.
#[test]
fn the_words_of_the_command_line_stay() {
    for line in [
        "--save-to Videos https://example.com/a.zip",
        "--name a.zip https://example.com/a.zip",
        "--later https://example.com/a.zip",
        "--queue Nightly https://example.com/a.zip",
        "--quiet https://example.com/a.zip",
        "--start-queue",
        "--new-download",
        "--when-done nothing",
        "--when-done exit",
        "--when-done sleep",
        "--when-done hibernate",
        "--when-done shutdown",
        "--hidden",
        "--headless",
        "--register",
        "--unregister",
        "--version",
        "--help",
    ] {
        let args = words(line);
        assert!(!matches!(Mode::parse(&args), Mode::Typo(_)), "{line:?}");
        assert!(super::USAGE.contains(&args[0]), "{line:?}");
    }
}

/// The contract's B127: 0 done, 1 EDM could not (held in edm-shell's
/// `register_and_unregister_on_the_command_line_write_and_remove_the_manifests`), 2 the words were
/// not understood.
#[test]
fn the_exit_codes_stay() {
    for (line, code) in [
        ("--version", 0),
        ("--help", 0),
        ("lst", 2),
        ("--headless lst", 2),
        ("--register not-an-extension", 2),
    ] {
        let args = words(line);
        assert_eq!(Mode::parse(&args).run(&args), Some(code), "{line:?}");
    }
}
