// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Whether the person asked their system for less motion: macOS's Reduce motion
//! (Accessibility › Display), Windows' "Show animations in Windows" turned off, GNOME's
//! animations turned off or KDE's animation speed at 0, Android's Remove animations. EDM's window
//! then moves nothing that is not needed, asked again each time the window comes in front, as the
//! setting can change while EDM runs. Asking may wait on a tool (`gsettings`, `kreadconfig6`), so
//! the window asks off its own thread (`edm-gpui`'s `follow_motion_later`) and each tool is given a
//! second and a half.

/// Whether the system asks for reduced motion now.
pub fn reduced() -> bool {
    ask()
}

#[cfg(target_os = "macos")]
fn ask() -> bool {
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{class, msg_send};
    // SAFETY: plain AppKit messages to the shared workspace, which lives for the process.
    unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        let Some(workspace) = workspace.as_ref() else {
            return false;
        };
        let reduced: Bool = msg_send![workspace, accessibilityDisplayShouldReduceMotion];
        reduced.as_bool()
    }
}

#[cfg(windows)]
fn ask() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION,
    };
    let mut on: i32 = 1;
    // SAFETY: `on` is a local BOOL the call writes, as SPI_GETCLIENTAREAANIMATION asks.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut on as *mut i32).cast(),
            0,
        )
    };
    read != 0 && on == 0
}

/// How long a desktop's settings tool may take before its answer is dropped: a slow or hung
/// `gsettings` or `kreadconfig6` must not hold a read of the setting for good.
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
const TOOL_WAIT: std::time::Duration = std::time::Duration::from_millis(1500);

/// The standard output of `program args`, or `None` where it is not there, fails or takes longer
/// than `limit` (the child is then killed).
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn output_within(program: &str, args: &[&str], limit: std::time::Duration) -> Option<String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::Instant;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        out.read_to_string(&mut text).ok().map(|_| text)
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return status
                    .success()
                    .then(|| reader.join().ok().flatten())
                    .flatten();
            }
            Ok(None) if start.elapsed() < limit => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// GNOME's `gsettings get org.gnome.desktop.interface enable-animations` says animations are off.
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn gnome_says_off(reply: &str) -> bool {
    reply.trim() == "false"
}

/// KDE's `AnimationDurationFactor` (System Settings › Animation speed) is 0 when animations are off.
#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn kde_says_off(reply: &str) -> bool {
    reply
        .trim()
        .parse::<f64>()
        .is_ok_and(|factor| factor == 0.0)
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
fn ask() -> bool {
    let gnome = output_within(
        "gsettings",
        &["get", "org.gnome.desktop.interface", "enable-animations"],
        TOOL_WAIT,
    );
    if gnome.as_deref().is_some_and(gnome_says_off) {
        return true;
    }
    ["kreadconfig6", "kreadconfig5"].iter().any(|tool| {
        output_within(
            tool,
            &["--group", "KDE", "--key", "AnimationDurationFactor"],
            TOOL_WAIT,
        )
        .as_deref()
        .is_some_and(kde_says_off)
    })
}

#[cfg(all(test, unix, not(target_os = "macos"), not(target_os = "android")))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn each_desktops_reply_is_read() {
        assert!(gnome_says_off("false\n"));
        assert!(!gnome_says_off("true\n"));
        assert!(!gnome_says_off(""));
        assert!(kde_says_off("0\n"));
        assert!(kde_says_off("0.0"));
        assert!(!kde_says_off("1\n"));
        assert!(!kde_says_off("0.5"));
        assert!(!kde_says_off(""));
        assert!(!kde_says_off("not a number"));
    }

    #[test]
    fn a_slow_tool_is_given_up_on_at_the_limit() {
        let start = Instant::now();
        let got = output_within("sleep", &["5"], Duration::from_millis(100));
        assert_eq!(got, None);
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "{:?}",
            start.elapsed()
        );
    }

    #[test]
    fn a_tool_that_answers_is_read_and_a_missing_one_is_none() {
        let got = output_within("echo", &["false"], Duration::from_secs(5));
        assert_eq!(got.as_deref().map(str::trim), Some("false"));
        assert_eq!(
            output_within("edm-no-such-tool", &[], Duration::from_secs(1)),
            None
        );
    }
}

/// The phone's Remove animations, asked of its Java side (`phone::PhoneServices`); none before
/// the phone's services are set.
#[cfg(target_os = "android")]
fn ask() -> bool {
    crate::platform::phone::phone().is_some_and(|phone| phone.reduced_motion())
}
