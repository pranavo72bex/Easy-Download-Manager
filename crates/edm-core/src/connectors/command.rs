// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! How a connector's program is started, for both forms: with what, in which folder, without EDM's
//! own variables, and with its secrets hidden in its log.

use super::process::Trouble;
use super::rpc::{self, Bad};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{
    AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, AsyncWriteExt as _, BufReader,
};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio::task::JoinSet;

/// The longest log; then it is begun again.
const LONGEST_LOG: usize = 1024 * 1024;
/// The longest line kept in a log.
const LONGEST_LOG_LINE: usize = 64 * 1024;

/// A connector's program, ready to start.
pub struct Program {
    /// What to run.
    pub command: Command,
    /// Where what it writes on standard error is kept.
    pub log: PathBuf,
    /// What must not be read in that log.
    pub secrets: Vec<String>,
}

/// A connector that runs: ended when `held` is let go.
pub(super) struct Running {
    pub held: Held,
    /// What it is told; letting this go is the end of its input.
    pub input: mpsc::UnboundedSender<String>,
    pub lines: mpsc::Receiver<Result<Vec<u8>, Bad>>,
}

/// What holds a running connector.
pub(super) enum Held {
    Program(Box<Child>),
    /// One linked in: a task of EDM's own.
    Linked(JoinSet<()>),
}

impl Held {
    /// Waits for it to end by itself.
    pub async fn wait(&mut self) {
        match self {
            Self::Program(child) => drop(child.wait().await),
            Self::Linked(task) => drop(task.join_next().await),
        }
    }
}

impl Program {
    pub(super) fn start(mut self) -> Result<Running, Trouble> {
        self.command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        edm_net::no_window_async(&mut self.command);
        let mut tries = 0;
        let mut child = loop {
            match self.command.spawn() {
                // Just installed: another program EDM starts at that moment holds the file as it
                // was written, until it runs itself (Linux). That is over in milliseconds.
                Err(e) if e.kind() == ErrorKind::ExecutableFileBusy && tries < 20 => {
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(5));
                }
                started => break started.map_err(|e| Trouble::NotStarted(e.to_string()))?,
            }
        };
        let (Some(mut stdin), Some(output), Some(errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(Trouble::Ended);
        };
        tokio::spawn(keep_log(errors, self.log, self.secrets));
        // Written by a task of its own: a connector that does not read must not stop the watch.
        let (input, mut to_write) = mpsc::unbounded_channel::<String>();
        tokio::spawn(async move {
            while let Some(line) = to_write.recv().await {
                if stdin.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
            }
        });
        Ok(Running {
            held: Held::Program(Box::new(child)),
            input,
            lines: read_lines(output),
        })
    }
}

/// How a person's own connector is started: `file` by what its name ends in, in `data`, its own
/// folder, which is made. `file` is a full path, as it is not started where EDM was.
pub fn command_for(file: &Path, data: &Path) -> Result<Command, Trouble> {
    let ending = file.extension().unwrap_or_default().to_ascii_lowercase();
    let mut command = match ending.to_str() {
        Some("py") if cfg!(windows) => {
            let mut command = Command::new(find("py.exe").ok_or(Trouble::Needs("Python 3"))?);
            command.arg("-3").arg(file);
            command
        }
        Some("py") => {
            let mut command = Command::new(find("python3").ok_or(Trouble::Needs("Python 3"))?);
            command.arg(file);
            command
        }
        Some("js") => {
            let node = if cfg!(windows) { "node.exe" } else { "node" };
            let mut command = Command::new(find(node).ok_or(Trouble::Needs("Node.js"))?);
            command.arg(file);
            command
        }
        _ => Command::new(file),
    };
    settle(&mut command, data)?;
    for name in crate::env::names_set() {
        command.env_remove(name);
    }
    Ok(command)
}

/// How the connector `id` that comes with EDM is started: `program`, or else EDM's own
/// again, in `data`. It is EDM, so it has EDM's variables.
pub(super) fn own_command(
    id: &str,
    program: Option<&Path>,
    data: &Path,
) -> Result<Command, Trouble> {
    let mut command = match program {
        Some(program) => Command::new(program),
        None => {
            let this = std::env::current_exe();
            Command::new(this.map_err(|e| Trouble::NotStarted(e.to_string()))?)
        }
    };
    command.args(["--connector", id]);
    settle(&mut command, data)?;
    Ok(command)
}

/// Has it run in `data`, which is made.
fn settle(command: &mut Command, data: &Path) -> Result<(), Trouble> {
    std::fs::create_dir_all(data).map_err(|e| Trouble::NotStarted(e.to_string()))?;
    command.current_dir(data);
    Ok(())
}

/// `program` in `PATH`, or where Homebrew and installers put one: a Mac app's `PATH` is short.
fn find(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from))
        .map(|folder| folder.join(program))
        .find(|file| file.is_absolute() && file.is_file())
}

/// Its lines, read apart: a half-read line would be lost where the watch turns to something else.
fn read_lines(
    output: impl AsyncRead + Unpin + Send + 'static,
) -> mpsc::Receiver<Result<Vec<u8>, Bad>> {
    let (send, lines) = mpsc::channel(16);
    tokio::spawn(async move {
        let mut output = BufReader::new(output);
        loop {
            let mut line = Vec::new();
            let most = rpc::LONGEST as u64 + 1;
            let read = (&mut output).take(most).read_until(b'\n', &mut line).await;
            let line = match read {
                Ok(0) | Err(_) => break,
                Ok(n) if n > rpc::LONGEST => Err(Bad::TooLong),
                Ok(_) => Ok(line),
            };
            let last = line.is_err();
            if send.send(line).await.is_err() || last {
                break;
            }
        }
    });
    lines
}

/// Keeps what it writes on standard error, line by line so that no secret is cut in two; read to
/// its end whatever happens to the file, as a full pipe would stop the connector.
async fn keep_log(errors: impl AsyncRead + Unpin, path: PathBuf, secrets: Vec<String>) {
    // The longest first: one may be a part of another.
    let mut secrets: Vec<&str> = secrets.iter().flat_map(|s| s.lines()).collect();
    secrets.retain(|s| !s.is_empty());
    secrets.sort_by_key(|s| std::cmp::Reverse(s.len()));
    if let Some(folder) = path.parent() {
        let _ = tokio::fs::create_dir_all(folder).await;
    }
    let mut file = tokio::fs::File::create(&path).await.ok();
    let mut errors = BufReader::new(errors);
    let (mut kept, mut within_long) = (0, false);
    loop {
        let mut line = Vec::new();
        let most = LONGEST_LOG_LINE as u64;
        match (&mut errors).take(most).read_until(b'\n', &mut line).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let whole = line.ends_with(b"\n") || line.len() < LONGEST_LOG_LINE;
        let rest = std::mem::replace(&mut within_long, !whole);
        if rest {
            continue;
        }
        let text = if whole {
            hide(&String::from_utf8_lossy(&line), &secrets)
        } else {
            "(a line over 64 KiB left out)\n".to_owned()
        };
        if kept + text.len() > LONGEST_LOG {
            file = tokio::fs::File::create(&path).await.ok();
            kept = 0;
        }
        kept += text.len();
        if let Some(file) = &mut file {
            let _ = file.write_all(text.as_bytes()).await;
            let _ = file.flush().await;
        }
    }
}

fn hide(line: &str, secrets: &[&str]) -> String {
    secrets
        .iter()
        .fold(line.to_owned(), |line, secret| line.replace(secret, "•••"))
}
