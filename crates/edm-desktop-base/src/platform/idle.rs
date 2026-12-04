// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! How long nobody has used the computer (gaps row C5a): the last key or mouse movement, as
//! the system keeps it. "Only while I'm at the computer" (Options › Advanced) reads it to lift
//! the speed limit while nobody is there.
//!
//! * Windows: `GetLastInputInfo`, against the tick count.
//! * macOS: `CGEventSourceSecondsSinceLastEventType`, any input, in the session.
//! * Linux: Mutter's `org.gnome.Mutter.IdleMonitor.GetIdletime` on the session bus (GNOME;
//!   another desktop does not answer, which is unknown).
//! * Android: none while the screen is on, a long time while it is off (`phone::idle_seconds`).
//! * Elsewhere, unknown: `None`, which counts as someone there.

#[cfg(test)]
mod tests;

/// Seconds since the last input at the computer, or `None` where the system does not say.
pub fn seconds_idle() -> Option<u64> {
    #[cfg(windows)]
    {
        on_windows::seconds_idle()
    }
    #[cfg(target_os = "macos")]
    {
        on_macos::seconds_idle()
    }
    #[cfg(target_os = "linux")]
    {
        on_linux::seconds_idle()
    }
    #[cfg(target_os = "android")]
    {
        crate::phone::idle_seconds()
    }
    #[cfg(not(any(
        windows,
        target_os = "macos",
        target_os = "linux",
        target_os = "android"
    )))]
    {
        None
    }
}

/// Whole seconds in `milliseconds`.
#[cfg(any(windows, target_os = "linux", test))]
fn of_millis(milliseconds: u64) -> u64 {
    milliseconds / 1000
}

/// Whole seconds of idle time from a system's real number of seconds; `None` for one that
/// cannot be a time (negative, not a number, or infinite).
#[cfg(any(target_os = "macos", test))]
fn of_seconds(seconds: f64) -> Option<u64> {
    (seconds.is_finite() && seconds >= 0.0).then_some(seconds as u64)
}

/// Milliseconds between two readings of Windows' 32-bit tick count, which wraps about every
/// 49 days: the wrap is not a long idle time.
#[cfg(any(windows, test))]
fn ticks_between(now: u32, last_input: u32) -> u64 {
    u64::from(now.wrapping_sub(last_input))
}

#[cfg(windows)]
mod on_windows {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    pub(super) fn seconds_idle() -> Option<u64> {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // SAFETY: `info` is a local whose size is named in its first field, which is what the
        // call needs; nothing is kept from it.
        let read = unsafe { GetLastInputInfo(&mut info) };
        if read == 0 {
            return None;
        }
        // SAFETY: a plain call that takes nothing.
        let now = unsafe { GetTickCount() };
        Some(super::of_millis(super::ticks_between(now, info.dwTime)))
    }
}

#[cfg(target_os = "macos")]
mod on_macos {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        /// `state`: 0 is the whole login session's input; `event_type`: all ones is any event.
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
    }

    pub(super) fn seconds_idle() -> Option<u64> {
        // SAFETY: a plain call with two numbers that returns a number.
        let seconds = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
        super::of_seconds(seconds)
    }
}

#[cfg(target_os = "linux")]
mod on_linux {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    /// Asked at most this often: the schedule's tick runs several times a second.
    const ASK_EVERY: Duration = Duration::from_secs(5);

    /// What was last asked, and when.
    static LAST: Mutex<Option<(Instant, Option<u64>)>> = Mutex::new(None);

    pub(super) fn seconds_idle() -> Option<u64> {
        let mut last = LAST.lock().ok()?;
        if let Some((at, said)) = *last {
            if at.elapsed() < ASK_EVERY {
                return said.map(|s| s + at.elapsed().as_secs());
            }
        }
        let said = ask();
        *last = Some((Instant::now(), said));
        said
    }

    /// Mutter's idle time in milliseconds, from the session bus; `None` with no bus or no Mutter.
    fn ask() -> Option<u64> {
        let connection = zbus::blocking::Connection::session().ok()?;
        let reply = connection
            .call_method(
                Some("org.gnome.Mutter.IdleMonitor"),
                "/org/gnome/Mutter/IdleMonitor/Core",
                Some("org.gnome.Mutter.IdleMonitor"),
                "GetIdletime",
                &(),
            )
            .ok()?;
        let milliseconds: u64 = reply.body().deserialize().ok()?;
        Some(super::of_millis(milliseconds))
    }
}
