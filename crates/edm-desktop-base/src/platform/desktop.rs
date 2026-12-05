// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The desktop's own services, as the application asks for them
//! ([`Platform`]): the login item, the Trash, notifications held while the
//! person is busy, the sounds, opening and showing files, and When done.
//! What a window toolkit's crates do (the clipboard and, away from Windows,
//! posting a notification) the window supplies through [`WindowServices`],
//! so that any window can use the rest. The file choosers are the window's
//! own panels, which answer later, and not asked through here. On a phone
//! (`android.rs`) a file is opened and its folder shown through the app
//! (`phone`), and there is no login item, Trash or folder chooser.

use std::path::Path;

use edm_shell::app::backend::Platform;
#[cfg(not(target_os = "android"))]
use edm_shell::shell;

#[cfg(not(target_os = "android"))]
use crate::login::{login_item_program, login_launcher};
use crate::power::{Report, WhenDone};
use crate::quiet::Note;

// What only one system does, in a file of its own.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::{file_chooser_portal, show_item};
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::say_on_windows;
// On a phone, opening a file and showing its folder are the app's.
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
use android as shell;

/// What only the window's own crates can do for [`Desktop`].
pub trait WindowServices: Send + Sync {
    /// The clipboard's text, if it holds any.
    fn clipboard(&self) -> Option<String>;
    /// Puts `text` on the clipboard.
    fn set_clipboard(&self, text: &str);
    /// Whether EDM's own copies go through the window's clipboard rather
    /// than [`WindowServices::set_clipboard`] (`Platform::copies_through_window`).
    fn copies_through_window(&self) -> bool {
        false
    }
    /// Posts a notification, one whose click opens its file where it names
    /// one. Not called on Windows, where EDM posts its own toasts.
    fn say(&self, note: Note);
}

/// The desktop's own services, with the window's in `window`.
pub struct Desktop<W> {
    /// What the window supplies.
    pub window: W,
}

impl<W: WindowServices> Desktop<W> {
    /// Says a held or a new notification: on Windows EDM's own toast,
    /// elsewhere the window's.
    fn say(&self, note: Note) {
        #[cfg(windows)]
        {
            let _ = &self.window;
            say_on_windows(note);
        }
        #[cfg(not(windows))]
        self.window.say(note);
    }
}

impl<W: WindowServices> Platform for Desktop<W> {
    /// Only when the setting and the system disagree — or when the login
    /// item starts another copy of EDM that is gone (the app moved, or was
    /// removed and installed elsewhere) and this one may claim it
    /// (`autostart::takes_over`, `autostart::may_claim`: a release build,
    /// not a test's EDM). A copy still there keeps it, so two installed
    /// copies do not take it from each other at every launch. Registering
    /// writes the path of the running binary, so a copy that will not be
    /// there at the next login, or that macOS keeps from starting there, is
    /// refused (`autostart::refused_at_login`). Not being able to read the
    /// state is fatal only for registering: a login item that cannot be
    /// read must still be one a person can get rid of.
    #[cfg(not(target_os = "android"))]
    fn set_login_item(&self, wanted: bool) -> Result<(), String> {
        // Linux's entry is EDM's own: see `autostart`.
        if cfg!(target_os = "linux") {
            return crate::autostart::set(wanted).map_err(String::from);
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        if wanted {
            let home = edm_core::folders::home_variable().unwrap_or_default();
            if let Some(why) = crate::autostart::refused_at_login(
                &exe,
                &home,
                cfg!(target_os = "macos"),
                edm_shell::register::mounted_read_only,
            ) {
                return Err(why);
            }
        }
        let launcher = login_launcher(&exe)?;
        match launcher.is_enabled() {
            Ok(now) if now == wanted => {
                let gone = wanted
                    && login_item_program().is_some_and(|found| {
                        crate::autostart::takes_over(
                            &found,
                            &exe,
                            crate::autostart::may_claim(),
                            |p| p.exists(),
                        )
                    });
                if !gone {
                    return Ok(());
                }
                // Enabled for a copy that is gone: written again for this one.
            }
            Ok(_) => {}
            Err(e) if wanted => return Err(e.to_string()),
            Err(_) => {}
        }
        if wanted {
            launcher.enable()
        } else {
            launcher.disable()
        }
        .map_err(|e| e.to_string())
    }

    /// A phone starts no app at login: one asked for is refused in words.
    #[cfg(target_os = "android")]
    fn set_login_item(&self, wanted: bool) -> Result<(), String> {
        android::login_item(wanted)
    }

    /// To the Recycle Bin or the Trash, not erased: a file deleted by a
    /// mistake can be put back.
    #[cfg(not(target_os = "android"))]
    fn trash(&self, path: &str) -> Result<(), String> {
        // The Recycle Bin is the shell's: a long path goes as its short form.
        trash::delete(edm_shell::shell::for_shell(path)).map_err(|e| e.to_string())
    }

    /// A phone's own, where the app has one; else refused and the file kept.
    #[cfg(target_os = "android")]
    fn trash(&self, path: &str) -> Result<(), String> {
        crate::phone::trash(path)
    }

    /// Posted from a thread of its own: on macOS, `show` waits on the
    /// system for about two seconds, and called from the window's thread
    /// every finished download froze the window that long (several at once,
    /// 25 seconds). Found by `scripts/ui-shot.py` and a `sample` of the
    /// stuck process.
    fn notify(&self, title: &str, body: &str) {
        // Held while a fullscreen app, a presentation or Focus Assist has
        // the person's attention, and said when it does not.
        let note = Note {
            title: title.to_string(),
            body: body.to_string(),
            path: None,
            retry: None,
        };
        if let Some(note) = crate::quiet::offer(note) {
            self.say(note);
        }
    }

    fn tick(&self) {
        for note in crate::quiet::due_notes() {
            self.say(note);
        }
    }

    /// As `notify`, and a click on it opens the file, where the system
    /// says which was clicked: Linux's notification servers and Windows'
    /// toasts do. macOS says so only to a sender that waits on it in step,
    /// which can hold a thread for as long as the notification is kept, so
    /// there a click brings EDM forward, as the system does by itself.
    fn notify_file(&self, title: &str, body: &str, path: &str) {
        let note = Note {
            title: title.to_string(),
            body: body.to_string(),
            path: Some(path.to_string()),
            retry: None,
        };
        if let Some(note) = crate::quiet::offer(note) {
            self.say(note);
        }
    }

    /// As `notify`, with a Retry button where the system draws one: Linux's
    /// servers, macOS's centre and Windows' toasts (gaps row U15).
    fn notify_failure(&self, title: &str, body: &str, id: u64) {
        let note = Note {
            title: title.to_string(),
            body: body.to_string(),
            path: None,
            retry: Some(id),
        };
        if let Some(note) = crate::quiet::offer(note) {
            self.say(note);
        }
    }

    fn chime(&self) {
        // A sound that comes late is only noise: not while the person is busy.
        if !crate::quiet::quiet_now() {
            crate::power::chime();
        }
    }

    fn alert(&self) {
        if !crate::quiet::quiet_now() {
            crate::power::alert();
        }
    }

    fn play_file(&self, path: &str) {
        if !crate::quiet::quiet_now() && !crate::power::play_file(path) {
            crate::power::chime();
        }
    }

    fn idle_seconds(&self) -> Option<u64> {
        crate::idle::seconds_idle()
    }

    fn clipboard(&self) -> Option<String> {
        self.window.clipboard()
    }

    fn set_clipboard(&self, text: &str) {
        self.window.set_clipboard(text)
    }

    fn copies_through_window(&self) -> bool {
        self.window.copies_through_window()
    }

    fn reveal(&self, path: &str) -> Result<(), String> {
        shell::reveal_in_folder(path)
    }

    fn open(&self, path: &str) -> Result<(), String> {
        shell::open_file(path)
    }

    fn open_later(&self, path: &str, report: Report) {
        let path = path.to_string();
        std::thread::spawn(move || {
            if let Err(e) = shell::open_file(&path) {
                report(e);
            }
        });
    }

    fn reveal_later(&self, path: &str, report: Report) {
        let path = path.to_string();
        std::thread::spawn(move || {
            // The file manager's own "show this file", selected in its
            // folder, where one answers on the session bus; otherwise the
            // folder alone.
            #[cfg(target_os = "linux")]
            if Path::new(&path).exists() && show_item(&path) {
                return;
            }
            if let Err(e) = shell::reveal_in_folder(&path) {
                report(e);
            }
        });
    }

    fn power(&self, action: WhenDone, report: Report) -> Result<(), String> {
        crate::power::run(action, report).map_err(String::from)
    }

    fn open_with(&self, path: &str, app: &Path) -> Result<(), String> {
        shell::open_with(path, app)
    }

    /// On Linux the chooser is the desktop portal's, else zenity's; with
    /// neither, the window's panel answers as if cancelled. On a phone the
    /// window's own (gaps row N9): the system's document picker for a file,
    /// the folders EDM can download into for a folder. Elsewhere the system
    /// has one.
    fn can_choose_folder(&self) -> bool {
        #[cfg(target_os = "linux")]
        return edm_shell::app::backend::chooser_here(
            file_chooser_portal(),
            std::env::var_os("PATH").as_deref(),
        );
        #[cfg(not(target_os = "linux"))]
        true
    }
}
