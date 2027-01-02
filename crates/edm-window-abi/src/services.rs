// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Mutex;

use edm_desktop_base::desktop::WindowServices;
use edm_desktop_base::quiet::Note;

pub struct Services;

/// Held for as long as the window runs: on Linux the copied text is served by the
/// `arboard::Clipboard` that put it there, and would go with it.
static COPIER: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

/// Where a test keeps the notes' titles, so that none is posted to the person's desktop.
#[doc(hidden)]
pub static NOTES_KEPT: Mutex<Option<Vec<String>>> = Mutex::new(None);

/// Puts `text` on the clipboard; whether it is there.
pub(crate) fn copy(text: &str) -> bool {
    let mut copier = edm_core::lock(&COPIER);
    if copier.is_none() {
        *copier = arboard::Clipboard::new().ok();
    }
    copier.as_mut().is_some_and(|c| c.set_text(text).is_ok())
}

impl WindowServices for Services {
    fn clipboard(&self) -> Option<String> {
        arboard::Clipboard::new().ok()?.get_text().ok()
    }

    fn set_clipboard(&self, text: &str) {
        copy(text);
    }

    fn copies_through_window(&self) -> bool {
        false
    }

    /// Claimed at the first note, not at the start: before the window's own start the claim made
    /// the system look for a bundle a bare program does not have, and EDM stopped.
    fn say(&self, note: Note) {
        if let Some(kept) = edm_core::lock(&NOTES_KEPT).as_mut() {
            kept.push(note.title);
            return;
        }
        #[cfg(not(windows))]
        {
            static CLAIMED: std::sync::Once = std::sync::Once::new();
            CLAIMED.call_once(edm_desktop_base::platform::notify::claim);
            edm_desktop_base::platform::notify::say(note);
        }
    }
}
