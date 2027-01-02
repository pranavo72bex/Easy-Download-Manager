// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! `window.json` in EDM's home: where and as large as the main window was left, for both
//! windows. `x` and `y` count from the top-left corner of the display named (on Windows, from
//! the main one's).

use std::path::Path;

/// The file, in EDM's home.
const FILE: &str = edm_core::paths::WINDOW;

/// The file's format number (`edm_core::saved`): 1, the frame's fields beside `format`.
const FORMAT: u32 = 1;

/// A window's frame, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// From the display's left edge.
    pub x: f32,
    /// From its top edge.
    pub y: f32,
    /// Its width, not zoomed.
    pub width: f32,
    /// Its height, not zoomed.
    pub height: f32,
    /// Whether it filled the display.
    pub zoomed: bool,
    /// The display's number, on a Mac.
    pub display: Option<u64>,
}

/// The frame kept at the last quit, if there is one that reads.
pub fn kept(home: &Path) -> Option<Frame> {
    read(&std::fs::read_to_string(home.join(FILE)).ok()?)
}

/// Keeps `frame` for the next start. Not being able to is not worth a word: the window opens
/// in the middle then.
pub fn keep(home: &Path, frame: &Frame) {
    let _ = std::fs::create_dir_all(home);
    let _ = edm_core::write_atomic(&home.join(FILE), written(frame).as_bytes());
}

fn read(text: &str) -> Option<Frame> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let number = |key: &str| {
        value
            .get(key)?
            .as_f64()
            .filter(|n| n.is_finite())
            .map(|n| n as f32)
    };
    Some(Frame {
        x: number("x")?,
        y: number("y")?,
        width: number("width")?,
        height: number("height")?,
        zoomed: value.get("state").and_then(|s| s.as_str()) == Some("zoomed"),
        display: value.get("display").and_then(|d| d.as_u64()),
    })
}

fn written(frame: &Frame) -> String {
    serde_json::json!({
        "format": FORMAT,
        "x": frame.x,
        "y": frame.y,
        "width": frame.width,
        "height": frame.height,
        "state": if frame.zoomed { "zoomed" } else { "windowed" },
        "display": frame.display,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_kept_reads_back_as_it_was() {
        let windowed = Frame {
            x: 120.0,
            y: 80.0,
            width: 900.0,
            height: 600.0,
            zoomed: false,
            display: Some(7),
        };
        assert_eq!(read(&written(&windowed)), Some(windowed));
        let zoomed = Frame {
            zoomed: true,
            display: None,
            ..windowed
        };
        assert_eq!(read(&written(&zoomed)), Some(zoomed));
        assert_eq!(read("{}"), None);
        assert_eq!(read("not json"), None);
        assert_eq!(
            edm_core::saved::format_of(written(&windowed).as_bytes()),
            FORMAT
        );
        // A file from before the numbers reads the same.
        let old = r#"{"x": 120, "y": 80, "width": 900, "height": 600, "state": "windowed"}"#;
        assert_eq!(
            read(old),
            Some(Frame {
                display: None,
                ..windowed
            })
        );
    }
}
