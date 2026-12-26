// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The short form: the connector is started for one link, and ends when it has answered.

use super::command::{Program, Running};
use super::process::{Trouble, GRACE, SILENCE};
use super::rpc::{self, Fault, Finished, Resolve, Resolved, Short};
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
        mut held,
        input,
        mut lines,
    } = program.start()?;
    let _ = input.send(line);
    drop(input);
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
    tokio::spawn(async move { tokio::time::timeout(GRACE, held.wait()).await });
    answer
}

/// Tells `program` of a finished download, and waits until it has ended or says what went wrong.
/// Letting go of this ends the program.
pub(super) async fn tell_once(program: Program, done: &Finished) -> Result<(), Trouble> {
    let line = rpc::write_short(done).map_err(Trouble::Rubbish)?;
    let Running {
        mut held,
        input,
        mut lines,
    } = program.start()?;
    let _ = input.send(line);
    drop(input);
    loop {
        match tokio::time::timeout(SILENCE, lines.recv()).await {
            // It need not answer, so what else it prints is only a sign that it goes on.
            Ok(Some(line)) => {
                if let Ok(Short::Error(message)) = line.and_then(|l| rpc::read_short(&l)) {
                    let code = rpc::FAILED;
                    return Err(Trouble::Said(Fault { code, message }));
                }
            }
            Ok(None) => break,
            Err(_) => return Err(Trouble::Silent),
        }
    }
    let _ = tokio::time::timeout(GRACE, held.wait()).await;
    Ok(())
}
