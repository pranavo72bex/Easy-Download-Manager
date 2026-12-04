// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A checksum file published beside a download (`EDM.zip.sha256`, `SHA256SUMS`), found and read
//! when no digest was typed, so a file a release page vouches for is checked without anyone
//! pasting its hash (gaps row F5).

use super::*;
use crate::checksum::Algorithm;

/// The most of a checksum file that is read: one digest is under 200 bytes, and a release's
/// list of every file's digest a few lines more. A longer list is read this far.
const MOST: usize = 8 * 1024;

/// How long the look for a checksum file may take in all: a server that never answers holds a
/// finished download this long at most, and then it is not checked.
const WAIT: Duration = Duration::from_secs(10);

/// The digest a checksum file beside `asked` publishes for the file, where one does; `None`
/// where none answers, none names the file, or the address is not one a file sits beside.
///
/// Only an `http(s)` address whose last segment names something and which has no query is
/// looked beside: `get.php?id=4` has no folder a checksum file could share. Each candidate is
/// one GET to the same server (`EDM.zip.sha256`, `.sha512`, `.sha1`, `.md5`, then `SHA256SUMS`
/// and `SHA512SUMS` in the same folder), one after another; what is not there is a quick 404 and
/// nothing is said of it. A checksum file that redirects is followed by EDM's rules
/// (`redirects`, which never lets a public address send EDM inside), and only to the server the
/// download itself was asked of or landed on.
pub(super) async fn published_beside(
    client: &reqwest::Client,
    asked: &str,
    landed: &str,
    saved_as: &str,
    options: &Options,
    at_once: usize,
) -> Option<Checksum> {
    let base = url::Url::parse(asked).ok()?;
    if !matches!(base.scheme(), "http" | "https") || base.query().is_some() {
        return None;
    }
    let last = base.path_segments()?.next_back()?.to_string();
    if last.is_empty() {
        return None;
    }
    let decoded = percent_encoding::percent_decode_str(&last)
        .decode_utf8_lossy()
        .into_owned();
    let names = [decoded.as_str(), saved_as];
    let servers: Vec<(Option<String>, Option<u16>)> = [asked, landed]
        .iter()
        .filter_map(|address| url::Url::parse(address).ok())
        .map(|address| server_of(&address))
        .collect();

    let mut file = base.clone();
    file.set_fragment(None);
    let beside = checksum::BESIDE.iter().map(|&(ending, algorithm)| {
        let mut address = file.clone();
        address.set_path(&format!("{}.{ending}", file.path()));
        (address, algorithm, true)
    });
    let lists = checksum::LISTS
        .iter()
        .filter_map(|&(list, algorithm)| Some((file.join(list).ok()?, algorithm, false)));
    let candidates: Vec<(url::Url, Algorithm, bool)> = beside
        .chain(lists)
        // A checksum file is asked for as a first hop, which no redirect rule judged.
        .filter(|(address, _, _)| !crate::redirects::named_inside(asked, address.as_str()))
        .collect();

    /* In order, `at_once` at a time, the first in order that names the file kept: one after
     * another, each a round trip after the file's last byte, the look cost 0.9 s over a 150 ms
     * line (`bench` latency, gaps row C0b). Never more at once than the connections the
     * download itself used, now idle (`at_once`), so a server's connection limit, or one a
     * person set for it, is not overrun for a file already fetched. */
    let looked = tokio::time::timeout(WAIT, async {
        for group in candidates.chunks(at_once.max(1)) {
            let asked = group.iter().map(|(address, algorithm, alone)| {
                ask_one(
                    client, address, *algorithm, *alone, &servers, options, &names,
                )
            });
            // The first in order that names the file, of the group asked together.
            if let Some(found) = futures_util::future::join_all(asked)
                .await
                .into_iter()
                .flatten()
                .next()
            {
                return Some(found);
            }
        }
        None
    })
    .await;
    looked.ok().flatten()
}

/// The digest one checksum file at `address` gives for the file, if it is one and names it.
async fn ask_one(
    client: &reqwest::Client,
    address: &url::Url,
    algorithm: Algorithm,
    alone: bool,
    servers: &[(Option<String>, Option<u16>)],
    options: &Options,
    names: &[&str],
) -> Option<Checksum> {
    let text = fetch_small(client, address.as_str(), alone, servers, options).await?;
    checksum::listed_for(&text, algorithm, names, alone)
}

/// A server as a redirect judges one: its host and its port.
fn server_of(address: &url::Url) -> (Option<String>, Option<u16>) {
    (
        address.host_str().map(str::to_ascii_lowercase),
        address.port_or_known_default(),
    )
}

/// The text of a small file at `address`, or `None` for anything else: an error status, a web
/// page, an answer from another server, a body sent compressed though it was asked for as it
/// is, or a file of one digest longer than [`MOST`]. A list longer than that is read that far.
async fn fetch_small(
    client: &reqwest::Client,
    address: &str,
    alone: bool,
    servers: &[(Option<String>, Option<u16>)],
    options: &Options,
) -> Option<String> {
    let request = get(
        client,
        address,
        options.referrer.as_deref(),
        options.sign_in.as_ref(),
    );
    let res = or_stop(
        &options.control,
        crate::auth::send(client, request, address),
    )
    .await
    .ok()?;
    if !res.status().is_success() || !servers.contains(&server_of(res.url())) {
        return None;
    }
    let header = |name| {
        res.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_ascii_lowercase)
    };
    if header(reqwest::header::CONTENT_TYPE).is_some_and(|t| t.contains("html"))
        || header(reqwest::header::CONTENT_ENCODING).is_some_and(|c| c != IDENTITY)
    {
        return None;
    }
    if alone && res.content_length().is_some_and(|n| n > MOST as u64) {
        return None;
    }
    let mut body = Vec::new();
    let mut chunks = res.bytes_stream();
    while let Some(chunk) = next_or_stop(&mut chunks, &options.control).await.ok()? {
        body.extend_from_slice(&chunk.ok()?);
        if body.len() > MOST {
            if alone {
                return None;
            }
            // Only whole lines: one cut short could name `EDM.zip` where it said `EDM.zip.asc`.
            body.truncate(MOST);
            let whole = body.iter().rposition(|&b| b == b'\n').unwrap_or(0);
            body.truncate(whole);
            break;
        }
    }
    if super::http::looks_like_html(&body) {
        return None;
    }
    Some(String::from_utf8_lossy(&body).into_owned())
}

/// The digest to check where none was typed and no Metalink gave one: the server's own word
/// for it, or a checksum file it publishes beside the file. Whether it came from beside.
pub(super) async fn checksum_beside(
    client: &reqwest::Client,
    url: &str,
    info: &Probe,
    options: &Options,
    mut checksum: Option<Checksum>,
    listed_mirrors: bool,
    at_once: usize,
) -> (Option<Checksum>, bool) {
    /* Nothing typed and no Metalink's: a checksum file the server publishes beside the file
     * (`EDM.zip.sha256`, `SHA256SUMS`) is the digest, checked as a typed one is (gaps row F5).
     * Not for a video caught from a page or a web page saved as one, which no release
     * vouches for. */
    let beside = checksum.is_none()
        && !listed_mirrors
        && !is_stream()
        && !options.media
        && !options.accept_page;
    /* The server's own word for the file's digest, where its answer gave one (`Repr-Digest`,
     * `Digest`, `Content-MD5`), is taken first under the same rules: it costs no request, and no
     * checksum file is then asked for (gaps row W19). A mismatch fails the file as a checksum
     * file's does; the row says nothing more of a match than a typed digest's. */
    let from_header = beside && info.digest.is_some();
    if from_header {
        checksum = info.digest.clone();
    } else if beside {
        // A pause or a cancel meanwhile ends the look with nothing found; the assembly below
        // honours it as it does any other.
        checksum = published_beside(
            client,
            url,
            &info.final_url,
            &info.filename,
            options,
            at_once,
        )
        .await;
    }
    let from_beside = beside && !from_header && checksum.is_some();
    (checksum, from_beside)
}

/// The endings a signature is published under beside a file: minisign's, then signify's.
const SIGNATURES: [&str; 2] = ["minisig", "sig"];

/// A signature published beside `asked` (`EDM.zip.minisig`, `EDM.zip.sig`), where one is there
/// and reads; `None` otherwise. Asked as a checksum file is: the same server, one request after
/// another, the look as short as the checksum file's.
async fn signature_beside(
    client: &reqwest::Client,
    asked: &str,
    landed: &str,
    options: &Options,
) -> Option<crate::signature::Signature> {
    let base = url::Url::parse(asked).ok()?;
    if !matches!(base.scheme(), "http" | "https")
        || base.query().is_some()
        || base.path_segments()?.next_back()?.is_empty()
    {
        return None;
    }
    let servers: Vec<(Option<String>, Option<u16>)> = [asked, landed]
        .iter()
        .filter_map(|address| url::Url::parse(address).ok())
        .map(|address| server_of(&address))
        .collect();
    let mut file = base;
    file.set_fragment(None);
    tokio::time::timeout(WAIT, async {
        for ending in SIGNATURES {
            let mut address = file.clone();
            address.set_path(&format!("{}.{ending}", file.path()));
            if crate::redirects::named_inside(asked, address.as_str()) {
                continue;
            }
            let Some(text) = fetch_small(client, address.as_str(), true, &servers, options).await
            else {
                continue;
            };
            if let Ok(signature) = crate::signature::Signature::parse(&text) {
                return Some(signature);
            }
        }
        None
    })
    .await
    .ok()
    .flatten()
}

/// A finished file checked against the signature published beside it, for a site the person
/// keeps a publisher's key for (`Options::signature_keys`, gaps row H4). Nothing is asked for a
/// site with no key, a stream or a page; a file with no signature beside it is let be (most
/// releases publish none). A signature that does not match the key kept, or does not match the
/// file, removes the file and fails the download, as a digest that does not match does.
pub(super) async fn check_signature_beside(
    client: &reqwest::Client,
    url: &str,
    info: &Probe,
    options: &Options,
    path: &Path,
) -> Result<(), Error> {
    if options.signature_keys.is_empty() || is_stream() || options.media || options.accept_page {
        return Ok(());
    }
    let host = category::host_of(url);
    let Some(kept) = options.signature_keys.iter().find(|k| k.covers(&host)) else {
        return Ok(());
    };
    let Some(signature) = signature_beside(client, url, &info.final_url, options).await else {
        return Ok(());
    };
    let (key, file) = (kept.key.clone(), path.to_path_buf());
    let found =
        tokio::task::spawn_blocking(move || crate::signature::check(&key, &signature, &file))
            .await
            .map_err(|e| Error::Internal(e.to_string()))?
            .map_err(|e| Error::Internal(format!("the signature could not be checked: {e}")))?;
    let why = match found {
        crate::signature::Outcome::Signed(_) => return Ok(()),
        crate::signature::Outcome::OtherKey => format!(
            "the signature beside the file is by another key than the one you keep for {}",
            kept.host
        ),
        crate::signature::Outcome::Bad => format!(
            "the file does not match the signature published beside it, made with the key you keep for {}",
            kept.host
        ),
    };
    // Known to be wrong: removed rather than left among the others.
    if let Err(io) = fs::remove_file(path).await {
        return Err(Error::Internal(format!(
            "{why}; and the file could not be removed from {}: {io}",
            path.display()
        )));
    }
    Err(Error::Internal(why))
}
