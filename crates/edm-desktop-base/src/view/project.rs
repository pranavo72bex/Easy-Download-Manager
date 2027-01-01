// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The project's pages that About and Help link to, what About says of the
//! update check, Help's tips and the email that tells a friend about EDM:
//! the same in every window. The check itself (the manifest, the version,
//! the installer and its digest) is the application's
//! (`edm_shell::app::update`).

use edm_shell::app::update::Update;

use crate::i18n::{t, tf};

/// Where EDM's documentation is: the project's README.
pub const HELP: &str = "https://github.com/pranavo72bex/Easy-Download-Manager#readme";

/// The project's source, licence, privacy statement and code signing
/// policy, as About EDM links them.
pub const SOURCE: &str = "https://github.com/pranavo72bex/Easy-Download-Manager";
/// The guide to EDM's parts, where Help's topics point (`docs/user-guide.md`).
pub const GUIDE: &str =
    "https://github.com/pranavo72bex/Easy-Download-Manager/blob/main/docs/user-guide.md";
/// Where a person asks for help or reports a fault.
pub const SUPPORT: &str = "https://github.com/pranavo72bex/Easy-Download-Manager/issues";
/// The project's licence.
pub const LICENCE: &str = "https://github.com/pranavo72bex/Easy-Download-Manager/blob/main/LICENSE";
/// The project's privacy statement.
pub const PRIVACY: &str =
    "https://github.com/pranavo72bex/Easy-Download-Manager/blob/main/PRIVACY.md";
/// The project's code signing policy.
pub const SIGNING: &str =
    "https://github.com/pranavo72bex/Easy-Download-Manager#code-signing-policy";

/// Where the browser extension is listed for Microsoft Edge.
pub const EXTENSION_EDGE: &str =
    "https://microsoftedge.microsoft.com/addons/detail/ooafpfjpliofcdlnbdkjhonaoebcpnej";
/// Where the add-on is listed for Firefox.
pub const EXTENSION_FIREFOX: &str = "https://addons.mozilla.org/firefox/addon/dm-download-manager/";
/// Where the add-on is listed for Chrome.
pub const EXTENSION_CHROME: &str =
    "https://github.com/pranavo72bex/Easy-Download-Manager#chrome-brave-vivaldi-and-opera";

/// The browsers Options › Browser lists, each with its extension's page
/// and the browsers its extension speaks for, by the names the host knows.
pub fn extension_browsers() -> [(&'static str, &'static str, &'static [&'static str]); 3] {
    [
        ("Microsoft Edge", EXTENSION_EDGE, &["Microsoft Edge"]),
        ("Firefox", EXTENSION_FIREFOX, &["Firefox"]),
        (
            t("Chrome and others"),
            EXTENSION_CHROME,
            &[
                "Google Chrome",
                "Brave",
                "Vivaldi",
                "Opera",
                "Arc",
                "Chromium",
            ],
        ),
    ]
}

/// What About says of the update check, in the language in force, for the
/// EDM whose version is `running`.
pub fn update_words(update: &Update, running: &str) -> String {
    match update {
        Update::NotAsked => t("Not checked yet.").to_owned(),
        Update::Asking => t("Checking…").to_owned(),
        Update::Current => tf("This is the newest version ({}).", &[&running]),
        Update::Newer(v, Some(_)) => tf(
            "EDM {} is available (you have {}). Download its installer here.",
            &[v, &running],
        ),
        Update::Newer(v, None) => tf(
            "EDM {} is out (this is {}). It is on the project’s releases page.",
            &[v, &running],
        ),
        Update::Ready(version) => tf(
            "EDM {} is ready. It starts the next time you open EDM.",
            &[version],
        ),
        Update::NoRelease => tf("No newer release yet (you have {}).", &[&running]),
        // In plain words where EDM knows them (the raw
        // "error sending request for url (…)" offline).
        Update::Failed(why) => tf(
            "Couldn’t reach the update server: {}",
            &[&crate::format::reason(why).map(t).unwrap_or(why.as_str())],
        ),
    }
}

/// Help's topics, each a page of EDM's guide, by the words the menu gives
/// them.
pub fn guide_topics() -> [(&'static str, String); 3] {
    [
        (t("Tutorials"), GUIDE.to_string()),
        (
            t("Queues and the Scheduler"),
            format!("{GUIDE}#queues-and-the-scheduler"),
        ),
        (t("Grabber help"), format!("{GUIDE}#grabber")),
    ]
}

/// The step-by-step guides by task, as Help › How to… lists them: the menu's
/// words, and the name of the page EDM carries to open offline (`help::write_page`). The last,
/// the portable EDM on a USB stick, is Windows' alone.
pub fn task_guides() -> [(&'static str, &'static str); 7] {
    [
        (t("Your first download"), "first-download"),
        (t("Downloads from your browser"), "browser-downloads"),
        (t("Downloads overnight"), "overnight-downloads"),
        (t("Download a video"), "download-a-video"),
        (t("Stop now, finish later"), "resuming"),
        (t("Keep some speed for everything else"), "speed-limits"),
        (t("EDM on a USB stick"), "usb-stick"),
    ]
}

/// Tips about EDM, one shown at a time in Tip of the day.
pub fn tips() -> [&'static str; 8] {
    [
        t("Hold Alt while you click a link to leave that download with the browser."),
        t("Right-click a page and choose Download all links with EDM to pick from every link on it."),
        t("Downloads › Scheduler starts a queue at set hours, and can shut the computer down when it is done."),
        t("Move the mouse over a playing video and click Download video to choose a quality."),
        t("Drag a link from the browser onto EDM’s window to download it."),
        t("The Grabber lists the files a website links to, by type and size; save a search to run it again."),
        t("Options › Advanced › Network sets a speed limit and the number of attempts for a failed download."),
        t("Properties shows a finished file’s SHA-256 and checks it against a digest you were given."),
    ]
}

/// Where Help › Contact support goes: a new issue on the project's page, its text already
/// saying this EDM's version, system and language, for the person to finish and send or not.
/// Nothing leaves the computer unless they send it.
pub fn report_a_problem() -> String {
    report_link(
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        crate::i18n::code(),
    )
}

/// [`report_a_problem`]'s link for EDM `version` on `os` and `arch`, in language `language`:
/// a new issue whose text says those and leaves room for what happened. Only
/// those: no path, address, sign-in or download of the person's.
fn report_link(version: &str, os: &str, arch: &str, language: &str) -> String {
    let body = format!(
        "EDM {version} on {os} ({arch}), in {language}\n\nWhat happened:\n\n\nWhat I expected:\n\n"
    );
    let encode = |s: &str| url::form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>();
    format!("{SUPPORT}/new?body={}", encode(&body))
}

/// An email that tells someone about EDM, written in the person's own mail
/// program for them to send or not: nothing leaves the computer unless they
/// send it.
pub fn tell_a_friend() -> String {
    let subject = t("A free download manager");
    let body = tf("I use EDM to download files. It is free: {}", &[&SOURCE]);
    // Spaces as %20, which every mail program reads; `+` is a plus sign in a
    // mailto body.
    let encode = |s: &str| {
        url::form_urlencoded::byte_serialize(s.as_bytes())
            .collect::<String>()
            .replace('+', "%20")
    };
    format!("mailto:?subject={}&body={}", encode(subject), encode(&body))
}

/// Why a numbered series cannot be made, in the language in force.
pub fn series_error(e: edm_shell::lists::SeriesError) -> &'static str {
    use edm_shell::lists::SeriesError;
    match e {
        SeriesError::Star => t("The address needs exactly one * to fill in."),
        SeriesError::Backwards => t("The range runs backwards."),
        SeriesError::TooMany => t("Ten thousand addresses is more than a batch."),
        SeriesError::Ends => t("From and To must both be numbers, or both letters of one case."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use edm_shell::lists::{series, SeriesError};

    /// Each guide Help › How to… lists is a page EDM carries and writes offline, named once.
    #[test]
    fn every_task_guide_in_help_is_a_page_edm_carries() {
        let home = tempfile::tempdir().unwrap();
        let guides = task_guides();
        let names: std::collections::HashSet<_> = guides.iter().map(|(_, page)| page).collect();
        let words: std::collections::HashSet<_> = guides.iter().map(|(w, _)| w).collect();
        assert_eq!((names.len(), words.len()), (guides.len(), guides.len()));
        for (words, page) in guides {
            let path = crate::help::write_page(home.path(), page)
                .unwrap_or_else(|why| panic!("{words}: {why}"));
            assert!(
                std::fs::read_to_string(path).unwrap().contains("<ol>"),
                "{page}"
            );
        }
    }

    #[test]
    fn each_reason_a_series_cannot_be_made_is_said() {
        let said = |e| series_error(e).to_string();
        let all = [
            SeriesError::Star,
            SeriesError::Backwards,
            SeriesError::TooMany,
            SeriesError::Ends,
        ]
        .map(said);
        // Four reasons, four sentences.
        let distinct: std::collections::HashSet<_> = all.iter().collect();
        assert_eq!(distinct.len(), 4);
        assert!(all.iter().all(|s| s.ends_with('.')));
        // As the series reads them.
        let reason = |t: &str, f: &str, to: &str| series(t, f, to, 0).err().map(said);
        assert_eq!(reason("h/*", "1", "20000"), Some(all[2].clone()));
        assert_eq!(reason("h/*", "1", "b"), Some(all[3].clone()));
        assert_eq!(reason("h/*", "9", "1"), Some(all[1].clone()));
        assert_eq!(reason("h/x", "1", "2"), Some(all[0].clone()));
    }

    #[test]
    fn the_update_check_is_said_with_the_version_running() {
        assert_eq!(update_words(&Update::NotAsked, "1.0.0"), "Not checked yet.");
        assert_eq!(
            update_words(&Update::Current, "1.0.0"),
            "This is the newest version (1.0.0)."
        );
        assert_eq!(
            update_words(&Update::NoRelease, "1.0.0"),
            "No newer release yet (you have 1.0.0)."
        );
    }

    #[test]
    fn telling_a_friend_writes_an_email_and_sends_nothing() {
        let mail = tell_a_friend();
        assert!(mail.starts_with("mailto:?subject="));
        assert!(!mail.contains('+'));
        assert!(mail.contains("Easy-Download-Manager"));
    }
}

#[cfg(test)]
mod report_tests {
    use super::*;

    #[test]
    fn a_problems_report_starts_a_new_issue_saying_the_version_system_and_language() {
        let link = report_link("0.10.4", "macos", "aarch64", "fr");
        assert!(link.starts_with(&format!("{SUPPORT}/new?body=")), "{link}");
        let body: String = url::form_urlencoded::parse(link.split_once('?').unwrap().1.as_bytes())
            .find(|(k, _)| k == "body")
            .map(|(_, v)| v.into_owned())
            .unwrap();
        assert!(
            body.starts_with("EDM 0.10.4 on macos (aarch64), in fr\n"),
            "{body}"
        );
        assert!(body.contains("What happened:"));
    }
}
