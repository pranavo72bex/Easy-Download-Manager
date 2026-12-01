// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The one place a screen asks how wide its window is (gaps row V9). A screen that measured
//! the width itself could forget the text size, and then lay out unlike the rest of the window.

use gpui::Window;

pub use crate::window::narrow::WidthClass;

/// The class of `window`: its width in points of EDM's design, at the text size in force. At
/// 200% a window 600 points wide holds what 300 would at 100%, so it takes the phone's layout
/// rather than a list squeezed beside the side panel (gaps row V15).
pub fn width_class(window: &Window) -> WidthClass {
    crate::window::narrow::width_class_at(
        f32::from(window.viewport_size().width) / crate::window::zoom::factor(),
    )
}

/// Whether `window` is laid out as a phone's.
pub fn is_narrow(window: &Window) -> bool {
    width_class(window) == WidthClass::Compact
}

#[cfg(test)]
mod tests {
    /// Closes V9's condition: no screen outside `widgets/` works out its own width class.
    #[test]
    fn only_widgets_ask_the_width_class() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut stack = vec![src.clone()];
        let mut found = Vec::new();
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("read src") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let rel = path.strip_prefix(&src).expect("under src");
                // The definitions, and their own tests.
                if rel.starts_with("widgets") || rel == std::path::Path::new("window/narrow.rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                if ["is_narrow(", "narrow_at(", "width_class_at("]
                    .iter()
                    .any(|call| {
                        text.lines()
                            .any(|l| l.contains(call) && !l.contains("widgets::layout::"))
                    })
                {
                    found.push(rel.display().to_string());
                }
            }
        }
        assert!(
            found.is_empty(),
            "width class worked out outside widgets/layout.rs: {found:?}"
        );
    }
}
