// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A failure in plain words: the reasons EDM knows, a retry's cause, and the
//! next step and button that go with them.

/// The common engine failures in plain words, by what their text holds
/// (lower case): the engine's own sentence where it has one, and a plain
/// one for what the network library says in its own terms ("error decoding
/// response body" is a connection cut mid-file). The first that matches
/// wins; anything else is shown as the engine said it.
/// Words, not a row's `FailKind`: what is reworded is mostly the network library's, the
/// system's and servers' own words, and the same rewording serves texts that carry no kind (a
/// stalled row's why, a retry's cause, a file error). It chooses only the words shown, and the
/// next step and button that go with them.
pub const REASONS: [(&[&str], &str); 37] = [
    // First: the failure text of a row waiting for a fresh address also names
    // the refusal that expired it (`edm_core::LINK_EXPIRED`).
    (
        &["edm is waiting for the browser to hand over a new one"],
        "this link has expired",
    ),
    // Second: a download waiting for the one network downloads are held to (edm-net's
    // `only_through`), before any of the words below its adapter's name may hold.
    (
        &["that downloads go only through"],
        "the network downloads go only through is not connected",
    ),
    (
        &[
            "error decoding response body",
            "error reading a body",
            "unexpected eof",
            "unexpected end of file",
            "connection reset",
            "connection closed before",
            "broken pipe",
            "the connection ended after",
            "incomplete message",
        ],
        "the connection dropped before the file was complete",
    ),
    (
        &["the server sent ", "bytes of a file it said was"],
        "the server sent only part of the file",
    ),
    (
        &["too many redirects"],
        "the site keeps redirecting in a loop, so the file can’t be reached",
    ),
    (
        &["the server's name could not be found"],
        "the site couldn’t be found",
    ),
    (
        &["the server refused the connection"],
        "the server refused the connection",
    ),
    (
        &["the server did not answer in time", "timed out"],
        "the server took too long to answer",
    ),
    // A certificate failure by its cause, as the TLS library names it; any
    // other cause is said as one that could not be checked, the next line.
    (
        &["certificate: expired"],
        "the site’s security certificate has expired, so EDM didn’t connect",
    ),
    (
        &["certificate: notvalidyet"],
        "the site’s security certificate isn’t valid yet, so EDM didn’t connect",
    ),
    (
        &["certificate: notvalidforname"],
        "the site’s security certificate is for another site, so EDM didn’t connect",
    ),
    (
        &["certificate: unknownissuer"],
        "the site’s security certificate is from an issuer EDM doesn’t trust, so EDM didn’t connect",
    ),
    (
        &["certificate"],
        "the site’s security certificate couldn’t be checked, so EDM didn’t connect",
    ),
    (
        &["cannot be reached (was its drive"],
        "its folder’s drive isn’t connected",
    ),
    (
        &["insecure (http)"],
        "the secure link led to an insecure one, where the file could be tampered with on the way, so EDM stopped",
    ),
    (
        &["copy-protected", "drm protected"],
        "this video is copy-protected (DRM), so only the site’s own player can play it",
    ),
    (
        &[
            "no space left",
            "os error 28",
            "disk full",
            // Windows' own words: its error numbers mean other things elsewhere.
            "not enough space on the disk",
        ],
        "the disk is full",
    ),
    (
        &["too large for this drive"],
        "the file is too big for this drive, which can’t hold files over 4 GB (FAT32)",
    ),
    (
        &["disk: permission denied", "disk: access is denied", "os error 13"],
        "EDM isn’t allowed to save in that folder",
    ),
    (
        &["the server answered 404", "the server answered 410"],
        "this link no longer works",
    ),
    (
        &["error decoding torrent", "this file is not a torrent"],
        "the file is not a torrent",
    ),
    (
        &["could not read the torrent file"],
        "the .torrent file couldn’t be read",
    ),
    // Raw engine text shown for these.
    (
        &["the server answered 401"],
        "the server wants you to sign in",
    ),
    (
        &[
            "socks error",
            "proxy connect",
            "error connecting to proxy",
            "proxy server",
        ],
        "the proxy couldn’t be reached",
    ),
    // A file's own errors, as `edm_core::file_error` words them.
    (&["it is not there"], "it is not there"),
    (
        &["edm is not allowed to use it"],
        "EDM is not allowed to use it",
    ),
    (
        &["something of that name is already there"],
        "something of that name is already there",
    ),
    // The server's own trouble, and its refusals, said as what to do: the
    // row read "the server answered 500 Internal Server Error for http://…".
    (
        &[
            "the server answered 500",
            "the server answered 502",
            "the server answered 503",
            "the server answered 504",
        ],
        "the server had a problem on its end",
    ),
    (
        &["the server answered 429"],
        "the site is busy and turning downloads away",
    ),
    (
        &["the server answered 403"],
        "the site wouldn’t give EDM the file",
    ),
    (
        &["video helper", "video tools"],
        "EDM couldn’t get ready for videos",
    ),
    (
        &[
            "that is a web page",
            "edm found no video",
        ],
        "EDM found no video on this page",
    ),
    (
        &["confirm you're not a bot", "sign in to confirm"],
        "the site wants to check you’re not a bot",
    ),
    (
        &[
            "video unavailable",
            "private video",
            "this video is not available",
            "has been removed",
            "not available in your country",
        ],
        "this video isn’t available",
    ),
    (
        &[
            "the player names no stream",
            "no stream at that quality",
            "the page names no player script",
            "the player api answered no json",
            "a stream with no address",
            "a cipher with no",
            "the signature was not solved",
            "the solver",
            "no javascript engine",
        ],
        VIDEO_NOT_GOT,
    ),
    (
        &["an encrypted stream edm cannot record"],
        "EDM can’t record this kind of encrypted stream",
    ),
    // Last: the specific failures above say more.
    (
        &["error sending request"],
        "the server couldn’t be reached",
    ),
];

/// What a video page that failed is said to be when nothing more
/// specific is known (`REASONS`).
pub const VIDEO_NOT_GOT: &str = "EDM couldn’t get the video from this page";

/// The video reader's own words for why it could not get a page's video, for
/// the status to say after [`VIDEO_NOT_GOT`]: its first line, without any
/// address (one may be signed), and short enough for a row. `None` for a
/// failure that said nothing.
pub fn video_said(raw: &str) -> Option<String> {
    let said = raw.lines().map(str::trim).find(|l| !l.is_empty())?;
    let said: String = said
        .split_whitespace()
        .filter(|word| !word.contains("://"))
        .collect::<Vec<_>>()
        .join(" ");
    let mut chars = said.chars();
    let short: String = chars.by_ref().take(120).collect();
    let said = if chars.next().is_some() {
        format!("{}…", short.trim_end())
    } else {
        short
    };
    (!said.is_empty()).then_some(said)
}

/// Why a download is being tried again, in two or three words that fit
/// the Status column beside the attempt: the server's own trouble, its
/// turning EDM away briefly, and the network failures `REASONS` names.
/// `None` for anything else, which is then not guessed at.
pub fn retry_cause(raw: &str) -> Option<&'static str> {
    let lower = raw.to_lowercase();
    if ["500", "502", "503", "504"]
        .iter()
        .any(|code| lower.starts_with(&format!("the server answered {code}")))
    {
        return Some("Server error");
    }
    if lower.starts_with("the server answered 429") {
        return Some("Too many requests");
    }
    match reason(raw)? {
        "the connection dropped before the file was complete" => Some("Connection dropped"),
        "the site couldn’t be found" => Some("Server not found"),
        "the server refused the connection" => Some("Connection refused"),
        "the server took too long to answer" => Some("No answer"),
        "the server couldn’t be reached" => Some("Server unreachable"),
        "the network downloads go only through is not connected" => Some("Waiting for the network"),
        _ => None,
    }
}

/// Each plain reason of [`REASONS`] in two or three words, for a row's Status cell; the whole
/// sentence is on hover and in Download details ("This server does not serve ranges hones…"
/// could not be read in the cell).
pub const SHORT_REASONS: [(&str, &str); 37] = [
    ("this link has expired", "Link expired"),
    ("the network downloads go only through is not connected", "Waiting for the network"),
    ("the connection dropped before the file was complete", "Connection dropped"),
    ("the server sent only part of the file", "Incomplete file"),
    ("the site keeps redirecting in a loop, so the file can’t be reached", "Redirect loop"),
    ("the site couldn’t be found", "Server not found"),
    ("the server refused the connection", "Connection refused"),
    ("the server took too long to answer", "No answer"),
    ("the site’s security certificate has expired, so EDM didn’t connect", "Certificate problem"),
    ("the site’s security certificate isn’t valid yet, so EDM didn’t connect", "Certificate problem"),
    ("the site’s security certificate is for another site, so EDM didn’t connect", "Certificate problem"),
    ("the site’s security certificate is from an issuer EDM doesn’t trust, so EDM didn’t connect", "Certificate problem"),
    ("the site’s security certificate couldn’t be checked, so EDM didn’t connect", "Certificate problem"),
    ("its folder’s drive isn’t connected", "Drive not connected"),
    ("the secure link led to an insecure one, where the file could be tampered with on the way, so EDM stopped", "Insecure link"),
    ("this video is copy-protected (DRM), so only the site’s own player can play it", "Copy-protected"),
    ("the disk is full", "Disk full"),
    ("the file is too big for this drive, which can’t hold files over 4 GB (FAT32)", "Too big for this drive"),
    ("EDM isn’t allowed to save in that folder", "Can’t save here"),
    ("this link no longer works", "Link no longer works"),
    ("the file is not a torrent", "Bad torrent file"),
    ("the .torrent file couldn’t be read", "Bad torrent file"),
    ("the server wants you to sign in", "Sign-in needed"),
    ("the proxy couldn’t be reached", "Proxy unreachable"),
    ("it is not there", "File missing"),
    ("EDM is not allowed to use it", "Access denied"),
    ("something of that name is already there", "Name taken"),
    ("the server had a problem on its end", "Server error"),
    ("the site is busy and turning downloads away", "Too many requests"),
    ("the site wouldn’t give EDM the file", "Access denied"),
    ("EDM couldn’t get ready for videos", "Couldn’t get video"),
    ("EDM found no video on this page", "No video found"),
    ("the site wants to check you’re not a bot", "Bot check needed"),
    ("this video isn’t available", "Video unavailable"),
    (VIDEO_NOT_GOT, "Couldn’t get video"),
    ("EDM can’t record this kind of encrypted stream", "Copy-protected"),
    ("the server couldn’t be reached", "Server unreachable"),
];

/// What a failure EDM has no plain words for says in a row: the engine's own on hover.
pub const SHORT_UNKNOWN: &str = "Download failed";

/// A failure in two or three words (English; the caller translates): [`SHORT_REASONS`] for
/// one EDM knows, [`SHORT_UNKNOWN`] for any other.
pub fn short_reason(raw: &str) -> &'static str {
    reason(raw)
        .and_then(|plain| SHORT_REASONS.iter().find(|(p, _)| *p == plain))
        .map_or(SHORT_UNKNOWN, |(_, short)| short)
}

/// Every word [`retry_cause`] can give, for the catalogs.
pub const RETRY_CAUSES: [&str; 8] = [
    "Server error",
    "Too many requests",
    "Connection dropped",
    "Server not found",
    "Connection refused",
    "No answer",
    "Server unreachable",
    "Waiting for the network",
];

/// A failure's plain reason, in English, if it is one EDM knows; see
/// `REASONS`.
///
/// Only the words of EDM and of its network library decide, never an
/// address or path quoted in them or what a server sent back after its
/// status: a 404 for `birth-certificate.pdf` was shown as a certificate
/// that could not be checked, and a body saying "timed out" as a timeout.
pub fn reason(raw: &str) -> Option<&'static str> {
    let said = raw.split(" — ").next().unwrap_or(raw);
    let lower = said
        .split_whitespace()
        .filter(|word| !word.contains('/') && !word.contains('\\'))
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        // The engine writes a typographic apostrophe (’) since 2026-11-27; a row failed before
        // has the keyboard's ('). The signs below are written with the keyboard's.
        .replace('\u{2019}', "'");
    REASONS
        .iter()
        .find(|(signs, _)| signs.iter().any(|sign| lower.contains(sign)))
        .map(|(_, plain)| *plain)
}

/// What a person can do about a failure, keyed by its plain words (`REASONS`): the row says
/// what happened in a few words, the details what to do, in one sentence or two (a failure was told
/// in several shapes, what to do often in the row's own sentence). A
/// failure with nothing to do but wait or look elsewhere (the disk's own words, a video's
/// copy protection) has none here.
pub const NEXT_STEPS: [(&str, &str); 29] = [
    (
        "the disk is full",
        "Free some space, or choose a folder on another drive (Options › Folders), then click Retry",
    ),
    (
        "this link no longer works",
        "Open the page it came from in your browser and download from there, which gives EDM a new link",
    ),
    (
        "the server refused the connection",
        "Check the address, or try again later. If a firewall or security program asks about EDM, allow it, then click Retry",
    ),
    (
        "the site keeps redirecting in a loop, so the file can’t be reached",
        "Open the page in your browser and download from there, which hands EDM the real link",
    ),
    (
        "something of that name is already there",
        "Choose another name or folder with Move/Rename, or remove the other file",
    ),
    (
        "the site’s security certificate couldn’t be checked, so EDM didn’t connect",
        "Check that the computer’s date and time are right, then click Retry",
    ),
    (
        "the site’s security certificate has expired, so EDM didn’t connect",
        "The site must renew it. If many sites say this, check the computer’s date and time",
    ),
    (
        "the site’s security certificate isn’t valid yet, so EDM didn’t connect",
        "Check that the computer’s date and time are right, then click Retry",
    ),
    (
        "the site’s security certificate is for another site, so EDM didn’t connect",
        "Check the address. On a public network someone may be in between: try another network",
    ),
    (
        "the site’s security certificate is from an issuer EDM doesn’t trust, so EDM didn’t connect",
        "A network that inspects traffic (at work or school) may be in between: try another network",
    ),
    (
        "this link has expired",
        "EDM is waiting for the browser to hand over a new one for the same file",
    ),
    (
        "the network downloads go only through is not connected",
        "EDM goes on when it is back",
    ),
    (
        "the connection dropped before the file was complete",
        "Try again",
    ),
    (
        "the server sent only part of the file",
        "Try again",
    ),
    (
        "the site couldn’t be found",
        "Check the address, and that you’re online",
    ),
    (
        "the server took too long to answer",
        "Try again in a moment",
    ),
    (
        "its folder’s drive isn’t connected",
        "Plug it back in, or choose another folder",
    ),
    (
        "the file is too big for this drive, which can’t hold files over 4 GB (FAT32)",
        "Choose a folder on another drive",
    ),
    (
        "EDM isn’t allowed to save in that folder",
        "Choose another folder",
    ),
    (
        "the .torrent file couldn’t be read",
        "It may be damaged",
    ),
    (
        "the server wants you to sign in",
        "Add the login in Properties › User name, or in Options › Sign-ins for the whole site",
    ),
    (
        "the proxy couldn’t be reached",
        "Check its address in Options › Advanced",
    ),
    (
        "the server had a problem on its end",
        "Try again later",
    ),
    (
        "the site is busy and turning downloads away",
        "Try again in a few minutes",
    ),
    (
        "the site wouldn’t give EDM the file",
        "It may need you to sign in (Properties › User name)",
    ),
    (
        "EDM couldn’t get ready for videos",
        "Check that you’re online, then click Retry",
    ),
    (
        "the site wants to check you’re not a bot",
        "Play the video in your browser, then use the Download video button on it",
    ),
    (
        "this video isn’t available",
        "It may be private, removed, or not shown in your country",
    ),
    (
        "the server couldn’t be reached",
        "Check that you’re online",
    ),
];

/// What the button beside Retry does for a failure, where its next step is one EDM can take
///: its words name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepButton {
    /// The disk is full: the download moved to a folder chosen, as the stalled bar does.
    ChooseFolder,
    /// The link no longer works: Update download link, for the new one.
    UpdateLink,
    /// The site redirects in a loop: the page the download came from, opened in the browser.
    OpenPage,
    /// Something of that name is there: Move/Rename.
    MoveRename,
}

impl StepButton {
    /// Every one, for the catalogs' check.
    pub const ALL: [StepButton; 4] = [
        StepButton::ChooseFolder,
        StepButton::UpdateLink,
        StepButton::OpenPage,
        StepButton::MoveRename,
    ];

    /// Its words, in English (look them up with `t`), as the menus and bars name the same.
    pub fn words(self) -> &'static str {
        match self {
            StepButton::ChooseFolder => "Choose another folder…",
            StepButton::UpdateLink => "Update download link",
            StepButton::OpenPage => "Open the page",
            StepButton::MoveRename => "Move/Rename",
        }
    }
}

/// The button a failure's window offers beside Retry, where its next step ([`next_step`]) is
/// one EDM can take; `None` where it is the person's alone (a firewall, the computer's clock).
pub fn step_button(raw: &str) -> Option<StepButton> {
    Some(match reason(raw)? {
        // Each failure whose step is another folder has the button that moves it there.
        "the disk is full"
        | "its folder’s drive isn’t connected"
        | "the file is too big for this drive, which can’t hold files over 4 GB (FAT32)"
        | "EDM isn’t allowed to save in that folder" => StepButton::ChooseFolder,
        "this link no longer works" => StepButton::UpdateLink,
        "the site keeps redirecting in a loop, so the file can’t be reached" => {
            StepButton::OpenPage
        }
        "something of that name is already there" => StepButton::MoveRename,
        _ => return None,
    })
}

/// A next step as a phone says it: Retry is tapped there, not clicked. The steps
/// that name no click are as the computer says them.
const PHONE_STEPS: [(&str, &str); 4] = [
    ("Free some space, or choose a folder on another drive (Options › Folders), then click Retry",
     "Free some space, or choose a folder on another drive (Options › Folders), then tap Retry"),
    ("Check the address, or try again later. If a firewall or security program asks about EDM, allow it, then click Retry",
     "Check the address, or try again later. If a firewall or security program asks about EDM, allow it, then tap Retry"),
    ("Check that the computer’s date and time are right, then click Retry",
     "Check that the computer’s date and time are right, then tap Retry"),
    ("Check that you’re online, then click Retry",
     "Check that you’re online, then tap Retry"),
];

/// `step` (one of [`NEXT_STEPS`]) as a phone says it.
pub fn on_a_phone(step: &'static str) -> &'static str {
    PHONE_STEPS
        .iter()
        .find(|(computer, _)| *computer == step)
        .map_or(step, |(_, phone)| *phone)
}

/// The next step for a failure, in English (look it up with `t`); `None`
/// where its plain words already say what to do, or are not known.
pub fn next_step(raw: &str) -> Option<&'static str> {
    let plain = reason(raw)?;
    NEXT_STEPS
        .iter()
        .find(|(said, _)| *said == plain)
        .map(|(_, step)| *step)
}
