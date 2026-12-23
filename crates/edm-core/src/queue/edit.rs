// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::family::{same_family, same_path};
use super::*;

/* --------------------------------------------------------------------- row verbs
 *
 * What the File and Downloads menus do to a row, beyond pause and resume:
 * a description, named queues, a folder and name chosen before the start,
 * a fresh address for an expired link, a download started again from
 * nothing, the order rows wait in, and how each connection is getting on.
 */
impl DownloadList {
    /// Adds a download with what the "Download details" dialog chose.
    pub async fn add_with(&self, url: &str, with: AddOptions) -> Option<Id> {
        if with.fresh_link_ok {
            if let Some(id) = self.adopt_fresh_link(url, &with).await {
                return Some(id);
            }
        }
        let id = self.add_unsaved(url, with).await;
        if id.is_some() {
            self.kick();
            self.save().await;
        }
        id
    }

    /// A fresh address from the browser for a file whose row waits for one
    /// (`Entry::fresh_link`): the row takes the new address and goes on from
    /// the parts it has, instead of the same file being added as another
    /// row. It must be the same file: the same name, the very same size
    /// (a name alone is not enough: another build of a program has the
    /// name), and a server of the same family as the old address. Nothing is
    /// asked of the network while no row waits. `None` where nothing matched;
    /// the caller adds the address as it would have.
    pub async fn adopt_fresh_link(&self, url: &str, with: &AddOptions) -> Option<Id> {
        let url = url.trim();
        if !accepted(url) {
            return None;
        }
        let all_waiting: Vec<(Id, String, String, Option<u64>)> = {
            let slots = self.inner.slots.lock().await;
            slots
                .values()
                .filter(|s| s.entry.fresh_link && matches!(s.entry.state, State::Failed(_)))
                .map(|s| {
                    (
                        s.entry.id,
                        s.entry.url.clone(),
                        s.entry.filename.clone(),
                        s.entry.progress.total,
                    )
                })
                .filter(|(_, old, ..)| same_family(old, url))
                .collect()
        };
        // A row that failed at its very first request never learned a name or a size, so those
        // cannot be compared. Its signed address and the fresh one differ in the query alone:
        // the same server family and the very same path is the same file.
        if let Some((id, ..)) = all_waiting.iter().find(|(_, old, name, total)| {
            (name.is_empty() || total.is_none()) && same_path(old, url)
        }) {
            let id = *id;
            if self.set_url(id, url).await {
                self.take_hand_over(id, with).await;
                return self.retry(id).await.then_some(id);
            }
            return None;
        }
        let waiting: Vec<(Id, String, String, u64)> = all_waiting
            .into_iter()
            .filter_map(|(id, old, name, total)| Some((id, old, name, total?)))
            .filter(|(_, _, name, _)| !name.is_empty())
            .collect();
        if waiting.is_empty() {
            return None;
        }
        let client = crate::lock(&self.inner.client).clone();
        let sign_in = crate::cookies::SignIn::with_headers(url, &with.cookies, &with.headers);
        let referrer = Some(with.referrer.trim()).filter(|r| !r.is_empty());
        let probed = crate::probe::probe(&client, url, referrer, sign_in.as_ref())
            .await
            .ok()?;
        let (id, ..) = waiting.into_iter().find(|(_, _, name, total)| {
            name.eq_ignore_ascii_case(&probed.filename) && probed.size == Some(*total)
        })?;
        if !self.set_url(id, url).await {
            return None;
        }
        self.take_hand_over(id, with).await;
        self.retry(id).await.then_some(id)
    }

    /// What the fresh hand-over brings to the row that takes it: the page, the sign-in and the
    /// request headers it came with; and the row no longer waits for one.
    async fn take_hand_over(&self, id: Id, with: &AddOptions) {
        self.edit(id, |slot| {
            if !with.referrer.trim().is_empty() {
                slot.entry_mut().referrer = with.referrer.trim().to_string();
            }
            if !with.cookies.is_empty() {
                slot.entry_mut().cookies.clone_from(&with.cookies);
            }
            if !with.headers.is_empty() {
                slot.entry_mut().headers = crate::cookies::kept_headers(&with.headers);
            }
            slot.entry_mut().fresh_link = false;
            // From a private window: kept no record of, once whole.
            if with.keep_no_record {
                slot.entry_mut().keep_no_record = true;
            }
            true
        })
        .await;
    }

    /// Adds every one of `items`, each with its own options, and writes the
    /// queue once. One at a time it was written, and synced to disk, once a
    /// link: two thousand links from a page were two thousand rewrites of a
    /// growing file, with the window waiting.
    pub async fn add_each(&self, items: Vec<(String, AddOptions)>) -> Vec<Option<Id>> {
        let mut ids = Vec::with_capacity(items.len());
        for (url, with) in items {
            ids.push(self.add_unsaved(&url, with).await);
        }
        if ids.iter().any(Option::is_some) {
            self.kick();
            self.save().await;
        }
        ids
    }

    pub(super) async fn add_unsaved(&self, url: &str, with: AddOptions) -> Option<Id> {
        let url = url.trim();
        if !accepted(url) {
            return None;
        }
        let mut slot = self.slot(url, with.referrer.trim().to_string());
        slot.entry_mut().speed_limit = with.speed_limit;
        if with.speed_limit > 0 {
            slot.own_limit
                .set_rate(with.speed_limit.saturating_mul(crate::KB))
                .await;
        }
        slot.entry_mut().slices = with.slices;
        slot.entry_mut().description = with.description;
        slot.entry_mut().queue = with.queue;
        slot.entry_mut().save_dir = with.save_dir.filter(|d| !d.trim().is_empty());
        slot.entry_mut().save_name = with.save_name.filter(|n| !n.trim().is_empty());
        slot.entry_mut().title_hint = with.title_hint.filter(|t| !t.trim().is_empty());
        slot.entry_mut().quality = with.quality.filter(|q| !q.trim().is_empty());
        slot.entry_mut().sound = with
            .sound
            .map(|s| s.trim().to_string())
            .filter(|s| s.starts_with("https://") || s.starts_with("http://"));
        slot.entry_mut().delete_after = with.delete_after.filter(|s| *s > 0);
        slot.entry_mut().cookies = with.cookies.trim().to_string();
        slot.entry_mut().headers = crate::cookies::kept_headers(&with.headers);
        slot.entry_mut().cookies_once =
            with.cookies_once && !(slot.entry.cookies.is_empty() && slot.entry.headers.is_empty());
        slot.entry_mut().replaces = with.replaces.filter(|p| !p.trim().is_empty());
        slot.entry_mut().keep_no_record = with.keep_no_record;
        slot.entry_mut().accept_same = with.accept_same;
        // A form's answer: the form for its own address only.
        if let Some(post) = with.post.filter(|p| p.url == url) {
            slot.entry_mut().posted = true;
            slot.entry_mut().post = Some(post);
        }
        if with.checksum.is_some() {
            slot.entry_mut().checksum = with.checksum;
        }
        if with.later {
            slot.hold(false);
        }
        Some(self.put(slot).await)
    }

    /// Notes `connector` as the one that named the files of `first`'s link, called `names`, and
    /// adds those after the first as rows after it: in its queue and folder, sent what it is sent.
    pub(super) async fn add_beside(
        &self,
        first: &Entry,
        connector: String,
        names: Vec<Option<String>>,
    ) {
        let mut others = Vec::new();
        for (at, name) in (0..).zip(names).skip(1) {
            let mut slot = self.slot(&first.url, first.referrer.clone());
            let row = slot.entry_mut();
            row.target = Some(at);
            row.connector = Some(connector.clone());
            row.filename = name.unwrap_or_default();
            row.queue = first.queue.clone();
            row.save_dir = first.save_dir.clone();
            row.description = first.description.clone();
            row.quality = first.quality.clone();
            row.title_hint = first.title_hint.clone();
            row.cookies = first.cookies.clone();
            row.headers = first.headers.clone();
            row.cookies_once = first.cookies_once;
            row.delete_after = first.delete_after;
            row.keep_no_record = first.keep_no_record;
            row.slices = first.slices;
            row.speed_limit = first.speed_limit;
            if first.speed_limit > 0 {
                let rate = first.speed_limit.saturating_mul(crate::KB);
                slot.own_limit.set_rate(rate).await;
            }
            others.push(slot);
        }
        let ids: Vec<Id> = others.iter().map(|slot| slot.entry.id).collect();
        let slots = others.into_iter().map(|slot| (slot.entry.id, slot));
        // Under one lock, so a saved list never has the first without the others.
        let mut all = self.inner.slots.lock().await;
        if let Some(slot) = all.get_mut(&first.id) {
            if !ids.is_empty() {
                slot.entry_mut().target = Some(0);
            }
            slot.entry_mut().connector = Some(connector);
        }
        all.extend(slots);
        drop(all);
        let mut order = self.inner.order.lock().await;
        let after = order.iter().position(|id| *id == first.id);
        let after = after.map_or(order.len(), |at| at + 1);
        order.splice(after..after, ids);
        drop(order);
        self.save().await;
        self.kick();
    }

    /// Changes something about a row and writes the queue, if the row exists.
    pub(super) async fn edit(&self, id: Id, change: impl FnOnce(&mut Slot) -> bool) -> bool {
        let changed = match self.inner.slots.lock().await.get_mut(&id) {
            Some(slot) => change(slot),
            None => false,
        };
        if changed {
            self.save().await;
        }
        changed
    }

    /// Sets the row's description; false if there is no such row.
    pub async fn set_description(&self, id: Id, text: &str) -> bool {
        let text = text.to_string();
        self.edit(id, |slot| {
            slot.entry_mut().description = text;
            true
        })
        .await
    }

    /// Sets the request headers the row's requests carry (a `User-Agent` among them is the
    /// person's own, `cookies::SignIn::agent`), from its next start on; false if there is no
    /// such row.
    pub async fn set_headers(&self, id: Id, headers: Vec<(String, String)>) -> bool {
        self.edit(id, |slot| {
            slot.entry_mut().headers = crate::cookies::kept_headers(&headers);
            true
        })
        .await
    }

    /// "Delete file after": its file goes to the Trash, and the row with
    /// it, `seconds` after it finished (at once, for one finished longer
    /// ago); `None` keeps it.
    pub async fn set_delete_after(&self, id: Id, seconds: Option<u64>) -> bool {
        let seconds = seconds.filter(|s| *s > 0);
        self.edit(id, |slot| {
            slot.entry_mut().delete_after = seconds;
            true
        })
        .await
    }

    /// What a finished row says of itself beside its state (`Entry::said`), one of
    /// [`crate::NOTES`] in English: what "Unpack when done" made of its archive.
    /// False if there is no such row, or it says that already.
    pub async fn set_said(&self, id: Id, said: &str) -> bool {
        self.edit(id, |slot| {
            if slot.entry.said == said {
                return false;
            }
            slot.entry_mut().said = said.to_string();
            true
        })
        .await
    }

    /// Announce again: a running torrent is asked to announce itself to its
    /// trackers and the DHT at its next look. False for a row that is not a running torrent.
    pub async fn announce_again(&self, id: Id) -> bool {
        let Some(row) = self.get(id).await else {
            return false;
        };
        if row.state != State::Running
            || !crate::torrent::is_torrent(&row.url)
            || row.parts_dir.is_empty()
        {
            return false;
        }
        crate::torrent::ask_announce(std::path::Path::new(&row.parts_dir));
        true
    }

    /// Add trackers: the addresses in `typed`, split at spaces, commas and
    /// lines, kept beside the torrent's own and announced to from its next start. How many
    /// were new, or the reason none are taken.
    pub async fn add_trackers(&self, id: Id, typed: &str) -> Result<usize, String> {
        let wanted: Vec<String> = typed
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|a| !a.is_empty())
            .map(str::to_string)
            .collect();
        if wanted.is_empty() {
            return Err("Type a tracker’s address.".into());
        }
        if let Some(bad) = wanted.iter().find(|a| {
            !["http://", "https://", "udp://"]
                .iter()
                .any(|scheme| a.to_ascii_lowercase().starts_with(scheme))
        }) {
            return Err(format!(
                "{bad} is not a tracker’s address (http, https or udp)."
            ));
        }
        let mut added = 0;
        let found = self
            .edit(id, |slot| {
                if !crate::torrent::is_torrent(&slot.entry.url) {
                    return false;
                }
                for address in &wanted {
                    if !slot
                        .entry
                        .trackers
                        .iter()
                        .any(|t| t.eq_ignore_ascii_case(address))
                    {
                        slot.entry_mut().trackers.push(address.clone());
                        added += 1;
                    }
                }
                added > 0
            })
            .await;
        match (found, added) {
            (true, n) => Ok(n),
            _ => Err("Those trackers are already on this torrent.".into()),
        }
    }

    /// A torrent's magnet link (`Entry::magnet`), as `download::Update::Magnet` keeps it. False if
    /// there is no such row, or it has that already.
    pub async fn set_magnet(&self, id: Id, magnet: &str) -> bool {
        self.edit(id, |slot| {
            if slot.entry.magnet.as_deref() == Some(magnet) {
                return false;
            }
            slot.entry_mut().magnet = Some(magnet.to_string());
            true
        })
        .await
    }

    /// Puts a row in a named queue, or takes it out with an empty name.
    pub async fn set_queue(&self, id: Id, queue: &str) -> bool {
        let queue = queue.trim().to_string();
        self.edit(id, |slot| {
            slot.entry_mut().queue = queue;
            true
        })
        .await
    }

    /// Which of a torrent's files are fetched, one tick a file in its
    /// order. Only while it is not running or finished, and never none: a
    /// person stops it, chooses, and starts it again.
    pub async fn set_torrent_files(&self, id: Id, wanted: &[bool]) -> Result<(), String> {
        if !wanted.iter().any(|w| *w) {
            return Err("Tick at least one file.".into());
        }
        let mut why = None;
        let wanted = wanted.to_vec();
        let done = self
            .edit(id, |slot| {
                if matches!(slot.entry.state, State::Running | State::Completed) {
                    why = Some("Stop the download to change which files are fetched.");
                    return false;
                }
                if slot.entry.torrent_files.len() != wanted.len() {
                    why = Some("The torrent’s files are not known yet.");
                    return false;
                }
                for (file, on) in Arc::make_mut(&mut slot.entry_mut().torrent_files)
                    .iter_mut()
                    .zip(&wanted)
                {
                    file.wanted = *on;
                }
                true
            })
            .await;
        match (done, why) {
            (true, _) => Ok(()),
            (false, Some(why)) => Err(why.into()),
            (false, None) => Err("There is no such download.".into()),
        }
    }

    /// Sets when each of a torrent's files is fetched: only
    /// while it is not running, as the choice of files is, and one priority
    /// for each file listed.
    pub async fn set_torrent_priorities(
        &self,
        id: Id,
        priorities: &[crate::torrent::Priority],
    ) -> Result<(), String> {
        let mut why = None;
        let priorities = priorities.to_vec();
        let done = self
            .edit(id, |slot| {
                if matches!(slot.entry.state, State::Running | State::Completed) {
                    why = Some("Stop the download to change which files are fetched.");
                    return false;
                }
                if slot.entry.torrent_files.len() != priorities.len() {
                    why = Some("The torrent’s files are not known yet.");
                    return false;
                }
                for (file, p) in Arc::make_mut(&mut slot.entry_mut().torrent_files)
                    .iter_mut()
                    .zip(&priorities)
                {
                    file.priority = *p;
                }
                true
            })
            .await;
        match (done, why) {
            (true, _) => Ok(()),
            (false, Some(why)) => Err(why.into()),
            (false, None) => Err("There is no such download.".into()),
        }
    }

    /// "Update download link": a new link for a download whose
    /// old one expired. Only while it is not running, and only to something
    /// EDM can fetch. The parts stay; the plan recorded beside them, with the
    /// file's validator, decides whether they belong to the new link's file.
    pub async fn set_url(&self, id: Id, url: &str) -> bool {
        let url = crate::webdav::as_web(url.trim()).into_owned();
        if !accepted(&url) {
            return false;
        }
        self.edit(id, |slot| {
            if slot.entry.state == State::Running || slot.entry.state == State::Completed {
                return false;
            }
            // A sign-in is for the server it came from: an address on
            // another one does not get it.
            let same_server = crate::cookies::SignIn::new(&slot.entry.url, "x=1")
                .and_then(|s| s.for_url(&url).map(|_| ()))
                .is_some();
            if !same_server {
                slot.entry_mut().forget_sign_in();
            }
            slot.entry_mut().url = url;
            slot.entry_mut().target = None;
            slot.entry_mut().connector = None;
            slot.has_its_connector();
            true
        })
        .await
    }

    /// "Redownload": the same address fetched again from nothing.
    pub async fn redownload(&self, id: Id) -> bool {
        self.fetch_again(id, None).await
    }

    /// Fetched again from nothing; with `replacing`, the finished file the
    /// row keeps pointing at until the new version is whole and takes its
    /// place.
    pub(super) async fn fetch_again(&self, id: Id, replacing: Option<String>) -> bool {
        let reset = {
            let mut slots = self.inner.slots.lock().await;
            match slots.get_mut(&id) {
                Some(slot) => {
                    slot.control.cancel();
                    slot.requeue();
                    slot.entry_mut().progress = Progress {
                        downloaded: 0,
                        total: None,
                        speed: 0.0,
                        eta: None,
                        estimated: false,
                    };
                    slot.entry_mut().path = replacing.clone().unwrap_or_default();
                    slot.entry_mut().replaces = replacing;
                    slot.entry_mut().verified = false;
                    // Asked for again by a person: not stopped as the same file as its own
                    // first copy (contract row B73 asks only of a download added).
                    slot.entry_mut().accept_same = true;
                    true
                }
                None => false,
            }
        };
        if reset {
            self.discard_parts(id).await;
            self.kick();
            self.save().await;
        }
        reset
    }

    /// Moves a row up (negative) or down the order the queue is served in.
    pub async fn shift(&self, id: Id, by: isize) -> bool {
        let moved = {
            let mut order = self.inner.order.lock().await;
            match order.iter().position(|x| *x == id) {
                Some(at) => {
                    let to = (at as isize + by).clamp(0, order.len() as isize - 1) as usize;
                    let row = order.remove(at);
                    order.insert(to, row);
                    to != at
                }
                None => false,
            }
        };
        if moved {
            self.save().await;
        }
        moved
    }
}
