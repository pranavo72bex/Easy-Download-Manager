// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The one place that knows which connectors there are, which are on and in what order. It starts
//! one when a link first needs it.

use super::command::own_command;
use super::linked::{ask_linked, ask_linked_request, linked, linked_engine, Linked};
use super::manifest::Mode;
use super::once::tell_once;
use super::process::{Process, Stopper, Trouble};
use super::queue_item::Standing;
use super::resolved::checked;
use super::router::{route_url, Connector};
use super::rpc::{
    Copied, CopyAsk, CrawlAsk, Crawled, Fault, Finished, FinishedFile, Hello, Hidden, Request,
    Resolve, Resolved, Start, Started, FAILED,
};
use super::settings::{Value, Values};
use super::{ask_once, command_for, Found, Program, Row};
use crate::paths::CONNECTORS;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;
use tokio::sync::{mpsc, watch, Semaphore};
use tokio::time::Instant;

/// So many ends within [`WITHIN`], and it is not started again by itself.
const ENDS: usize = 3;
const WITHIN: Duration = Duration::from_secs(60);

/// A connector with what a person chose for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Chosen {
    /// The connector.
    pub found: Found,
    /// Whether it is switched on.
    pub enabled: bool,
    /// Whether a person lets it have the site's cookies, which its manifest has to ask for too.
    pub cookies: bool,
    /// Whether a person lets it know of each finished download, which its manifest has to ask for
    /// too.
    pub finished: bool,
    /// Its settings, checked.
    pub settings: Values,
    /// Its place in the person's order, from 0.
    pub place: Option<u16>,
}

struct Slot {
    chosen: Chosen,
    process: Option<Arc<Process>>,
    /// How many of the short form may run at once.
    turns: Arc<Semaphore>,
    ends: Vec<Instant>,
}

impl Slot {
    fn new(chosen: Chosen) -> Self {
        let turns = chosen.found.manifest.as_ref().map_or(1, |m| m.max_inflight);
        Self {
            chosen,
            process: None,
            turns: Arc::new(Semaphore::new(turns as usize)),
            ends: Vec::new(),
        }
    }

    fn standing(&self) -> Standing {
        if !self.chosen.enabled {
            Standing::Disabled
        } else if self.chosen.found.manifest.is_err() || self.ends.len() >= ENDS {
            Standing::Broken
        } else {
            Standing::Active
        }
    }

    /// Whether it asks to be told of each finished download, and may be.
    fn is_told(&self) -> bool {
        let asks = |m: &super::manifest::Manifest| m.wants_finished();
        self.chosen.finished && self.chosen.found.manifest.as_ref().is_ok_and(asks)
    }

    /// Counts an end. Once broken it stays so until a person has it tried again.
    fn ended(&mut self) {
        if self.ends.len() < ENDS {
            self.ends.retain(|at| at.elapsed() < WITHIN);
            self.ends.push(Instant::now());
        }
    }

    /// Ends what runs of it, by force after `within`.
    async fn end(self, within: Duration) {
        if let Some(process) = self.process {
            process.end(within).await;
        }
        // Every turn is back when none of the short form runs.
        let turns = self.chosen.found.manifest.map_or(1, |m| m.max_inflight);
        let _ = tokio::time::timeout(within, self.turns.acquire_many(turns)).await;
    }

    /// Lets go of its process where that has ended.
    fn look(&mut self) {
        if self.process.as_ref().is_some_and(|p| p.ended()) {
            let rested = self.process.take().is_some_and(|p| p.rested());
            if !rested {
                self.ended();
            }
        }
    }
}

/// How a trial of a connector went ([`Connectors::try_link`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Tried {
    /// What it answered, or in words what went wrong.
    pub answer: Result<Resolved, String>,
    /// Whether its manifest takes the link.
    pub takes: bool,
    /// The last lines of its log.
    pub log: Vec<String>,
}

/// So many lines of its log a trial shows.
const LOG_LINES: usize = 20;
/// How long its last words may take to reach its log once it has ended.
const LOG_LAG: Duration = Duration::from_millis(300);

/// The connectors asked where no row names any: for a list of qualities, or a playlist.
static IN_FORCE: Mutex<Weak<Connectors>> = Mutex::new(Weak::new());

/// Every connector on this computer.
pub struct Connectors {
    home: PathBuf,
    /// What is started for one that comes with EDM; none is EDM's own program.
    own_program: Option<PathBuf>,
    hello: Mutex<Hello>,
    slots: Mutex<HashMap<String, Slot>>,
    closing: watch::Sender<bool>,
}

impl std::fmt::Debug for Connectors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Connectors")
    }
}

/// What a call goes to.
enum Way {
    Stays(Arc<Process>),
    Once(Box<Program>, Arc<Semaphore>),
    Linked(Linked, Box<Hello>),
}

/// What `way` fills into a request from the connector's settings.
enum Fill<'a> {
    Nothing,
    Resolve(&'a mut Resolve),
    Crawl(&'a mut CrawlAsk),
    Copy(&'a mut CopyAsk),
}

impl Connectors {
    /// None yet: [`Self::set`] says which. `home` is EDM's; each is greeted with `hello`, its own
    /// data folder filled in.
    pub fn new(home: PathBuf, hello: Hello) -> Self {
        Self {
            home,
            own_program: None,
            hello: Mutex::new(hello),
            slots: Mutex::default(),
            closing: watch::Sender::new(false),
        }
    }

    /// Starts `program` for those that come with EDM, where this process is not EDM's own (a test).
    pub fn with_own_program(self, program: PathBuf) -> Self {
        Self {
            own_program: Some(program),
            ..self
        }
    }

    /// Has these asked wherever no row names any, for as long as they are held.
    pub fn put_in_force(self: &Arc<Self>) {
        *crate::lock(&IN_FORCE) = Arc::downgrade(self);
    }

    pub(super) fn in_force() -> Option<Arc<Self>> {
        crate::lock(&IN_FORCE).upgrade()
    }

    /// Takes what is there and what was chosen now. One that changed begins afresh: its process
    /// ends when what it was asked is answered.
    pub fn set(&self, all: Vec<Chosen>) {
        let mut slots = self.slots();
        let mut before = std::mem::take(&mut *slots);
        for chosen in all {
            let id = chosen.found.id.clone();
            let slot = match before.remove(&id) {
                Some(slot) if slot.chosen == chosen => slot,
                _ => Slot::new(chosen),
            };
            slots.insert(id, slot);
        }
    }

    /// Greets them with `hello` from now on. Where it changed, those that run begin afresh.
    pub fn greet(&self, hello: Hello) {
        let mut slots = self.slots();
        let mut before = crate::lock(&self.hello);
        if *before != hello {
            *before = hello;
            for slot in slots.values_mut() {
                slot.process = None;
            }
        }
    }

    /// Ends every one of them, by force after `within`; none is started after it.
    pub async fn close(&self, within: Duration) {
        let all = std::mem::take(&mut *self.slots());
        self.closing.send_replace(true);
        let ends = all.into_values().map(|slot| slot.end(within));
        futures_util::future::join_all(ends).await;
    }

    /// Ends the connector `id`, by force after `within`, and knows it no more until the next
    /// [`Self::set`].
    pub async fn end(&self, id: &str, within: Duration) {
        let slot = self.slots().remove(id);
        if let Some(slot) = slot {
            slot.end(within).await;
        }
    }

    /// The ID of the connector `url` goes to; none, and EDM fetches the link itself.
    pub fn route(&self, url: &str) -> Option<String> {
        let all: Vec<Connector> = self
            .slots()
            .values()
            .filter_map(|slot| {
                Some(Connector {
                    manifest: slot.chosen.found.manifest.clone().ok()?,
                    enabled: slot.chosen.enabled,
                    place: slot.chosen.place,
                })
            })
            .collect();
        route_url(url, &all).map(|c| c.manifest.id.clone())
    }

    /// What a person knows the connector `id` as.
    pub fn name(&self, id: &str) -> String {
        let slots = self.slots();
        let manifest = slots.get(id).map(|s| s.chosen.found.manifest.as_ref());
        manifest
            .map_or(id, |m| m.map_or(id, |m| &m.name))
            .to_owned()
    }

    /// Whether the connector `id` runs a download itself, and cannot say where its file is.
    pub(super) fn runs(&self, id: &str) -> bool {
        let slots = self.slots();
        let manifest = slots
            .get(id)
            .and_then(|s| s.chosen.found.manifest.as_ref().ok());
        manifest
            .is_some_and(|m| m.modes.contains(&Mode::Engine) && !m.modes.contains(&Mode::Resolve))
    }

    /// How the connector `id` stands.
    pub fn standing(&self, id: &str) -> Standing {
        self.slots().get_mut(id).map_or(Standing::Missing, |slot| {
            slot.look();
            slot.standing()
        })
    }

    /// Lets a broken one be started again.
    pub fn try_again(&self, id: &str) {
        if let Some(slot) = self.slots().get_mut(id) {
            slot.ends.clear();
        }
    }

    /// Asks the connector `id` what is behind a link; its settings are filled in here, and cookies
    /// taken out where it may not have them. Its words meanwhile go to `said`.
    pub async fn call(
        &self,
        id: &str,
        ask: Resolve,
        said: mpsc::UnboundedSender<String>,
    ) -> Result<Resolved, Trouble> {
        let link = ask.url.clone();
        checked(id, &link, self.answer(id, ask, said).await?)
    }

    /// Asks the connector `id`, afresh and whether or not it is on, what is behind `link`. Nothing
    /// is downloaded, and how it stands is as it was. Letting go of this ends the program.
    pub async fn try_link(&self, id: &str, link: &str) -> Tried {
        let name = self.name(id);
        let chosen = self.slots().get_mut(id).map(|slot| {
            slot.process = None;
            slot.chosen.clone()
        });
        let mut tried = Tried {
            answer: Err(Trouble::NotOn(Standing::Missing).words(&name)),
            takes: false,
            log: Vec::new(),
        };
        let Some(mut chosen) = chosen else {
            return tried;
        };
        if let Err(why) = &chosen.found.manifest {
            tried.answer = Err(why.clone());
            return tried;
        }
        chosen.enabled = true;
        // What an earlier run wrote is not this one's.
        let _ = tokio::fs::remove_file(self.log(id)).await;

        let hello = crate::lock(&self.hello).clone();
        let alone = Self::new(self.home.clone(), hello);
        alone.set(vec![chosen]);
        tried.takes = alone.route(link).is_some();
        let ask = Resolve {
            url: link.to_owned(),
            settings: Hidden::default(),
            quality: None,
            cookies: None,
            page: false,
        };
        let mut closing = self.closing.subscribe();
        let answer = tokio::select! {
            answer = alone.call(id, ask, mpsc::unbounded_channel().0) => answer,
            _ = closing.wait_for(|c| *c) => Err(Trouble::Ended),
        };
        tried.answer = answer.map_err(|why| why.words(&name));
        alone.close(super::process::GRACE).await;
        tokio::time::sleep(LOG_LAG).await;
        let log = tokio::fs::read(self.log(id)).await.unwrap_or_default();
        let log = String::from_utf8_lossy(&log);
        let lines: Vec<&str> = log.lines().collect();
        let last = &lines[lines.len().saturating_sub(LOG_LINES)..];
        tried.log = last.iter().map(|line| (*line).to_owned()).collect();
        tried
    }

    fn log(&self, id: &str) -> PathBuf {
        self.home.join(CONNECTORS).join(format!("{id}.log"))
    }

    async fn answer(
        &self,
        id: &str,
        mut ask: Resolve,
        said: mpsc::UnboundedSender<String>,
    ) -> Result<Resolved, Trouble> {
        match self.way(id, Fill::Resolve(&mut ask))? {
            Way::Stays(mut process) => {
                let answer = loop {
                    // Told each time, as its process may be a new one; what it says to that is
                    // what it says to the next.
                    if id == super::READS_PAGES {
                        let served = Request::VideoClients(crate::youtube::served());
                        let _ = process.ask(served, said.clone()).await;
                    }
                    let request = Request::Resolve(ask.clone());
                    let answer = process.ask(request, said.clone()).await;
                    if let Some(slot) = self.slots().get_mut(id) {
                        slot.look();
                    }
                    // Ended for want of work just as this came: it was not asked, so another is.
                    if !(process.rested() && answer == Err(Trouble::Ended)) {
                        break answer;
                    }
                    match self.way(id, Fill::Resolve(&mut ask))? {
                        Way::Stays(next) => process = next,
                        Way::Once(..) | Way::Linked(..) => break answer,
                    }
                };
                serde_json::from_value(answer?)
                    .map_err(|e| Trouble::Rubbish(super::rpc::Bad::Shape(e.to_string())))
            }
            Way::Linked(connector, hello) => ask_linked(connector, Some(*hello), ask).await,
            Way::Once(program, turns) => {
                // Never closed, so there is always a turn.
                let _turn = turns.clone().acquire_owned().await;
                let mut closing = self.closing.subscribe();
                let answer = tokio::select! {
                    answer = ask_once(*program, &ask, said) => answer,
                    _ = closing.wait_for(|c| *c) => Err(Trouble::Ended),
                };
                if !matches!(answer, Ok(_) | Err(Trouble::Said(_))) {
                    self.count_end(id, &turns);
                }
                answer
            }
        }
    }

    fn count_end(&self, id: &str, turns: &Arc<Semaphore>) {
        // One that was changed meanwhile has begun afresh.
        if let Some(slot) = (self.slots().get_mut(id)).filter(|s| Arc::ptr_eq(&s.turns, turns)) {
            slot.ended();
        }
    }

    /// The connectors to tell of a finished download ([`Connectors::tell_finished`]): those that
    /// ask for it, may have it and work.
    pub fn told_of_finished(&self) -> Vec<String> {
        let mut slots = self.slots();
        let told = slots.iter_mut().filter_map(|(id, slot)| {
            slot.look();
            (slot.standing() == Standing::Active && slot.is_told()).then(|| id.clone())
        });
        told.collect()
    }

    /// Tells the connector `id` that `file` is whole, and waits until it is done with it. An error
    /// is in words.
    pub async fn tell_finished(&self, id: &str, file: FinishedFile) -> Result<(), String> {
        let told = self.tell(id, file).await;
        // Closing EDM ends it too, which is nobody's fault.
        if *self.closing.borrow() {
            return Ok(());
        }
        told.map_err(|why| why.words(&self.name(id)))
    }

    async fn tell(&self, id: &str, finished: FinishedFile) -> Result<(), Trouble> {
        let way = self.way(id, Fill::Nothing)?;
        let settings = match self.slots().get(id) {
            // Taken back since it was listed.
            Some(slot) if !slot.is_told() => return Ok(()),
            Some(slot) => Hidden(slot.chosen.settings.iter().map(json).collect()),
            None => return Ok(()),
        };
        let done = Finished { finished, settings };
        match way {
            Way::Stays(process) => {
                let ask = |process: Arc<Process>| {
                    let request = Request::Finished(done.clone());
                    async move { process.ask(request, mpsc::unbounded_channel().0).await }
                };
                let mut answer = ask(process.clone()).await;
                if let Some(slot) = self.slots().get_mut(id) {
                    slot.look();
                }
                // Ended for want of work just as this came: it was not told, so another is.
                if process.rested() && answer == Err(Trouble::Ended) {
                    if let Way::Stays(next) = self.way(id, Fill::Nothing)? {
                        answer = ask(next).await;
                    }
                }
                answer.map(drop)
            }
            Way::Once(program, turns) => {
                // Never closed, so there is always a turn.
                let _turn = turns.clone().acquire_owned().await;
                let mut closing = self.closing.subscribe();
                let answer = tokio::select! {
                    answer = tell_once(*program, &done) => answer,
                    _ = closing.wait_for(|c| *c) => Err(Trouble::Ended),
                };
                if !matches!(answer, Ok(()) | Err(Trouble::Said(_))) {
                    self.count_end(id, &turns);
                }
                answer
            }
            // Those that come with EDM do not ask for it.
            Way::Linked(..) => Ok(()),
        }
    }

    /// Has the connector `id` run the download `start` itself. Its words meanwhile go to `said`.
    pub async fn start(
        &self,
        id: &str,
        start: Start,
        said: mpsc::UnboundedSender<String>,
    ) -> Result<(Started, Row), Trouble> {
        loop {
            let Way::Stays(process) = self.way(id, Fill::Nothing)? else {
                let message = format!("{} cannot run a download", self.name(id));
                return Err(Trouble::Said(Fault {
                    code: FAILED,
                    message,
                }));
            };
            let started = Row::start(process.clone(), start.clone(), said.clone()).await;
            if let Some(slot) = self.slots().get_mut(id) {
                slot.look();
            }
            // Ended for want of work just as this came: another is asked.
            if !(process.rested() && matches!(started, Err(Trouble::Ended))) {
                return started;
            }
        }
    }

    /// Reads the site `ask` names with the connector `id`, telling `pages` how many pages and
    /// files it has found and `said` its words. `stop` stops it, and it still answers with what
    /// it had.
    pub async fn crawl(
        &self,
        id: &str,
        mut ask: CrawlAsk,
        said: mpsc::UnboundedSender<String>,
        pages: Option<watch::Sender<(usize, usize)>>,
        stop: watch::Receiver<bool>,
    ) -> Result<Crawled, Trouble> {
        loop {
            let answer = match self.way(id, Fill::Crawl(&mut ask))? {
                Way::Stays(process) => {
                    let (stopper, answered) = process.ask_stoppable(
                        Request::Crawl(ask.clone()),
                        said.clone(),
                        pages.clone(),
                    );
                    let watching = tokio::spawn(wait_for_stop(stop.clone(), stopper));
                    let answer = answered.await;
                    watching.abort();
                    if let Some(slot) = self.slots().get_mut(id) {
                        slot.look();
                    }
                    // Ended for want of work just as this came: another is asked.
                    if process.rested() && answer == Err(Trouble::Ended) {
                        continue;
                    }
                    answer
                }
                Way::Linked(connector, hello) => {
                    ask_linked_request(connector, Some(*hello), Request::Crawl(ask.clone())).await
                }
                Way::Once(..) => {
                    let message = format!("{} cannot read a site", self.name(id));
                    return Err(Trouble::Said(Fault {
                        code: FAILED,
                        message,
                    }));
                }
            };
            let answer = answer?;
            return serde_json::from_value(answer)
                .map_err(|e| Trouble::Rubbish(super::rpc::Bad::Shape(e.to_string())));
        }
    }

    /// Saves the site `ask` names for offline reading under its folder with the connector `id`,
    /// as [`Self::crawl`] watches and stops it.
    pub async fn copy(
        &self,
        id: &str,
        mut ask: CopyAsk,
        said: mpsc::UnboundedSender<String>,
        pages: Option<watch::Sender<(usize, usize)>>,
        stop: watch::Receiver<bool>,
    ) -> Result<Copied, Trouble> {
        loop {
            let answer = match self.way(id, Fill::Copy(&mut ask))? {
                Way::Stays(process) => {
                    let (stopper, answered) = process.ask_stoppable(
                        Request::Copy(ask.clone()),
                        said.clone(),
                        pages.clone(),
                    );
                    let watching = tokio::spawn(wait_for_stop(stop.clone(), stopper));
                    let answer = answered.await;
                    watching.abort();
                    if let Some(slot) = self.slots().get_mut(id) {
                        slot.look();
                    }
                    if process.rested() && answer == Err(Trouble::Ended) {
                        continue;
                    }
                    answer
                }
                Way::Linked(connector, hello) => {
                    ask_linked_request(connector, Some(*hello), Request::Copy(ask.clone())).await
                }
                Way::Once(..) => {
                    let message = format!("{} cannot save a site's pages", self.name(id));
                    return Err(Trouble::Said(Fault {
                        code: FAILED,
                        message,
                    }));
                }
            };
            let answer = answer?;
            return serde_json::from_value(answer)
                .map_err(|e| Trouble::Rubbish(super::rpc::Bad::Shape(e.to_string())));
        }
    }

    /// What a request to the connector `id` goes to; `fill` is given its settings, and a resolve
    /// loses the cookies it may not have.
    fn way(&self, id: &str, fill: Fill) -> Result<Way, Trouble> {
        let mut slots = self.slots();
        let slot = slots.get_mut(id).ok_or(Trouble::NotOn(Standing::Missing))?;
        slot.look();
        let standing = slot.standing();
        let (Standing::Active, Ok(manifest)) = (standing, &slot.chosen.found.manifest) else {
            return Err(Trouble::NotOn(standing));
        };
        match fill {
            Fill::Nothing => {}
            Fill::Resolve(ask) => {
                if !(slot.chosen.cookies && manifest.wants_cookies()) {
                    ask.cookies = None;
                }
                ask.settings.0.extend(slot.chosen.settings.iter().map(json));
            }
            Fill::Crawl(ask) => {
                ask.settings.0.extend(slot.chosen.settings.iter().map(json));
            }
            Fill::Copy(ask) => {
                ask.scope
                    .settings
                    .0
                    .extend(slot.chosen.settings.iter().map(json));
            }
        }
        if let Some(process) = &slot.process {
            return Ok(Way::Stays(process.clone()));
        }

        let data = super::data_folder(&self.home, id);
        let hello = Hello {
            data_dir: data.to_string_lossy().into_owned(),
            ..crate::lock(&self.hello).clone()
        };
        if slot.chosen.found.folder.is_none() {
            if let Some(connector) = linked(id) {
                return Ok(Way::Linked(connector, Box::new(hello)));
            }
            if let Some(engine) = linked_engine(id) {
                let process = Process::linked(engine, id, manifest.max_inflight, hello);
                let process = Arc::new(process);
                slot.process = Some(process.clone());
                return Ok(Way::Stays(process));
            }
        }
        let command = match &slot.chosen.found.folder {
            Some(folder) => {
                let file = folder.join(manifest.entrypoint.file(cfg!(windows)));
                command_for(&file, &data)?
            }
            None => own_command(id, self.own_program.as_deref(), &data)?,
        };
        let program = Program {
            command,
            log: self.log(id),
            secrets: slot.chosen.settings.iter().filter_map(secret).collect(),
        };
        if !manifest.stays {
            return Ok(Way::Once(Box::new(program), slot.turns.clone()));
        }
        let process = Process::start(program, id, manifest.max_inflight, hello);
        let process = Arc::new(process);
        slot.process = Some(process.clone());
        Ok(Way::Stays(process))
    }

    fn slots(&self) -> MutexGuard<'_, HashMap<String, Slot>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn json(set: &super::settings::Set) -> (String, serde_json::Value) {
    let value = match &set.value {
        Value::Bool(on) => (*on).into(),
        Value::Int(number) => (*number).into(),
        Value::Text(text) => text.as_str().into(),
        Value::Secret(secret) => secret.reveal().into(),
    };
    (set.key.clone(), value)
}

fn secret(set: &super::settings::Set) -> Option<String> {
    match &set.value {
        Value::Secret(secret) => Some(secret.reveal().to_owned()),
        _ => None,
    }
}

/// Waits until `stop` says so, and then stops `stopper`.
async fn wait_for_stop(mut stop: watch::Receiver<bool>, stopper: Stopper) {
    loop {
        if *stop.borrow() {
            stopper.stop();
            return;
        }
        if stop.changed().await.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests;
