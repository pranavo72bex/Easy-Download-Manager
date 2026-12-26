// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use crate::connectors::queue_item::{plan_item_action, Act, Standing, Wish};

impl DownloadList {
    /// What to call whenever the queue changes. One at a time: a second
    /// replaces the first.
    pub fn on_change(&self, tell: impl Fn() + Send + Sync + 'static) {
        *crate::lock(&self.inner.changed) = Some(Arc::new(tell));
    }

    /// How many may run at once.
    pub fn concurrency(&self) -> usize {
        self.inner.concurrency.load(Ordering::Relaxed)
    }

    /// Named queues to start on their own each day, at a minute past local
    /// midnight. Which already started today is kept across a change.
    pub fn set_queue_starts(&self, starts: Vec<(String, u32)>) {
        let mut held = crate::lock(&self.inner.starts);
        held.at = starts
            .into_iter()
            .filter(|(name, at)| !name.trim().is_empty() && *at < 24 * 60)
            .collect();
    }

    /// The queues whose start time has come on `day` (any count of days)
    /// at `minute` past midnight, each once a day: within five minutes of
    /// its time, so a loop that slept a little late still starts it, and
    /// a computer that slept through it does not start it hours after.
    pub fn starts_due(&self, day: i64, minute: u32) -> Vec<String> {
        let mut held = crate::lock(&self.inner.starts);
        let QueueStarts { at: starts, fired } = &mut *held;
        let mut due = Vec::new();
        for (queue, at) in starts.iter() {
            let near = minute >= *at && minute < at + 5;
            if near && fired.get(queue) != Some(&day) {
                fired.insert(queue.clone(), day);
                due.push(queue.clone());
            }
        }
        due
    }

    /// Sets how many downloads each named queue may run at once, where fewer
    /// than the whole queue's limit; unnamed queues run up to that limit.
    pub fn set_queue_limits(&self, limits: HashMap<String, usize>) {
        *crate::lock(&self.inner.queue_limits) = limits
            .into_iter()
            .filter(|(name, _)| !name.trim().is_empty())
            .map(|(name, n)| (name, n.max(1)))
            .collect();
    }

    /// How many downloads each named queue may run at once.
    #[must_use]
    pub fn queue_limits(&self) -> HashMap<String, usize> {
        crate::lock(&self.inner.queue_limits).clone()
    }

    /// Sets how many downloads may run at once.
    ///
    /// Lowering it does not stop anything already running — a setting that
    /// killed transfers to obey itself would lose bytes to a preference.
    /// The excess drains as those finish.
    pub fn set_concurrency(&self, limit: usize) {
        self.inner
            .concurrency
            .store(limit.max(1), Ordering::Relaxed);
    }

    /// The options the next download to start will use.
    pub async fn options(&self) -> Options {
        crate::lock(&self.inner.options).clone()
    }

    /// Replaces the options the next download will start with.
    ///
    /// The limiter is deliberately not replaced: it is shared with every
    /// download already running, and swapping the handle would leave those
    /// drawing on a budget nothing else could see. Use `set_speed_limit`.
    pub async fn set_options(&self, options: Options) {
        let mut current = crate::lock(&self.inner.options);
        let limiter = current.limiter.clone();
        // Nor is the ledger of disk space promised to downloads under way.
        let room = current.room.clone();
        *current = Options {
            limiter,
            room,
            ..options
        };
    }

    /// The shared ceiling, in bytes per second. Zero means none.
    pub async fn speed_limit(&self) -> u64 {
        // Copied out first: the limiter's own lock is not waited for under
        // this one.
        let limiter = crate::lock(&self.inner.options).limiter.clone();
        limiter.rate().await
    }

    /// Applies a ceiling to everything, including transfers already running.
    pub async fn set_speed_limit(&self, bytes_per_second: u64) {
        let limiter = crate::lock(&self.inner.options).limiter.clone();
        limiter.set_rate(bytes_per_second).await;
    }

    /// The schedule now in force.
    #[must_use]
    pub fn schedule(&self) -> Schedule {
        crate::lock(&self.inner.schedule).clone()
    }

    /// Whether the queue may run now.
    ///
    /// Asked on every tick, so it reads the window in place rather than
    /// cloning one — the clone was two heap strings and a vector, twenty
    /// times a second, to answer a question about the clock.
    pub(super) fn window_open(&self) -> bool {
        crate::lock(&self.inner.schedule).open()
    }

    /// Whether the window is open for a row of `queue`: that queue's own schedule if it has
    /// one, else the one for every queue.
    pub(super) fn window_open_for(&self, queue: &str) -> bool {
        match crate::lock(&self.inner.queue_schedules).get(queue) {
            Some(own) => own.open(),
            None => self.window_open(),
        }
    }

    /// Whether any named queue has a schedule of its own.
    pub(super) fn has_queue_schedules(&self) -> bool {
        !crate::lock(&self.inner.queue_schedules).is_empty()
    }

    /// Puts in place the schedules of named queues (key: the queue's name). Replaces the set.
    pub fn set_queue_schedules(&self, schedules: std::collections::BTreeMap<String, Schedule>) {
        *crate::lock(&self.inner.queue_schedules) = schedules;
    }

    /// The connectors its links may go to, set once; they end with it (`shut_down`).
    pub fn set_connectors(&self, all: Arc<crate::connectors::Connectors>) {
        all.put_in_force();
        let _ = self.inner.connectors.set(all);
    }

    /// The connectors; none before [`Self::set_connectors`].
    pub fn connectors(&self) -> Option<&Arc<crate::connectors::Connectors>> {
        self.inner.connectors.get()
    }

    /// Why `row` cannot run now, in one of [`crate::NOTES`]: its connector is off, gone or broken.
    pub(super) fn waits_for_connector(&self, row: &Entry) -> Option<String> {
        let (all, id) = (self.connectors()?, row.connector.as_deref()?);
        let standing = all.standing(id);
        if plan_item_action(standing, Wish::Run) != Act::ConnectorUnavailable {
            return None;
        }
        let why = match standing {
            Standing::Disabled => crate::CONNECTOR_OFF,
            Standing::Missing => crate::CONNECTOR_GONE,
            _ => crate::CONNECTOR_BROKEN,
        };
        Some(why.replace("{}", &all.name(id)))
    }

    /// Sets the schedule.
    pub fn set_schedule(&self, schedule: Schedule) {
        *crate::lock(&self.inner.schedule) = schedule;
    }

    /// Caps how much is downloaded per period; zero bytes is no cap.
    pub fn set_allowance(&self, allowance: crate::quota::Allowance) {
        crate::lock(&self.inner.quota).set(allowance);
    }

    /// Whether the schedule and the download limit both let downloads run, and nothing of the
    /// computer's state holds them (`hold_for`).
    pub fn may_run(&self) -> bool {
        self.window_open() && self.allowance_spent().is_none() && self.held_by().is_none()
    }

    /// Whether any row is held by the schedule or the download limit, and
    /// so waits for one of them to let it go rather than for a person; or was held for a
    /// connector that can be asked again.
    pub async fn held(&self) -> bool {
        let mut slots = self.inner.slots.lock().await;
        slots.any_waits()
            && slots.values().any(|s| {
                s.entry.state == State::Paused
                    && (s.entry.paused_by_schedule
                        || (s.entry.needs_connector
                            && self.waits_for_connector(&s.entry).is_none()))
            })
    }

    /// How long until downloading goes on, while the allowance is spent.
    pub fn allowance_spent(&self) -> Option<Duration> {
        crate::lock(&self.inner.quota).spent(std::time::SystemTime::now())
    }

    /// Sends downloads through this proxy, giving up on a connection that
    /// sends nothing for `read_timeout`, from now on. Running downloads keep
    /// the client they started with.
    pub async fn set_client(
        &self,
        proxy: &crate::proxy::Proxy,
        read_timeout: Duration,
    ) -> Result<(), String> {
        let generation = crate::only_through::generation();
        let client = crate::proxy::client_with_timeout(proxy, read_timeout)?;
        *crate::lock(&self.inner.client) = client;
        *crate::lock(&self.inner.client_made) = (Some((proxy.clone(), read_timeout)), generation);
        Ok(())
    }

    /// Says what the client handed to `new` was built with: the proxy, the read timeout and
    /// the network generation (`network_generation`) at the time, so it is built again the
    /// same way where downloads are held to another network since.
    pub fn client_built_with(
        &self,
        proxy: &crate::proxy::Proxy,
        read_timeout: Duration,
        generation: u64,
    ) {
        *crate::lock(&self.inner.client_made) = (Some((proxy.clone(), read_timeout)), generation);
    }

    /// The client a download starting now goes out with: built again first where the network
    /// downloads are held to has changed since it was built, with the proxy and
    /// read timeout it was built with, or EDM's own client for one handed in at the start.
    pub(super) fn client_now(&self) -> reqwest::Client {
        let now = crate::only_through::generation();
        let mut made = crate::lock(&self.inner.client_made);
        if made.1 != now {
            let again = match &made.0 {
                Some((proxy, read_timeout)) => {
                    crate::proxy::client_with_timeout(proxy, *read_timeout).ok()
                }
                None => Some(crate::client()),
            };
            if let Some(client) = again {
                *crate::lock(&self.inner.client) = client;
                made.1 = now;
            }
        }
        drop(made);
        crate::lock(&self.inner.client).clone()
    }

    /// Stops what runs and puts it back in line where the network downloads are held to was
    /// chosen anew or found gone since the last look (`only_through::restarts`):
    /// started again, each goes out bound to it, or waits for it saying why.
    pub(super) async fn restart_for_network(&self) {
        // Looked for again, at most every few seconds.
        let _ = crate::only_through::look();
        let now = crate::only_through::restarts();
        if self.inner.restarts_seen.swap(now, Ordering::SeqCst) == now {
            return;
        }
        let restarted = {
            let mut slots = self.inner.slots.lock().await;
            let mut restarted = false;
            for slot in slots.values_mut() {
                if slot.entry.state == State::Running {
                    // Started outside the schedule by a person, it stays so.
                    let outside = slot.outside_schedule;
                    slot.control.pause();
                    slot.requeue();
                    slot.outside_schedule = outside;
                    restarted = true;
                }
            }
            restarted
        };
        if restarted {
            self.save().await;
        }
    }

    /// One download's own speed limit, in KB/s (zero for none), in force at
    /// once if it is running.
    pub async fn set_own_limit(&self, id: Id, kb_per_second: u64) {
        let limiter = {
            let mut slots = self.inner.slots.lock().await;
            let Some(slot) = slots.get_mut(&id) else {
                return;
            };
            slot.entry_mut().speed_limit = kb_per_second;
            slot.own_limit.clone()
        };
        if let Some(limiter) = limiter {
            limiter
                .set_rate(kb_per_second.saturating_mul(crate::KB))
                .await;
        }
        self.save().await;
    }
}
