// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A connector that comes with EDM as a function in EDM's own process: Android starts no
//! programs, and a test may do without one.

use super::command::{Held, Running};
use super::rpc::{Bad, Fault, Hello, Notice, Request, Resolve, Resolved};
use super::Trouble;
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use tokio::sync::mpsc;
use tokio::task::JoinSet;

/// Answers one request: what came up on the way, and the answer.
pub type Linked =
    fn(Request) -> Pin<Box<dyn Future<Output = (Vec<Notice>, Result<Value, Fault>)> + Send>>;

static LINKED: OnceLock<(&str, Linked)> = OnceLock::new();

/// From now on the connector `id` is `answer`, and no process is started for it. Set once.
pub fn set_linked(id: &'static str, answer: Linked) {
    let _ = LINKED.set((id, answer));
}

/// A connector that runs downloads: reads the messages a program would on its input, and says what
/// it would write, until the messages end.
pub type LinkedEngine = fn(
    mpsc::UnboundedReceiver<String>,
    mpsc::UnboundedSender<String>,
) -> Pin<Box<dyn Future<Output = ()> + Send>>;

static ENGINE: OnceLock<(&str, LinkedEngine)> = OnceLock::new();

/// As [`set_linked`], for one that runs downloads. Set once.
pub fn set_linked_engine(id: &'static str, engine: LinkedEngine) {
    let _ = ENGINE.set((id, engine));
}

pub(super) fn linked_engine(id: &str) -> Option<LinkedEngine> {
    ENGINE.get().filter(|(own, _)| *own == id).map(|l| l.1)
}

pub(super) fn start_engine(engine: LinkedEngine) -> Running {
    let (input, told) = mpsc::unbounded_channel();
    let (say, mut said) = mpsc::unbounded_channel::<String>();
    let (send, lines) = mpsc::channel(16);
    let mut task = JoinSet::new();
    task.spawn(engine(told, say));
    tokio::spawn(async move {
        while let Some(line) = said.recv().await {
            if send.send(Ok(line.into_bytes())).await.is_err() {
                break;
            }
        }
    });
    Running {
        held: Held::Linked(task),
        input,
        lines,
    }
}

pub(super) fn linked(id: &str) -> Option<Linked> {
    LINKED.get().filter(|(own, _)| *own == id).map(|l| l.1)
}

/// Asks `connector` what is behind a link, greeted first where there is a greeting.
pub(super) async fn ask_linked(
    connector: Linked,
    hello: Option<Hello>,
    ask: Resolve,
) -> Result<Resolved, Trouble> {
    if let Some(hello) = hello {
        connector(Request::Hello(hello))
            .await
            .1
            .map_err(Trouble::Said)?;
    }
    let served = Request::VideoClients(crate::youtube::served());
    let told = connector(served).await.1;
    told.map_err(Trouble::Said)?;
    let (notices, answer) = connector(Request::Resolve(ask)).await;
    for notice in notices {
        if let Notice::Unsolved { player } = notice {
            crate::youtube::note_unsolved(player);
        }
    }
    serde_json::from_value(answer.map_err(Trouble::Said)?)
        .map_err(|e| Trouble::Rubbish(Bad::Shape(e.to_string())))
}

/// Asks `connector` a request of one, greeting it first where there is a greeting; its answer.
pub(super) async fn ask_linked_request(
    connector: Linked,
    hello: Option<Hello>,
    request: Request,
) -> Result<Value, Trouble> {
    if let Some(hello) = hello {
        connector(Request::Hello(hello))
            .await
            .1
            .map_err(Trouble::Said)?;
    }
    connector(request).await.1.map_err(Trouble::Said)
}

/// Asks the connector `id` what is behind a link, wherever EDM is run: by the connectors in force,
/// or as it was linked in where there are none. Its name comes with what went wrong.
pub(crate) async fn ask(id: &str, ask: Resolve) -> Result<Resolved, (Trouble, String)> {
    if let Some(all) = super::Connectors::in_force() {
        let nowhere = tokio::sync::mpsc::unbounded_channel().0;
        return (all.call(id, ask, nowhere).await).map_err(|why| (why, all.name(id)));
    }
    let answer = match linked(id) {
        Some(connector) => ask_linked(connector, None, ask).await,
        None => Err(Trouble::NotOn(super::queue_item::Standing::Missing)),
    };
    answer.map_err(|why| (why, id.to_owned()))
}
