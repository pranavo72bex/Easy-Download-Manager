// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A row whose link a connector takes: the connector says which file it is, and EDM fetches that.
//! Asked at each run, as such addresses expire.

use super::rpc::{Fault, Hidden, Resolve, Resolved, Target, NOT_MINE};
use super::Trouble;
use crate::cookies::SignIn;
use crate::download::{Options, Update};
use crate::Error;
use std::sync::Arc;
use tokio::sync::mpsc;

#[cfg(test)]
mod tests;

/// The connector that takes `url`, and those it is one of.
fn taker<'a>(url: &str, options: &'a Options) -> Option<(&'a Arc<super::Connectors>, String)> {
    let all = options.connectors.as_ref()?;
    let sign_in = options.sign_in.as_ref();
    // A form's answer comes from its form alone, which no connector is given.
    if sign_in.is_some_and(|s| s.post_for(url).is_some()) {
        return None;
    }
    let id = options
        .connector
        .clone()
        // A page is read where its download begins (`videopage`), not here as well.
        .or_else(|| all.route(url).filter(|id| id != super::READS_PAGES))?;
    Some((all, id))
}

/// The connector that fetches `url` itself, where one does.
pub(crate) fn runs<'a>(
    url: &str,
    options: &'a Options,
) -> Option<(&'a Arc<super::Connectors>, String)> {
    taker(url, options).filter(|(all, id)| all.runs(id))
}

/// The address to fetch in place of `url`, and with what; none, and EDM fetches `url` itself. The
/// connector's words meanwhile go to `report`; a pause or a cancel ends the asking.
pub(crate) async fn resolved(
    url: &str,
    options: &Options,
    report: &Option<mpsc::Sender<Update>>,
) -> Result<Option<(String, Options)>, Error> {
    let Some((all, id)) = taker(url, options).filter(|(all, id)| !all.runs(id)) else {
        return Ok(None);
    };
    let sign_in = options.sign_in.as_ref();
    let (say, words) = mpsc::unbounded_channel();
    let asked = async {
        let mut ask = Resolve {
            url: url.to_owned(),
            settings: Hidden::default(),
            quality: options.picked.clone(),
            cookies: crate::cookies::header_with(sign_in, url).map(Hidden),
            page: false,
        };
        let answer = all.call(&id, ask.clone(), say.clone()).await;
        let Ok(Resolved::Choices(choices)) = &answer else {
            return Ok(answer);
        };
        // Nobody chose: the first, which the connector put there.
        ask.quality = choices.first().map(|c| c.id.clone());
        Ok(all.call(&id, ask, say.clone()).await)
    };
    let answer = telling(options, report, asked, words).await?;
    let gone = || Error::Internal(format!("{} no longer names this file", all.name(&id)));
    match answer {
        Ok(Resolved::Targets(mut targets)) => {
            if let (None, Some(report)) = (&options.connector, report) {
                let names = targets.iter().map(|t| t.filename.clone()).collect();
                let connector = id.clone();
                let _ = report.send(Update::Targets { connector, names }).await;
            }
            let at = options.target.unwrap_or(0) as usize;
            if at >= targets.len() {
                return Err(gone());
            }
            Ok(Some(instead(targets.swap_remove(at), options)))
        }
        Ok(Resolved::Choices(_)) => Err(Error::Internal(format!(
            "{} asks to choose again after a choice",
            all.name(&id)
        ))),
        // Not for a row it named the file of: the link itself is another file.
        Ok(Resolved::Reading(_) | Resolved::Card(_))
        | Err(Trouble::Said(Fault { code: NOT_MINE, .. }))
            if options.connector.is_none() =>
        {
            Ok(None)
        }
        Ok(Resolved::Reading(_) | Resolved::Card(_)) => Err(gone()),
        Err(why) => Err(Error::Internal(why.words(&all.name(&id)))),
    }
}

/// Waits for `ask`, a connector's `words` meanwhile in the row's note; a pause or a cancel ends it.
pub(crate) async fn telling<T>(
    options: &Options,
    report: &Option<mpsc::Sender<Update>>,
    ask: impl std::future::Future<Output = Result<T, Error>>,
    mut words: mpsc::UnboundedReceiver<String>,
) -> Result<T, Error> {
    let ask = crate::download::or_stop(&options.control, ask);
    tokio::pin!(ask);
    let mut spoke = false;
    let answer = loop {
        tokio::select! {
            biased;
            Some(said) = words.recv() => {
                spoke = true;
                note(report, said).await;
            }
            answer = &mut ask => break answer,
        }
    };
    if spoke {
        note(report, String::new()).await;
    }
    answer
}

async fn note(report: &Option<mpsc::Sender<Update>>, said: String) {
    if let Some(report) = report {
        let _ = report.send(Update::Note(said)).await;
    }
}

/// `target`'s address, and `options` made its own: its headers over the row's, which still go to
/// the row's own server alone, and its name where a person gave none.
fn instead(target: Target, options: &Options) -> (String, Options) {
    let url = target.url;
    let mut headers: Vec<(String, String)> = target.headers.0.into_iter().collect();
    let mut take = |name: &str| {
        let at = headers
            .iter()
            .position(|(n, _)| n.trim().eq_ignore_ascii_case(name))?;
        Some(headers.swap_remove(at).1)
    };
    let referrer = take("referer").or_else(|| options.referrer.clone());
    let mut cookie = take("cookie");
    if let Some(row) = &options.sign_in {
        cookie = cookie.or_else(|| row.for_url(&url).map(str::to_owned));
        let agent = row.agent().map(|a| ("User-Agent".into(), a.to_owned()));
        for (name, value) in row.headers_for(&url).iter().cloned().chain(agent) {
            if !headers
                .iter()
                .any(|(n, _)| n.trim().eq_ignore_ascii_case(&name))
            {
                headers.push((name, value));
            }
        }
    }
    // A torrent it named is EDM's own to fetch, whoever else takes such links.
    let torrent = crate::torrent::is_torrent(&url);
    let options = Options {
        sign_in: SignIn::with_headers(&url, &cookie.unwrap_or_default(), &headers),
        referrer,
        sound: target.audio_track_url,
        save_name: options.save_name.clone().or(target.filename),
        connectors: options.connectors.clone().filter(|_| torrent),
        connector: torrent.then(|| super::RUNS_TORRENTS.to_owned()),
        // The file it named, whatever it is: a web page too.
        media: false,
        ..options.clone()
    };
    (url, options)
}
