// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The clients YouTube's player is asked as: EDM's own, the served rules', and a signed-in browser
//! session's.

use super::*;

pub use edm_connector::reading::{PlayerClient, Served};

/// How the served rules say YouTube is asked, before EDM's own way.
static SERVED: std::sync::Mutex<Served> = std::sync::Mutex::new(Served {
    clients: Vec::new(),
    page_agent: String::new(),
    web_version: String::new(),
});

/// How the served rules (`rules.json`'s `youtube`) say YouTube is asked, in place of any before:
/// their clients in order before EDM's own, so a client YouTube stops answering is changed with
/// no new build.
pub fn set_served(served: Served) {
    *crate::lock(&SERVED) = served;
}

/// The browser YouTube's pages are asked as: the served rules', or EDM's own.
pub(super) fn page_agent() -> String {
    or_own(&crate::lock(&SERVED).page_agent, PAGE_AGENT)
}

/// The web client's version for `page`: the one it names, the served rules', or EDM's own.
pub(super) fn web_version(page: &str) -> String {
    client_version(page)
        .unwrap_or_else(|| or_own(&crate::lock(&SERVED).web_version, WEB_CLIENT_VERSION))
}

fn or_own(served: &str, own: &str) -> String {
    if served.is_empty() { own } else { served }.to_string()
}

/// The player scripts whose checks were not answered, by id, until EDM is told of them.
static UNSOLVED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// The id of the player script at `path` (`/s/player/<id>/…`), noted as one whose checks were
/// not answered, once.
pub(super) fn note_unsolved(path: Option<&str>) {
    let Some(player) = path
        .and_then(|p| p.strip_prefix("/s/player/"))
        .and_then(|p| p.split('/').next())
        .filter(|id| !id.is_empty())
    else {
        return;
    };
    let mut held = crate::lock(&UNSOLVED);
    if !held.iter().any(|seen| seen == player) {
        held.push(player.to_string());
    }
}

/// The player scripts noted since this was asked last.
pub fn take_unsolved_players() -> Vec<String> {
    std::mem::take(&mut *crate::lock(&UNSOLVED))
}

/// The TV client this reads with today: its answers carry plain addresses and want no
/// proof-of-origin token.
fn own_client() -> PlayerClient {
    PlayerClient {
        name: TV_CLIENT_NAME.into(),
        version: TV_CLIENT_VERSION.into(),
        id: TV_CLIENT_ID.into(),
        agent: TV_AGENT.into(),
        context: [
            ("deviceMake", "Samsung"),
            ("deviceModel", "UKS9800"),
            ("osName", "Tizen"),
            ("osVersion", "2.4.0"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .to_vec(),
    }
}

/// Every client to ask as, in order: the served ones, then EDM's own (once).
pub(super) fn player_clients() -> Vec<PlayerClient> {
    let mut all = crate::lock(&SERVED).clients.clone();
    let own = own_client();
    if !all
        .iter()
        .any(|c| c.name == own.name && c.version == own.version)
    {
        all.push(own);
    }
    all
}

/// The player's answer for video `id`, asked as each of `clients` in turn until one answers
/// with a video that plays, the last one's reason where none does: the turn `read_within`
/// takes, without the streams (which a client is also passed over for), for its tests.
#[cfg(test)]
pub(super) async fn ask_player(
    client: &reqwest::Client,
    origin: &str,
    id: &str,
    facts: &PageFacts,
    clients: &[PlayerClient],
) -> Result<Value, Error> {
    let mut failed = None;
    for asked_as in clients {
        match ask_player_as(client, origin, id, facts, asked_as).await {
            Ok(player) => return Ok(player),
            Err(e) => failed = Some(e),
        }
    }
    Err(failed.unwrap_or_else(|| Error::Internal("no client to ask YouTube's player as".into())))
}

/// The player's answer for video `id`, asked as `asked_as`; an error unless it plays.
#[cfg(test)]
async fn ask_player_as(
    client: &reqwest::Client,
    origin: &str,
    id: &str,
    facts: &PageFacts,
    asked_as: &PlayerClient,
) -> Result<Value, Error> {
    plays(player_answer(client, origin, id, facts, asked_as, None).await?)
}

/// The player's answer for video `id`, asked as `asked_as`, whatever it says of playing: with
/// the browser's `session` where one is given.
pub(super) async fn player_answer(
    client: &reqwest::Client,
    origin: &str,
    id: &str,
    facts: &PageFacts,
    asked_as: &PlayerClient,
    session: Option<&Session>,
) -> Result<Value, Error> {
    let mut who = serde_json::Map::new();
    for (key, value) in &asked_as.context {
        who.insert(key.clone(), Value::String(value.clone()));
    }
    for (key, value) in [
        ("clientName", &asked_as.name),
        ("clientVersion", &asked_as.version),
        ("userAgent", &asked_as.agent),
    ] {
        who.insert(key.into(), Value::String(value.clone()));
    }
    who.insert("hl".into(), json!("en"));
    who.insert("timeZone".into(), json!("UTC"));
    who.insert("utcOffsetMinutes".into(), json!(0));
    let body = json!({
        "context": {"client": who},
        "videoId": id,
        "playbackContext": {"contentPlaybackContext": {
            "html5Preference": "HTML5_PREF_WANTS",
            "signatureTimestamp": facts.sts,
        }},
        "contentCheckOk": true,
        "racyCheckOk": true,
    });
    let mut ask = client
        .post(format!("{origin}/youtubei/v1/player?prettyPrint=false"))
        .header(reqwest::header::USER_AGENT, &asked_as.agent)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header("X-Youtube-Client-Name", &asked_as.id)
        .header("X-Youtube-Client-Version", &asked_as.version);
    ask = match session {
        // As YouTube's web clients ask signed in: the session's cookies, and its hash made
        // for the web's origin, which the request says it is from.
        Some(session) => ask
            .header(reqwest::header::COOKIE, &session.cookie)
            .header(
                reqwest::header::AUTHORIZATION,
                sapisid_hash(&session.sapisid, WEB_ORIGIN, unix_now()),
            )
            .header("X-Goog-AuthUser", "0")
            .header("X-Origin", WEB_ORIGIN)
            .header(reqwest::header::ORIGIN, WEB_ORIGIN),
        None => ask.header(reqwest::header::ORIGIN, origin),
    };
    if let Some(visitor) = &facts.visitor {
        ask = ask.header("X-Goog-Visitor-Id", visitor);
    }
    let answer = crate::redirects::send(ask.body(body.to_string())).await?;
    let answered = text_capped(Error::refused_or(answer).await?, PAGE_MOST).await?;
    serde_json::from_str(&answered)
        .map_err(|e| Error::Internal(format!("the player API answered no JSON ({e})")))
}

/// The player's answer where it plays, else what YouTube says of why not.
pub(super) fn plays(player: Value) -> Result<Value, Error> {
    let status = player
        .pointer("/playabilityStatus/status")
        .and_then(Value::as_str)
        .unwrap_or("");
    if status != "OK" {
        let reason = player
            .pointer("/playabilityStatus/reason")
            .and_then(Value::as_str)
            .unwrap_or(status);
        return Err(Error::Internal(format!("YouTube says: {reason}")));
    }
    Ok(player)
}

/// Whether the player refuses for want of a sign-in: an age check, a private video, a
/// members-only one, or a plain "sign in".
pub(super) fn wants_sign_in(player: &Value) -> bool {
    let said = |at: &str| {
        player
            .pointer(at)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase()
    };
    let status = said("/playabilityStatus/status");
    let reason = said("/playabilityStatus/reason");
    matches!(
        status.as_str(),
        "login_required" | "age_check_required" | "age_verification_required"
    ) || (matches!(
        status.as_str(),
        "unplayable" | "error" | "content_check_required"
    ) && ["sign in", "members", "private", "age-restricted"]
        .iter()
        .any(|word| reason.contains(word)))
}

/// The `Authorization` YouTube's web clients send with a signed-in request: the time, and the
/// SHA-1 of the time, the session's `SAPISID` and the origin asked from.
pub(super) fn sapisid_hash(sapisid: &str, origin: &str, now: u64) -> String {
    use sha1::Digest;
    let digest = sha1::Sha1::digest(format!("{now} {sapisid} {origin}").as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("SAPISIDHASH {now}_{hex}")
}

/// Seconds since 1970, as a `SAPISIDHASH` is timed.
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The clients a video that wants a sign-in is asked as again with the browser's session: EDM's
/// own TV client, then the web client at the version the watch page names.
pub(super) fn signed_in_clients(page: &str) -> Vec<PlayerClient> {
    let web = PlayerClient {
        name: "WEB".into(),
        version: web_version(page),
        id: "1".into(),
        agent: page_agent(),
        context: Vec::new(),
    };
    vec![own_client(), web]
}
