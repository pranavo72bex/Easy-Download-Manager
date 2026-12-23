// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A staying connector's process: started, asked, watched and ended. One task holds it and does
//! what [`ConnectorSession::step`] says; [`Process`] is the way to that task.

use super::rpc::{self, Bad, Fault, Hello, Message, Notice, Request, Status, Welcome};
use super::session::{ConnectorSession, Do, Event};
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{
    AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, AsyncWriteExt as _, BufReader,
};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

/// How long `connector.hello` may take.
const HELLO: Duration = Duration::from_secs(5);
/// How long a request may go without a word.
const SILENCE: Duration = Duration::from_secs(120);
/// How long a cancelled request may take to end before the process is ended.
const GRACE: Duration = Duration::from_secs(5);
/// The longest log; then it is begun again.
const LONGEST_LOG: usize = 1024 * 1024;

/// Why a request has no result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// The connector said so.
    Said(Fault),
    /// Its program could not be started.
    NotStarted(String),
    /// It did not answer `connector.hello` as it should.
    BadHello,
    /// It ended before it answered.
    Ended,
    /// It said nothing for too long.
    Silent,
    /// It wrote a line that is no message.
    Rubbish(Bad),
}

struct Ask {
    number: u64,
    request: Request,
    said: mpsc::UnboundedSender<String>,
    answer: oneshot::Sender<Result<Value, Trouble>>,
}

enum Job {
    Ask(Ask),
    Cancel(u64),
}

/// A running connector. Letting it go closes its input and ends it.
pub struct Process {
    jobs: mpsc::UnboundedSender<Job>,
    next: std::sync::atomic::AtomicU64,
}

/// Cancels a request whose answer nobody waits for any more.
struct Cancel<'a>(&'a Process, u64);

impl Drop for Cancel<'_> {
    fn drop(&mut self) {
        let _ = self.0.jobs.send(Job::Cancel(self.1));
    }
}

impl Process {
    /// Starts `command` as the connector `id`, at most `max_inflight` requests at once. What it
    /// writes on standard error goes to `log`, how its rows stand to `statuses`.
    pub fn start(
        command: Command,
        id: &str,
        max_inflight: u32,
        hello: Hello,
        log: PathBuf,
        statuses: mpsc::UnboundedSender<Status>,
    ) -> Self {
        let (jobs, taken) = mpsc::unbounded_channel();
        let (session, _) = ConnectorSession::new(max_inflight).step(Event::Start);
        let keeper = Keeper {
            session,
            id: id.to_owned(),
            statuses,
            waiting: VecDeque::new(),
            out: HashMap::new(),
        };
        tokio::spawn(keeper.run(command, hello, log, taken));
        Self {
            jobs,
            next: std::sync::atomic::AtomicU64::new(1),
        }
    }

    /// Whether its process has ended, so another has to be started.
    pub fn ended(&self) -> bool {
        self.jobs.is_closed()
    }

    /// Asks it, and waits. Its words meanwhile go to `said`. Letting go of this cancels the request.
    pub async fn ask(
        &self,
        request: Request,
        said: mpsc::UnboundedSender<String>,
    ) -> Result<Value, Trouble> {
        let number = self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (answer, answered) = oneshot::channel();
        let ask = Ask {
            number,
            request,
            said,
            answer,
        };
        if self.jobs.send(Job::Ask(ask)).is_err() {
            return Err(Trouble::Ended);
        }
        let _cancel = Cancel(self, number);
        answered.await.unwrap_or(Err(Trouble::Ended))
    }
}

/// A request sent and not yet answered.
struct Out {
    said: mpsc::UnboundedSender<String>,
    /// None once it is cancelled or out of time.
    answer: Option<oneshot::Sender<Result<Value, Trouble>>>,
    until: Instant,
}

struct Keeper {
    session: ConnectorSession,
    id: String,
    statuses: mpsc::UnboundedSender<Status>,
    waiting: VecDeque<Ask>,
    out: HashMap<u64, Out>,
}

impl Keeper {
    async fn run(
        mut self,
        mut command: Command,
        hello: Hello,
        log: PathBuf,
        mut jobs: mpsc::UnboundedReceiver<Job>,
    ) {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        edm_net::no_window_async(&mut command);
        let why = match command.spawn() {
            Ok(mut child) => self.talk(&mut child, hello, &log, &mut jobs).await,
            Err(e) => Trouble::NotStarted(e.to_string()),
        };
        jobs.close();
        for out in self.out.into_values() {
            if let Some(answer) = out.answer {
                let _ = answer.send(Err(why.clone()));
            }
        }
        for ask in self.waiting {
            let _ = ask.answer.send(Err(why.clone()));
        }
        while let Some(job) = jobs.recv().await {
            if let Job::Ask(ask) = job {
                let _ = ask.answer.send(Err(why.clone()));
            }
        }
    }

    /// Talks to it until it ends or has to: why.
    async fn talk(
        &mut self,
        child: &mut Child,
        hello: Hello,
        log: &Path,
        jobs: &mut mpsc::UnboundedReceiver<Job>,
    ) -> Trouble {
        let (Some(mut input), Some(output), Some(errors)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Trouble::Ended;
        };
        tokio::spawn(keep_log(errors, log.to_owned()));
        let mut lines = read_lines(output);
        // Written by a task of its own: a connector that does not read must not stop the watch.
        let (write, mut to_write) = mpsc::unbounded_channel::<String>();
        tokio::spawn(async move {
            while let Some(line) = to_write.recv().await {
                if input.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
            }
        });
        let greeting = Message::Ask(0, Box::new(Request::Hello(hello)));
        match rpc::write_line(&greeting) {
            Ok(line) => drop(write.send(line)),
            Err(bad) => return Trouble::Rubbish(bad),
        }
        let mut greeted = Some(Instant::now() + HELLO);

        loop {
            let next = self.out.values().map(|o| o.until).chain(greeted).min();
            let alarm = async {
                match next {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                job = jobs.recv() => match job {
                    Some(Job::Ask(ask)) => self.waiting.push_back(ask),
                    Some(Job::Cancel(number)) => self.cancel(number, &write),
                    None => {
                        self.step(Event::Stop);
                        // The end of its input asks it to stop; then it is ended.
                        drop(write);
                        let _ = tokio::time::timeout(GRACE, child.wait()).await;
                        return Trouble::Ended;
                    }
                },
                line = lines.recv() => {
                    let Some(line) = line else {
                        self.step(Event::Exited);
                        return Trouble::Ended;
                    };
                    let known = |n| self.out.contains_key(&n) || (n == 0 && greeted.is_some());
                    let message = match line.and_then(|l| rpc::read_line(&l, known)) {
                        Ok(message) => message,
                        Err(bad) => return Trouble::Rubbish(bad),
                    };
                    match message {
                        Message::Answer(0, result) => {
                            if !self.welcomed(result) {
                                self.step(Event::HelloBad);
                                return Trouble::BadHello;
                            }
                            greeted = None;
                            self.step(Event::HelloOk);
                        }
                        Message::Answer(number, result) => self.answered(number, result),
                        Message::Notice(notice) => self.heard(notice),
                        Message::Ask(..) | Message::Cancel(_) => {
                            return Trouble::Rubbish(Bad::Shape("a request from a connector".into()));
                        }
                    }
                }
                () = alarm => {
                    if greeted.is_some() {
                        self.step(Event::HelloBad);
                        return Trouble::BadHello;
                    }
                    if !self.late(&write) {
                        return Trouble::Silent;
                    }
                }
            }
            self.send_waiting(&write);
        }
    }

    fn step(&mut self, event: Event) -> Do {
        let (next, act) = self.session.step(event);
        self.session = next;
        act
    }

    fn welcomed(&self, result: Result<Value, Fault>) -> bool {
        let welcome = result.ok().map(serde_json::from_value::<Welcome>);
        matches!(welcome, Some(Ok(w)) if w.protocol == rpc::PROTOCOL && w.id == self.id)
    }

    fn send_waiting(&mut self, write: &mpsc::UnboundedSender<String>) {
        while !self.waiting.is_empty() && self.step(Event::Send) == Do::SendRequest {
            let Some(ask) = self.waiting.pop_front() else {
                break;
            };
            match rpc::write_line(&Message::Ask(ask.number, Box::new(ask.request))) {
                Ok(line) => drop(write.send(line)),
                Err(bad) => {
                    self.step(Event::Ended);
                    let _ = ask.answer.send(Err(Trouble::Rubbish(bad)));
                    continue;
                }
            }
            let out = Out {
                said: ask.said,
                answer: Some(ask.answer),
                until: Instant::now() + SILENCE,
            };
            self.out.insert(ask.number, out);
        }
    }

    fn answered(&mut self, number: u64, result: Result<Value, Fault>) {
        if let Some(out) = self.out.remove(&number) {
            self.step(Event::Ended);
            if let Some(answer) = out.answer {
                let _ = answer.send(result.map_err(Trouble::Said));
            }
        }
    }

    fn heard(&mut self, notice: Notice) {
        match notice {
            Notice::Progress { id, said } => {
                let meant = self
                    .out
                    .iter_mut()
                    .filter(|(n, _)| id.is_none_or(|i| i == **n));
                for (_, out) in meant.filter(|(_, out)| out.answer.is_some()) {
                    out.until = Instant::now() + SILENCE;
                    let _ = out.said.send(said.clone());
                }
            }
            Notice::Status(status) => drop(self.statuses.send(status)),
        }
    }

    /// Tells it to stop one request, and gives it [`GRACE`] for that.
    fn cancel(&mut self, number: u64, write: &mpsc::UnboundedSender<String>) {
        self.waiting.retain(|ask| ask.number != number);
        if let Some(out) = self.out.get_mut(&number) {
            out.answer = None;
            out.until = Instant::now() + GRACE;
            if let Ok(line) = rpc::write_line(&Message::Cancel(number)) {
                let _ = write.send(line);
            }
        }
    }

    /// Fails what has been silent too long; false where a cancelled one did not end in time.
    fn late(&mut self, write: &mpsc::UnboundedSender<String>) -> bool {
        let now = Instant::now();
        let late = self.out.iter_mut().filter(|(_, out)| out.until <= now);
        let mut silent = Vec::new();
        for (number, out) in late {
            let Some(answer) = out.answer.take() else {
                return false;
            };
            let _ = answer.send(Err(Trouble::Silent));
            silent.push(*number);
        }
        for number in silent {
            self.cancel(number, write);
        }
        true
    }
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

/// Keeps what it writes on standard error; read to its end whatever happens to the file, as a
/// full pipe would stop the connector.
async fn keep_log(mut errors: impl AsyncRead + Unpin, path: PathBuf) {
    if let Some(folder) = path.parent() {
        let _ = tokio::fs::create_dir_all(folder).await;
    }
    let mut file = tokio::fs::File::create(&path).await.ok();
    let (mut buffer, mut kept) = (vec![0; 8192], 0);
    while let Ok(n @ 1..) = errors.read(&mut buffer).await {
        if kept + n > LONGEST_LOG {
            file = tokio::fs::File::create(&path).await.ok();
            kept = 0;
        }
        kept += n;
        if let Some(file) = &mut file {
            let _ = file.write_all(&buffer[..n]).await;
            let _ = file.flush().await;
        }
    }
}
