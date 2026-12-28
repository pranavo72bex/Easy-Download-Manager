// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Mutex;

use edm_desktop_base::desktop::WindowServices;
use edm_desktop_base::quiet::Note;

pub struct Services;

/// Held for as long as the window runs: on Linux the copied text is served by the
/// `arboard::Clipboard` that put it there, and would go with it.
static COPIER: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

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
        None
    }

    fn set_clipboard(&self, text: &str) {
        copy(text);
    }

    fn copies_through_window(&self) -> bool {
        false
    }

    fn say(&self, _note: Note) {}
}
