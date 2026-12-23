// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The short form: the connector is started for one link, and ends when it has answered.

use super::command::{Program, Running};
use super::process::{Trouble, GRACE, SILENCE};
use super::rpc::{self, Fault, Resolve, Resolved, Short};
use tokio::io::AsyncWriteExt as _;
use tokio::sync::mpsc;

/// Asks `program` what is behind a link. Its words meanwhile go to `said`. Letting go of this ends
/// the program.
pub async fn ask_once(
    program: Program,
    ask: &Resolve,
    said: mpsc::UnboundedSender<String>,
) -> Result<Resolved, Trouble> {
    let line = rpc::write_short(ask).map_err(Trouble::Rubbish)?;
    let Running {
        mut child,
        mut input,
        mut lines,
    } = program.start()?;
    // Written by a task of its own: one that answers without reading must not be waited for.
    tokio::spawn(async move {
        let _ = input.write_all(line.as_bytes()).await;
    });
    let answer = loop {
        let line = match tokio::time::timeout(SILENCE, lines.recv()).await {
            Ok(Some(line)) => line.and_then(|l| rpc::read_short(&l)),
            Ok(None) => return Err(Trouble::Ended),
            Err(_) => return Err(Trouble::Silent),
        };
        match line.map_err(Trouble::Rubbish)? {
            Short::Said(words) => drop(said.send(words)),
            Short::Targets(all) => break Ok(Resolved::Targets(all)),
            Short::Choices(all) => break Ok(Resolved::Choices(all)),
            Short::Error(message) => {
                let code = rpc::FAILED;
                break Err(Trouble::Said(Fault { code, message }));
            }
        }
    };
    // It may have something to put away; nobody waits for that.
    tokio::spawn(async move { tokio::time::timeout(GRACE, child.wait()).await });
    answer
}
