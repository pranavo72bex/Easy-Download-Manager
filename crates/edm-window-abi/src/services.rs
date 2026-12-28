// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

use edm_desktop_base::desktop::WindowServices;
use edm_desktop_base::quiet::Note;

pub struct Services;

impl WindowServices for Services {
    fn clipboard(&self) -> Option<String> {
        None
    }

    fn set_clipboard(&self, _text: &str) {}

    fn copies_through_window(&self) -> bool {
        false
    }

    fn say(&self, _note: Note) {}
}
