// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The phone's services as EDM's window asks for them (`edm_desktop_base::phone::PhoneServices`,
//! gaps rows N3, N6, N9, N10, N12, N17), made of the calls into Android that `android/java.rs`
//! makes through JNI ([`Java`]). What each service does with those calls is decided here, where
//! the host's tests reach it: a finished file indexed before its notification, a failure's with
//! Retry, the wake lock and the ongoing notification together for as long as EDM is busy, its
//! words at most once a second (the foreground service starting and stopping with the
//! notification, `android/service.rs`), the schedule's alarm set only when its time changes, a
//! finished file published to the shared Download folder and the folders EDM writes by path
//! offered to the window's choosers (N9), the connection and battery for the phone's rules
//! (N10), the Trash refused.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use edm_desktop_base::phone::{Busy, PhoneNetwork, PhoneServices};
use edm_desktop_base::quiet::Note;

/// The calls into Android that EDM's services are made of. Each comes from any of EDM's threads
/// (the window's, the engine's); a failure is said in EDM's words, never a panic.
pub trait Java: Send + Sync + 'static {
    /// A message in the shade: `open` is a finished file a tap opens; without one a tap brings
    /// EDM to the front.
    fn post(&self, title: &str, body: &str, open: Option<&str>) -> Result<(), String>;
    /// A failed download's message, with a Retry button that tries row `row` again; a tap
    /// brings EDM to the front.
    fn post_failed(&self, title: &str, body: &str, row: u64) -> Result<(), String>;
    /// Adds the finished file at `path` to the phone's media index, so a tap lends it to
    /// another app by a `content://` address.
    fn index(&self, path: &str) -> Result<(), String>;
    /// Opens the file at `path` with the app the phone opens it with.
    fn open(&self, path: &str) -> Result<(), String>;
    /// Shows where `path` is: the phone's Downloads.
    fn reveal(&self, path: &str) -> Result<(), String>;
    /// Offers the file at `path` to another app through the system's share sheet.
    fn share(&self, path: &str) -> Result<(), String> {
        let _ = path;
        Err("this phone cannot share files from EDM".into())
    }
    /// Offers the files at `paths` to another app together (`SEND_MULTIPLE`, gaps row N23).
    fn share_many(&self, paths: &[String]) -> Result<(), String> {
        let _ = paths;
        Err("this phone cannot share files from EDM".into())
    }
    /// Open with…: the file at `path` in the system's chooser of the apps that open it.
    fn open_with(&self, path: &str) -> Result<(), String> {
        self.open(path)
    }
    /// Whether EDM's window is in front: Android 10 and up let only the app in front read the
    /// clipboard, and answer the others as if it were empty (gaps row N5).
    fn in_front(&self) -> bool;
    /// The activity's own haptic feedback for a long press (gaps row C22).
    fn feel(&self) {}
    /// Keeps EDM's window out of the recent-apps picture and of screenshots while `on` (Lock EDM,
    /// gaps row H19).
    fn secure(&self, on: bool) {
        let _ = on;
    }
    /// Asks for the phone's own screen lock; the answer comes to
    /// `edm_desktop_base::phone::lock::answered`.
    fn ask_unlock(&self) -> Result<(), String> {
        Err("this phone cannot be asked for its screen lock".into())
    }
    /// Whether Remove animations is on (the animator's duration scale is 0).
    fn reduced_motion(&self) -> bool {
        false
    }
    /// The clipboard's text, where there is any.
    fn clipboard(&self) -> Option<String>;
    /// Puts `text` on the clipboard.
    fn set_clipboard(&self, text: &str);
    /// The ongoing notification, put up while anything downloads.
    fn ongoing(&self, title: &str, body: &str) -> Result<(), String>;
    /// Takes the ongoing notification down.
    fn end_ongoing(&self) -> Result<(), String>;
    /// Holds the processor awake while `on` (a partial wake lock), and lets it sleep after.
    fn stay_awake(&self, on: bool) -> Result<(), String>;
    /// Puts the finished file at `path` in the shared `Download/EDM` where it is in one of EDM's
    /// own folders (gaps row N9): where it now is, `None` where it is left, or why it could not
    /// be, the file then kept. Asked on one of the engine's blocking threads.
    fn publish(&self, path: &Path) -> Result<Option<PathBuf>, String>;
    /// The phone's connection and battery now, for its rules (gaps row N10); what a call could
    /// not read is unknown, which holds nothing.
    fn network(&self) -> PhoneNetwork;
    /// Whether the screen is on (`PowerManager.isInteractive`); `None` where it could not be read
    /// (gaps row C5e).
    fn screen_on(&self) -> Option<bool> {
        None
    }
    /// Sets the schedule's alarm for `at` (milliseconds since 1970), or clears it.
    fn alarm(&self, at: Option<i64>) -> Result<(), String>;
    /// The time now, in milliseconds since 1970.
    fn now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| {
                i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
            })
    }
}

/// The ongoing notification's second line where [`Busy::words`] has none.
pub const ONGOING_BODY: &str = "Tap to see the downloads";

/// How often the ongoing notification's words change at most: its speed moves many times a
/// second, and a phone redraws its shade for each change.
pub const ONGOING_EVERY: Duration = Duration::from_secs(1);

/// How long a finished file's notification waits for the media index to take the file.
const INDEX_WAIT: Duration = Duration::from_millis(1500);

/// EDM's [`PhoneServices`] over the phone's [`Java`] side: what `android_main` hands to
/// `edm_desktop_base::phone::set_phone` before EDM's window starts.
pub struct Phone<J> {
    java: Arc<J>,
    index_wait: Duration,
    places: Places,
    /// The schedule's alarm as last set (`None` before the first).
    armed: Mutex<Option<Option<i64>>>,
    ongoing: Mutex<Ongoing>,
    /// The connection as last read (`network`): a change of it is told to the engine.
    seen_network: Mutex<Option<PhoneNetwork>>,
}

/// The wake lock and the ongoing notification as last set.
#[derive(Default)]
pub struct Ongoing {
    /// Whether the wake lock is held and the notification up.
    held: bool,
    /// The words last shown, and when.
    shown: Option<((String, String), Instant)>,
}

/// What the phone is to do as EDM's busyness is told.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// Take the wake lock and put the notification up with these words.
    Hold(String, String),
    /// Change the notification's words.
    Say(String, String),
    /// Take the notification down and let the wake lock go.
    Let,
    /// Nothing changes.
    Keep,
}

impl Ongoing {
    /// What to do at `now` when EDM's busyness is `words` (`None`: nothing keeps it busy): the
    /// wake lock and the notification taken and let go at once, the words changed only where
    /// they differ and at most once each [`ONGOING_EVERY`].
    pub fn step(&mut self, words: Option<(String, String)>, now: Instant) -> Step {
        match words {
            None if self.held => {
                *self = Ongoing::default();
                Step::Let
            }
            None => Step::Keep,
            Some((title, body)) if !self.held => {
                self.held = true;
                self.shown = Some(((title.clone(), body.clone()), now));
                Step::Hold(title, body)
            }
            Some(words) => match &self.shown {
                Some((said, at)) if *said == words || now.duration_since(*at) < ONGOING_EVERY => {
                    Step::Keep
                }
                _ => {
                    self.shown = Some((words.clone(), now));
                    Step::Say(words.0, words.1)
                }
            },
        }
    }
}

/// The notification's title and second line for `busy`, in EDM's words.
fn ongoing_words(busy: &Busy) -> (String, String) {
    let (title, more) = busy.words();
    (title, more.unwrap_or_else(|| ONGOING_BODY.to_owned()))
}

/// The folders of the phone's storage EDM writes by their path (gaps row N9), worked out once as
/// EDM starts (`android/storage.rs`, decided in `storage::places`): on Android 10 and up a
/// folder of the storage picker's is an address only that picker's permission opens, not a
/// path the engine can resume a segmented download in, so these are what Browse… offers and
/// where a file EDM writes for the person goes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places {
    /// EDM's own folder on the phone's storage (`Android/data/com.edm.android/files/Download/EDM`),
    /// where downloads go; a finished file in it is published to `Download/EDM`.
    pub own: Option<PathBuf>,
    /// Where a file EDM writes for the person goes (Export, Back up EDM): the shared
    /// `Download/EDM` where EDM can write a file there by path (Android 11 and up), else EDM's own
    /// folder.
    pub save: Option<PathBuf>,
}

impl Places {
    /// Where new downloads go by default: EDM's own folder.
    pub fn first(&self) -> Option<&PathBuf> {
        self.own.as_ref()
    }
}

impl<J: Java> Phone<J> {
    /// The services over `java`.
    pub fn new(java: J) -> Self {
        Phone {
            java: Arc::new(java),
            index_wait: INDEX_WAIT,
            places: Places::default(),
            armed: Mutex::new(None),
            ongoing: Mutex::default(),
            seen_network: Mutex::new(None),
        }
    }

    /// The services, with the folders EDM can write by path.
    pub fn with_places(mut self, places: Places) -> Self {
        self.places = places;
        self
    }
}

impl<J: Java> PhoneServices for Phone<J> {
    fn notify(&self, note: Note) {
        let Note {
            title,
            body,
            path,
            retry,
        } = note;
        // A failure: Retry on it, which tries the row again as the window's Retry does.
        if let (None, Some(row)) = (&path, retry) {
            let _ = self.java.post_failed(&title, &body, row);
            return;
        }
        let Some(path) = path else {
            // Without the permission to notify, the window still shows it.
            let _ = self.java.post(&title, &body, None);
            return;
        };
        // A finished file is added to the media index first, so the tap lends it by a
        // `content://` address; the index takes a moment, so the notification waits for it
        // off the caller's thread.
        let _ = self.java.index(&path);
        let java = Arc::clone(&self.java);
        let wait = self.index_wait;
        let posted = std::thread::Builder::new()
            .name("edm-notify".into())
            .spawn(move || {
                std::thread::sleep(wait);
                let _ = java.post(&title, &body, Some(&path));
            });
        drop(posted);
    }

    fn open(&self, path: &str) -> Result<(), String> {
        self.java.open(path)
    }

    fn reveal(&self, path: &str) -> Result<(), String> {
        self.java.reveal(path)
    }

    fn share(&self, path: &str) -> Result<(), String> {
        self.java.share(path)
    }

    fn share_many(&self, paths: &[String]) -> Result<(), String> {
        self.java.share_many(paths)
    }

    fn open_with(&self, path: &str) -> Result<(), String> {
        self.java.open_with(path)
    }

    /// A phone has no Trash EDM can reach: Delete file deletes the file itself (the question
    /// before it says so), and the phone's media index forgets it, so the Files app and the
    /// gallery do not list a file that is gone.
    fn trash(&self, path: &str) -> Result<(), String> {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("could not delete it: {e}")),
        }
        // Scanning a path whose file is gone takes it out of the index.
        let _ = self.java.index(path);
        Ok(())
    }

    fn clipboard(&self) -> Option<String> {
        self.java.clipboard().filter(|text| !text.is_empty())
    }

    fn clipboard_readable(&self) -> bool {
        self.java.in_front()
    }

    fn set_clipboard(&self, text: &str) {
        self.java.set_clipboard(text);
    }

    fn keep_awake(&self, on: bool) {
        // Android's `awake` watch tells `busy`; on or off alone is busy with nothing counted.
        self.busy(on.then(Busy::default));
    }

    fn busy(&self, summary: Option<Busy>) {
        let words = summary.as_ref().map(ongoing_words);
        let step = match self.ongoing.lock() {
            Ok(mut ongoing) => ongoing.step(words, Instant::now()),
            Err(poisoned) => poisoned.into_inner().step(words, Instant::now()),
        };
        // A refusal (no permission to notify yet) leaves the wake lock to do its part.
        match step {
            Step::Hold(title, body) => {
                let _ = self.java.stay_awake(true);
                let _ = self.java.ongoing(&title, &body);
            }
            Step::Say(title, body) => {
                let _ = self.java.ongoing(&title, &body);
            }
            Step::Let => {
                let _ = self.java.end_ongoing();
                let _ = self.java.stay_awake(false);
            }
            Step::Keep => {}
        }
    }

    fn publish(&self, path: &Path) -> Result<Option<PathBuf>, String> {
        self.java.publish(path)
    }

    fn felt(&self) {
        self.java.feel();
    }

    fn in_front(&self) -> bool {
        self.java.in_front()
    }

    fn secure(&self, on: bool) {
        self.java.secure(on);
    }

    fn ask_unlock(&self) -> Result<(), String> {
        self.java.ask_unlock()
    }

    fn reduced_motion(&self) -> bool {
        self.java.reduced_motion()
    }

    fn wrote(&self, path: &Path) -> Option<PathBuf> {
        // Written in EDM's own folder, which no other app reads, the file is put in the shared
        // Download folder as a finished download is (gaps row N9: Export and Back up on Android
        // 10); a file anywhere else is left (`Ok(None)`), and so is one that could not be
        // published, whole where it was.
        if let Ok(Some(now)) = self.java.publish(path) {
            return Some(now);
        }
        // Written by path into the shared Download folder, the file is not in the media
        // index until it is told: the system's picker did not show Export's list (2026-11-22).
        let _ = self.java.index(&path.to_string_lossy());
        None
    }

    fn screen_on(&self) -> Option<bool> {
        self.java.screen_on()
    }

    fn network(&self) -> PhoneNetwork {
        let now = self.java.network();
        let before = edm_core::lock(&self.seen_network).replace(now);
        // Wi-Fi to mobile data or back: a torrent's swarm is asked again on the new network at
        // once, rather than at the engine's next look at the addresses (gaps rows N8, N10).
        if network_moved(before, now) {
            edm_core::network_changed();
        }
        now
    }

    fn download_folders(&self) -> Result<Vec<PathBuf>, String> {
        Ok(self.places.own.iter().cloned().collect())
    }

    fn save_folder(&self) -> Result<PathBuf, String> {
        self.places
            .save
            .as_ref()
            .or_else(|| self.places.first())
            .cloned()
            .ok_or_else(|| "this phone gave EDM no folder on its storage to save in".into())
    }

    fn next_start(&self, minutes: Option<u32>) {
        let at = minutes.map(|minutes| crate::wakeup::alarm_at(self.java.now(), minutes));
        let mut armed = edm_core::lock(&self.armed);
        if *armed == Some(at) {
            return;
        }
        // Kept only once set, so a refusal is tried again at the next look.
        if self.java.alarm(at).is_ok() {
            *armed = Some(at);
        }
    }
}

/// Whether the phone moved to another kind of connection between two reads: Wi-Fi or a cable
/// and mobile data, or metered and not. Not the first read, and not a part going unknown.
fn network_moved(before: Option<PhoneNetwork>, now: PhoneNetwork) -> bool {
    let Some(before) = before else {
        return false;
    };
    let differs = |a: Option<bool>, b: Option<bool>| matches!((a, b), (Some(a), Some(b)) if a != b);
    differs(before.wifi, now.wifi) || differs(before.metered, now.metered)
}

#[cfg(test)]
mod tests;
