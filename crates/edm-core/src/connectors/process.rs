// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A staying connector's process: started, asked, watched and ended. One task holds it and does
//! what [`ConnectorSession::step`] says; [`Process`] is the way to that task.

use super::command::{Program, Running};
use super::linked::{start_engine, LinkedEngine};
use super::queue_item::Standing;
use super::row::Stands;
use super::rpc::{self, Bad, Fault, Hello, Message, Notice, Request, Welcome};
use super::session::{ConnectorSession, Do, Event};
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

/// How long `connector.hello` may take.
const HELLO: Duration = Duration::from_secs(5);
/// How long a request may go without a word.
pub(super) const SILENCE: Duration = Duration::from_secs(120);
/// How long it may have nothing to do before it is ended.
const IDLE: Duration = Duration::from_secs(60);
/// How long a cancelled request may take to end before the process is ended.
pub(super) const GRACE: Duration = Duration::from_secs(5);

/// Why a request has no result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// It is off, gone or broken, so it was not asked.
    NotOn(Standing),
    /// The connector said so.
    Said(Fault),
    /// It is a script, and what runs it is not on this computer.
    Needs(&'static str),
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

impl Trouble {
    /// What a person reads, where `name` is the connector's.
    pub fn words(&self, name: &str) -> String {
        match self {
            Self::Said(fault) => fault.message.clone(),
            Self::NotOn(Standing::Disabled) => format!("{name} is switched off"),
            Self::NotOn(Standing::Missing) => format!("{name} is not on this computer"),
            Self::NotOn(_) => format!("{name} keeps failing, so it is not started any more"),
            Self::Needs(what) => format!("{name} needs {what}, which is not on this computer"),
            Self::NotStarted(why) => format!("{name} could not be started: {why}"),
            Self::BadHello => format!("{name} did not greet EDM as a connector should"),
            Self::Ended => format!("{name} stopped without an answer"),
            Self::Silent => format!("{name} did not answer"),
            Self::Rubbish(Bad::TooLong) => format!("{name} wrote a line longer than 8 MiB"),
            Self::Rubbish(Bad::NotJson) => format!("{name} wrote a line that is not JSON"),
            Self::Rubbish(Bad::Shape(why)) => {
                format!("{name} wrote a line EDM does not understand: {why}")
            }
            Self::Rubbish(_) => format!("{name} wrote a line EDM does not understand"),
        }
    }
}

type Answered = oneshot::Receiver<Result<Value, Trouble>>;

struct Ask {
    number: u64,
    request: Request,
    said: mpsc::UnboundedSender<String>,
    answer: oneshot::Sender<Result<Value, Trouble>>,
    /// Where a site read tells how many pages and files it has found, where the asker watches.
    pages: Option<watch::Sender<(usize, usize)>>,
}

enum Job {
    /// EDM closes: it is ended, by force once so long has passed.
    End(Duration),
    Ask(Box<Ask>),
    Cancel(u64),
    /// How this row stands is told here from now on.
    Row(u64, watch::Sender<Stands>),
}

/// A running connector. Letting it go closes its input and ends it.
pub struct Process {
    jobs: mpsc::UnboundedSender<Job>,
    next: std::sync::atomic::AtomicU64,
    rested: Arc<AtomicBool>,
}

/// Cancels a request whose answer nobody waits for any more.
struct Cancel<'a>(&'a Process, u64);

impl Drop for Cancel<'_> {
    fn drop(&mut self) {
        let _ = self.0.jobs.send(Job::Cancel(self.1));
    }
}

impl Process {
    /// Starts `program` as the connector `id`, at most `max_inflight` requests at once.
    pub fn start(program: Program, id: &str, max_inflight: u32, hello: Hello) -> Self {
        Self::over(|| program.start(), id, max_inflight, hello)
    }

    /// The same for one linked in: no process is started, and all else is alike.
    pub(super) fn linked(engine: LinkedEngine, id: &str, max_inflight: u32, hello: Hello) -> Self {
        Self::over(move || Ok(start_engine(engine)), id, max_inflight, hello)
    }

    fn over(
        start: impl FnOnce() -> Result<Running, Trouble> + Send + 'static,
        id: &str,
        max_inflight: u32,
        hello: Hello,
    ) -> Self {
        let (jobs, taken) = mpsc::unbounded_channel();
        let (session, _) = ConnectorSession::new(max_inflight).step(Event::Start);
        let keeper = Keeper {
            session,
            id: id.to_owned(),
            rows: HashMap::new(),
            waiting: VecDeque::new(),
            out: HashMap::new(),
            rested: Arc::default(),
        };
        let rested = keeper.rested.clone();
        tokio::spawn(keeper.run(start, hello, taken));
        Self {
            jobs,
            next: std::sync::atomic::AtomicU64::new(1),
            rested,
        }
    }

    /// Asks it to stop, by the end of its input, and waits; ended by force after `within`.
    pub async fn end(&self, within: Duration) {
        let _ = self.jobs.send(Job::End(within));
        self.jobs.closed().await;
    }

    /// Whether its process has ended, so another has to be started.
    pub fn ended(&self) -> bool {
        self.jobs.is_closed()
    }

    /// Whether EDM ended it for want of work, which is no failure of its.
    pub fn rested(&self) -> bool {
        self.rested.load(Ordering::Acquire)
    }

    /// Asks it, and waits. Its words meanwhile go to `said`. Letting go of this cancels the request.
    pub async fn ask(
        &self,
        request: Request,
        said: mpsc::UnboundedSender<String>,
    ) -> Result<Value, Trouble> {
        let (number, answered) = self.send(request, said, None);
        let _cancel = Cancel(self, number);
        answered.await.unwrap_or(Err(Trouble::Ended))
    }

    /// Asks it, and waits, telling `pages` how many pages and files a site read has found. A
    /// [`Stopper`] stops it, and it still answers with what it had; letting go of the future
    /// cancels too.
    pub fn ask_stoppable<'a>(
        &'a self,
        request: Request,
        said: mpsc::UnboundedSender<String>,
        pages: Option<watch::Sender<(usize, usize)>>,
    ) -> (
        Stopper,
        impl std::future::Future<Output = Result<Value, Trouble>> + Send + 'a,
    ) {
        let (number, answered) = self.send(request, said, pages);
        let cancel = Cancel(self, number);
        let stopper = Stopper {
            jobs: self.jobs.clone(),
            number,
        };
        let future = async move {
            let _cancel = cancel;
            answered.await.unwrap_or(Err(Trouble::Ended))
        };
        (stopper, future)
    }

    /// Asks it, and does not wait.
    pub(super) fn tell(&self, request: Request) {
        self.send(request, mpsc::unbounded_channel().0, None);
    }

    fn send(
        &self,
        request: Request,
        said: mpsc::UnboundedSender<String>,
        pages: Option<watch::Sender<(usize, usize)>>,
    ) -> (u64, Answered) {
        let number = self.next.fetch_add(1, Ordering::Relaxed);
        let (answer, answered) = oneshot::channel();
        // Where it has ended this is dropped, and `answered` with it.
        let _ = self.jobs.send(Job::Ask(Box::new(Ask {
            number,
            request,
            said,
            answer,
            pages,
        })));
        (number, answered)
    }

    /// How the download `row` stands from now on; it is not idle until `row` is removed.
    pub(super) fn follow(&self, row: u64) -> watch::Receiver<Stands> {
        let (tell, stands) = watch::channel((Instant::now(), None));
        let _ = self.jobs.send(Job::Row(row, tell));
        stands
    }
}

/// A request sent and not yet answered.
struct Out {
    said: mpsc::UnboundedSender<String>,
    /// None once it is out of time; kept through a stop, which still answers.
    answer: Option<oneshot::Sender<Result<Value, Trouble>>>,
    until: Instant,
    /// Where a site read tells how many pages and files it has found.
    pages: Option<watch::Sender<(usize, usize)>>,
    /// It was told to stop and has [`GRACE`] to answer with what it had.
    stopping: bool,
}

/// Stops a request in a connector, which still answers with what it had.
#[derive(Clone)]
pub struct Stopper {
    jobs: mpsc::UnboundedSender<Job>,
    number: u64,
}

impl Stopper {
    /// Tells it to stop at its next page and answer with what it found.
    pub fn stop(&self) {
        let _ = self.jobs.send(Job::Cancel(self.number));
    }
}

struct Keeper {
    session: ConnectorSession,
    id: String,
    /// The downloads it runs.
    rows: HashMap<u64, watch::Sender<Stands>>,
    waiting: VecDeque<Ask>,
    out: HashMap<u64, Out>,
    rested: Arc<AtomicBool>,
}

impl Keeper {
    async fn run(
        mut self,
        start: impl FnOnce() -> Result<Running, Trouble> + Send,
        hello: Hello,
        mut jobs: mpsc::UnboundedReceiver<Job>,
    ) {
        let why = match start() {
            Ok(running) => self.talk(running, hello, &mut jobs).await,
            Err(why) => why,
        };
        jobs.close();
        self.rows.clear();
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
        running: Running,
        hello: Hello,
        jobs: &mut mpsc::UnboundedReceiver<Job>,
    ) -> Trouble {
        let Running {
            mut held,
            input: write,
            mut lines,
        } = running;
        let greeting = Message::Ask(0, Box::new(Request::Hello(hello)));
        match rpc::write_line(&greeting) {
            Ok(line) => drop(write.send(line)),
            Err(bad) => return Trouble::Rubbish(bad),
        }
        let mut greeted = Some(Instant::now() + HELLO);

        loop {
            let idle = greeted.is_none()
                && self.out.is_empty()
                && self.waiting.is_empty()
                && self.rows.is_empty();
            let rest = idle.then(|| Instant::now() + IDLE);
            let asked = self.out.values().map(|o| o.until);
            let next = asked.chain(greeted).chain(rest).min();
            let alarm = async {
                match next {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                job = jobs.recv() => match job {
                    Some(Job::Ask(ask)) => self.asked(*ask),
                    Some(Job::Row(row, tell)) => drop(self.rows.insert(row, tell)),
                    Some(Job::Cancel(number)) => self.cancel(number, &write),
                    end @ (None | Some(Job::End(_))) => {
                        let within = if let Some(Job::End(within)) = end { within } else { GRACE };
                        self.step(Event::Stop);
                        // The end of its input asks it to stop; then it is ended.
                        drop(write);
                        let _ = tokio::time::timeout(within, held.wait()).await;
                        return Trouble::Ended;
                    }
                },
                line = lines.recv() => {
                    let Some(line) = line else {
                        self.step(Event::Exited);
                        return Trouble::Ended;
                    };
                    let known = |n| self.out.contains_key(&n) || (n == 0 && greeted.is_some());
                    let message = match line.and_then(|l| rpc::read_line(&l, &known)) {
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
                    if idle {
                        self.rested.store(true, Ordering::Release);
                        // Whoever asks from here on is not asked of it, but of another.
                        jobs.close();
                        self.step(Event::Stop);
                        drop(write);
                        let _ = tokio::time::timeout(GRACE, held.wait()).await;
                        return Trouble::Ended;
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
        matches!(welcome, Some(Ok(w)) if rpc::TAKEN.contains(&w.protocol) && w.id == self.id)
    }

    /// A row is removed once: one let go of after that is not asked of it again.
    fn asked(&mut self, ask: Ask) {
        if let Request::Remove { row, .. } = &ask.request {
            if self.rows.remove(row).is_none() {
                return;
            }
        }
        self.waiting.push_back(ask);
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
                pages: ask.pages,
                stopping: false,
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
            Notice::Pages { id, pages, files } => {
                let meant = self
                    .out
                    .iter_mut()
                    .filter(|(n, _)| id.is_none_or(|i| i == **n));
                for (_, out) in meant {
                    out.until = Instant::now() + SILENCE;
                    if let Some(tell) = &out.pages {
                        tell.send_replace((pages, files));
                    }
                }
            }
            Notice::Status(status) => {
                if let Some(row) = self.rows.get(&status.row) {
                    row.send_replace((Instant::now(), Some(status)));
                }
            }
            Notice::Unsolved { player } => {
                if self.id == super::READS_PAGES {
                    crate::youtube::note_unsolved(player);
                }
            }
        }
    }

    /// Tells it to stop one request, and gives it [`GRACE`] for that. Its answer is kept: a site
    /// read answers with what it had when it was stopped.
    fn cancel(&mut self, number: u64, write: &mpsc::UnboundedSender<String>) {
        self.waiting.retain(|ask| ask.number != number);
        if let Some(out) = self.out.get_mut(&number) {
            if out.stopping {
                return;
            }
            out.stopping = true;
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
            if out.stopping {
                return false;
            }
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
