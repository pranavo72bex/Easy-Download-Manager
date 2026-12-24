// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The ways EDM runs with no window, for every window's `main`: a connector
//! that comes with EDM, the browser's
//! host (framed JSON on stdin and stdout), the warm page reader behind the
//! panel's list, `--version`, `--help`,
//! `--register` and `--unregister`, and a word that is no link, file or
//! command. Each says and does the same under every window. What the
//! command line asks for is one [`Mode`], these and `--headless` and the
//! window, read in one place ([`Mode::parse`]).

use edm_shell::{host, settings, shell};

/// What `edm-desktop --help` prints.
pub const USAGE: &str = "\
EDM — a download manager

Usage:
  edm-desktop [options] [LINK ...]

Each link (http, https, ftp, magnet, or a .torrent file) is downloaded by the
EDM already running, or by one started for it. Options apply to the link that
follows them:
  --save-to FOLDER   save the next link into FOLDER
  --name NAME        save the next link as NAME
  --later            add the next link to the queue without starting it
  --queue NAME       add the next link to the queue NAME without starting it
  --quiet            ask nothing (no Download details) for every link after it
  --start-queue      start the main queue
  --new-download     open Add URL (what the taskbar's jump list does)
  --when-done WHAT   once the downloads are done: nothing, exit, sleep,
                     hibernate or shutdown (for this session)

Other commands:
  --hidden           start in the tray, with no window
  --headless         run with no window at all
  --register [ID]    connect EDM to the installed browsers (ID: an extension id)
  --unregister       disconnect EDM from the browsers and remove its login item
  --version          print EDM's version
  --help             print this

Examples:
  edm-desktop https://example.com/file.zip
  edm-desktop --save-to ~/Videos --name talk.mp4 https://example.com/v.mp4
  edm-desktop --later https://example.com/a.iso --later https://example.com/b.iso
  edm-desktop --queue Nightly https://example.com/c.iso
  edm-desktop --start-queue --when-done shutdown

Portable: an empty file named \"portable\" beside the program keeps EDM's
settings and list in a \"edm-data\" folder beside it, and leaves the
browsers and the login items to an installed EDM.
";

/// On Windows a release build is a GUI program with no console, so what
/// `--register` and `--unregister` print went nowhere when run from cmd or
/// PowerShell. Attached to the console of whatever started it,
/// `println!` reaches the terminal; with none (started from Explorer)
/// nothing changes.
pub fn attach_console() {
    crate::platform::console::attach();
}

/// What the command line asks EDM to be: read once by every window's `main`
/// ([`Mode::parse`]) and run there ([`Mode::run`]). Every mode but the last
/// two has no window, runs and ends the program; `Headless` and `Window` are
/// the window's own start (the instance lock, then the loop or the window).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    /// `--connector ID`: a connector that comes with EDM, in the process EDM started for it. It
    /// answers on stdout until its stdin ends; no window, no lock, no setting read.
    Connector(String),
    /// The browser's host asking for a page to be read behind the panel's
    /// list, in a process that outlives it: one page on stdin, nothing shown.
    Warm,
    /// Launched by a browser rather than a person: framed JSON on stdin and
    /// stdout, no window, nothing else printed.
    BrowserHost,
    /// `--version`: the version, and nothing else. Without it, `EDM --version`
    /// opened the window (found checking an installed AppImage, 0.2.0).
    Version,
    /// `--help`: how to use EDM from a command line, and nothing else. It
    /// opened the window.
    Help,
    /// `--register [id…]`: the browsers' host manifests written, and nothing
    /// else. No window, no lock.
    Register,
    /// `--unregister`: the browsers' host manifests and EDM's login item
    /// removed, and nothing else. No window, no lock.
    Unregister,
    /// Words that are no link, file or option: a typo, not a request to open
    /// the window (`EDM lst` would otherwise open EDM silently).
    Typo(Vec<String>),
    /// `--headless`: EDM with no window and no toolkit at all
    /// ([`crate::headless`]).
    Headless,
    /// EDM's window, with the links and options the command line gave it.
    Window,
}

/// Has video pages read in this process, where none is started for it: on a phone, and in the
/// browser's host, which answers and is gone.
pub fn link_the_reader() {
    edm_core::connectors::set_linked("edm.video", edm_connector_video::linked);
}

/// Has torrents run in this process: on a phone, where no program of EDM's own can be started.
pub fn link_the_torrent_engine() {
    edm_core::connectors::set_linked_engine("edm.torrent", edm_connector_torrent::linked);
}

impl Mode {
    /// The mode `args` (the command line, less the program's name) ask for:
    /// the first of [`Mode`]'s variants, in their order, that they fit.
    pub fn parse(args: &[String]) -> Mode {
        let first = args.first().map(String::as_str);
        if first == Some("--connector") {
            return Mode::Connector(args.get(1).cloned().unwrap_or_default());
        }
        if args.len() == 1 && first == Some(host::WARM_FLAG) {
            return Mode::Warm;
        }
        if shell::browser_launch(args) {
            return Mode::BrowserHost;
        }
        match first {
            Some("--version" | "-V") => return Mode::Version,
            Some("--help" | "-h" | "/?") => return Mode::Help,
            Some("--register") => return Mode::Register,
            Some("--unregister") => return Mode::Unregister,
            _ => {}
        }
        let strays = shell::unrecognised(args);
        if !strays.is_empty() {
            return Mode::Typo(strays);
        }
        if args.iter().any(|a| a == "--headless") {
            return Mode::Headless;
        }
        Mode::Window
    }

    /// Runs a mode with no window: `Some(code)` to end the program with, or
    /// `None` for [`Mode::Headless`] and [`Mode::Window`], which the window's
    /// `main` starts. `args` are the ones the mode was parsed from. Call it
    /// first, before any thread starts, once `settings::enter_portable` has
    /// run.
    pub fn run(&self, args: &[String]) -> Option<i32> {
        match self {
            Mode::Connector(id) => {
                let ended = match id.as_str() {
                    "edm.torrent" => edm_connector_torrent::run(),
                    "edm.video" => edm_connector_video::run(),
                    _ => {
                        eprintln!("EDM: {id:?} is not a connector that comes with EDM");
                        return Some(2);
                    }
                };
                match ended {
                    Ok(()) => Some(0),
                    Err(why) => {
                        eprintln!("EDM: {id}: {why}");
                        Some(1)
                    }
                }
            }
            Mode::Warm => {
                link_the_reader();
                host::warm_main(&settings::home());
                Some(0)
            }
            Mode::BrowserHost => {
                // For an extension EDM knows, or not at all: the browser's own
                // check (its manifest names the extensions) is the one that
                // counts, and this holds where something else started EDM in a
                // browser's name.
                if !shell::launcher_known(args) {
                    eprintln!("EDM: not started for an extension EDM knows ({})", args[0]);
                    return Some(0);
                }
                link_the_reader();
                host::run(&settings::home());
                Some(0)
            }
            Mode::Version => {
                println!("EDM {}", env!("CARGO_PKG_VERSION"));
                Some(0)
            }
            Mode::Help => {
                attach_console();
                print!("{USAGE}");
                Some(0)
            }
            Mode::Register => {
                attach_console();
                edm_shell::register::from_args(args)
            }
            Mode::Unregister => {
                attach_console();
                crate::login::remove_login_item();
                crate::login::unregister_the_rest();
                edm_shell::register::from_args(args)
            }
            Mode::Typo(strays) => {
                attach_console();
                for word in strays {
                    eprintln!("EDM: {word:?} is not a link, a file or a command (see --help)");
                }
                Some(2)
            }
            Mode::Headless | Mode::Window => None,
        }
    }
}

#[cfg(test)]
mod tests;
