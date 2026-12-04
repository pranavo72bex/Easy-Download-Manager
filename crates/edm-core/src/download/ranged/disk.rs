// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Fewer connections writing at once where the disk cannot keep up (gaps row K2). The number of
//! connections is a ceiling (`helping::grow` lets more in only while they raise the rate), but
//! a disk whose writes slow with more of them at once (a spinning disk, a USB hard disk) is
//! slowed by the connections it is given, not helped. Each write of a part goes through
//! [`Disk::write`], which counts the time connections spend inside writes; [`govern`] looks
//! at it every [`WINDOW`]: with writes queued up inside the disk (two or more writers inside
//! a write, on average), it halves the writers let in at once and keeps that only if the whole
//! rate rose by [`HELPED`]; it is given back, and not tried again for a while, when the rate
//! did not rise, or once the disk is no longer the limit. A connection kept out of a write
//! waits, so its reads stop and the server is held back by the network itself.
//!
//! Where a disk keeps up (an SSD, and a download the network limits) writes are never queued
//! two deep, and nothing here is ever done.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;

use super::Job;

#[cfg(test)]
mod tests;

/// How often the time spent in writes is looked at.
const WINDOW: Duration = Duration::from_millis(500);

/// The most writers there ever are: the permits a download starts with, none taken.
const MOST: usize = 1024;

/// How many writers, on average, are inside a write at once for the disk to be said to be
/// queueing them.
const QUEUED: f64 = 2.0;

/// Under this many writers inside a write at once, on average, the disk is not the limit.
const IDLE: f64 = 0.5;

/// How much the whole rate must rise for fewer writers to be kept.
const HELPED: f64 = 1.05;

/// How many windows to wait before fewer writers are tried again after a try that did not
/// help; doubled each time, to [`COOL_MOST`].
const COOL: u32 = 10;
const COOL_MOST: u32 = 160;

/// What a download's writes share: the writers let in at once, and the time they spend inside
/// writes.
pub(in crate::download) struct Disk {
    slots: Semaphore,
    /// The writers let in at once.
    limit: AtomicUsize,
    /// Nanoseconds the writers have spent inside writes, all together.
    in_writes: AtomicU64,
}

impl Default for Disk {
    fn default() -> Self {
        Disk {
            slots: Semaphore::new(MOST),
            limit: AtomicUsize::new(MOST),
            in_writes: AtomicU64::new(0),
        }
    }
}

impl Disk {
    /// Runs `write` once there is room for another writer, and counts the time it takes.
    pub(in crate::download) async fn write<T>(
        &self,
        write: impl std::future::Future<Output = T>,
    ) -> T {
        // Never closed, so never an error; a closed one would simply let the write through.
        let _slot = self.slots.acquire().await.ok();
        let began = tokio::time::Instant::now();
        let done = write.await;
        let took = u64::try_from(began.elapsed().as_nanos()).unwrap_or(u64::MAX);
        self.in_writes.fetch_add(took, Ordering::Relaxed);
        done
    }

    /// Lets in `limit` writers at once (1 to [`MOST`]).
    async fn allow(&self, limit: usize) {
        let limit = limit.clamp(1, MOST);
        let was = self.limit.swap(limit, Ordering::SeqCst);
        if limit < was {
            // Taken from the writers as they finish: the permits are not handed back.
            if let Ok(taken) = self.slots.acquire_many((was - limit) as u32).await {
                taken.forget();
            }
        } else {
            self.slots.add_permits(limit - was);
        }
    }

    /// The writers let in at once.
    #[cfg(test)]
    fn limit(&self) -> usize {
        self.limit.load(Ordering::SeqCst)
    }
}

/// What one window showed.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sample {
    /// How many writers were inside a write at once, on average.
    pub(super) in_writes: f64,
    /// The whole download's rate, in bytes a second.
    pub(super) rate: f64,
    /// How many connections are at work.
    pub(super) connections: usize,
}

/// A try at fewer writers, to be judged by the rate it gives.
#[derive(Debug, Clone, Copy)]
struct Try {
    before: f64,
    /// What the limit was, to go back to.
    was: usize,
    /// Windows still to pass before it is judged: the first after a change is a moment of change.
    settle: u32,
}

/// Decides, window by window, how many writers to let in.
#[derive(Debug)]
pub(super) struct Governor {
    limit: usize,
    trying: Option<Try>,
    cool: u32,
    next_cool: u32,
}

impl Default for Governor {
    fn default() -> Self {
        Governor {
            limit: MOST,
            trying: None,
            cool: 0,
            next_cool: COOL,
        }
    }
}

impl Governor {
    /// The new limit on writers after a window, or `None` to leave it.
    pub(super) fn step(&mut self, seen: Sample) -> Option<usize> {
        if let Some(trying) = self.trying.as_mut() {
            if trying.settle > 0 {
                trying.settle -= 1;
                return None;
            }
            let trying = self.trying.take()?;
            if seen.rate < trying.before * HELPED {
                // It did not help: given back, and not tried again for a while.
                self.limit = trying.was;
                self.cool = self.next_cool;
                self.next_cool = (self.next_cool * 2).min(COOL_MOST);
                return Some(self.limit);
            }
            // It did: kept, and a try that fails later waits no longer than the first.
            self.next_cool = COOL;
        }
        self.cool = self.cool.saturating_sub(1);
        if self.limit < MOST && seen.in_writes < IDLE {
            // The disk keeps up with what is left of the writes: no reason to keep them back.
            self.limit = MOST;
            self.trying = None;
            return Some(self.limit);
        }
        let allowed = self.limit.min(seen.connections.max(1));
        if self.cool == 0 && seen.in_writes >= QUEUED && allowed > 1 {
            let was = self.limit;
            self.limit = (allowed / 2).max(1);
            self.trying = Some(Try {
                before: seen.rate,
                was,
                settle: 1,
            });
            return Some(self.limit);
        }
        None
    }
}

/// Looks at the download's writes every [`WINDOW`] until it is aborted, and keeps the writers
/// let in at the number the disk keeps up with.
pub(in crate::download) async fn govern(job: Arc<Job>, active: Arc<AtomicUsize>) {
    let mut governor = Governor::default();
    let mut at = tokio::time::Instant::now();
    let mut counted = (
        job.downloaded.load(Ordering::Relaxed),
        job.disk.in_writes.load(Ordering::Relaxed),
    );
    loop {
        tokio::time::sleep(WINDOW).await;
        let now = (
            job.downloaded.load(Ordering::Relaxed),
            job.disk.in_writes.load(Ordering::Relaxed),
        );
        let seconds = at.elapsed().as_secs_f64().max(f64::EPSILON);
        let seen = Sample {
            in_writes: now.1.saturating_sub(counted.1) as f64 / 1e9 / seconds,
            rate: now.0.saturating_sub(counted.0) as f64 / seconds,
            connections: active.load(Ordering::SeqCst),
        };
        (at, counted) = (tokio::time::Instant::now(), now);
        if let Some(limit) = governor.step(seen) {
            job.disk.allow(limit).await;
        }
    }
}
