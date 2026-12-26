// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The video or sound a web page carries, for any site: the connector `edm.video` reads the page
//! and names the file, and EDM fetches that as it does any address. Where that connector is off,
//! a page is a page.

use crate::connectors::rpc::{Fault, Hidden, Resolve, Resolved, NOT_MINE};
use crate::connectors::{self, Trouble, READS_PAGES};
use crate::cookies::SignIn;
use crate::download::{Finished, Options, Update};
use crate::videopage::{provider, Preview};
use crate::Error;
use serde_json::{json, Map};

tokio::task_local! {
    /// Set while media found on a page is fetched: what it answers is the file, never read as
    /// a page again (a player's file that answers with HTML is said, not followed round).
    static FROM_PAGE: ();
}

/// What the page at `url` carries, or its card where `card`; `None` where it has none, or nothing
/// is there to read it.
async fn asked(url: &str, proxy: Option<String>, card: bool) -> Result<Option<Resolved>, Error> {
    let settings = [("proxy", json!(proxy)), ("card", json!(card))];
    let ask = Resolve {
        url: url.into(),
        settings: Hidden(Map::from_iter(settings.map(|(k, v)| (k.to_owned(), v)))),
        quality: None,
        cookies: None,
        page: true,
    };
    match connectors::ask(READS_PAGES, ask).await {
        Ok(answer) => Ok(Some(answer)),
        Err((Trouble::NotOn(_) | Trouble::Said(Fault { code: NOT_MINE, .. }), _)) => Ok(None),
        Err((why, name)) => Err(provider::as_error(&why, &name)),
    }
}

/// The card of the page at `url`, where it gives one.
pub(crate) async fn card_at(url: &str, proxy: Option<String>) -> Option<Preview> {
    let Ok(Some(Resolved::Card(card))) = asked(url, proxy, true).await else {
        return None;
    };
    Some(Preview {
        title: card.title,
        site: card.site,
        seconds: card.seconds,
        thumbnail: card.thumbnail,
        picture: None,
    })
}

/// The media the page at `url` carries, downloaded as its player fetches it; `None` where the
/// page carries none (the engine then goes on as before).
pub(crate) async fn download_from(
    client: &reqwest::Client,
    url: &str,
    options: &Options,
    report: Option<tokio::sync::mpsc::Sender<Update>>,
) -> Result<Option<Finished>, Error> {
    if FROM_PAGE.try_with(|_| ()).is_ok() {
        return Ok(None);
    }
    let answer = asked(url, options.proxy_for(url), false).await?;
    let Some(Resolved::Targets(targets)) = answer else {
        return Ok(None);
    };
    let Some(media) = targets.into_iter().next() else {
        return Ok(None);
    };
    let sent = |name: &str| media.headers.0.get(name);
    let sign_in = sent("Cookie").and_then(|cookies| SignIn::new(&media.url, cookies));
    let options = Options {
        referrer: sent("Referer").cloned(),
        sign_in: options.sign_in.clone().or(sign_in),
        save_name: options.save_name.clone().or(media.filename),
        ..options.clone()
    };
    FROM_PAGE
        .scope(
            (),
            crate::download::once_more(client, &media.url, &options, report),
        )
        .await
        .map(Some)
}
