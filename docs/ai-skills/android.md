# The phone app (Android)

EDM on Android is the same Rust and the same GPUI window as the desktop, in the phone's layout
(under 600 points wide), inside a small Java shell. Android 10 (API 29) and up only.

## Where things are

- `crates/edm-android/src/`: the Rust side: `android.rs` (the activity's life and the window),
  `phone.rs` (what is the phone's own: notifications, sharing, storage), `storage.rs`,
  `wakeup.rs`, `sealed.rs`.
- `crates/edm-android/java/` and `crates/edm-android/android/`: the Java shell and the Gradle
  project (`app/build.gradle.kts`).
- The window itself is `crates/edm-gpui` ([desktop.md](desktop.md)): a phone change is usually
  a window change at narrow width, and must not break the desktop's layout.
- `docs/android.md`: how it is built, run and what has been seen on real phones.

## How to test

- `cargo test -p edm-android` runs on the runner (no phone needed).
- The phone's layout: edm-gpui's window tests at phone width (the sweep's narrow widths, and
  the tests named for a phone, e.g. `on_a_phone_…`), with the worst cases in
  `.claude/skills/break/scenarios.md` (the largest text size, a long name, right to left).
- The pull request runs "Android, the engine built" (`android.yml`): `cargo ndk` check and
  clippy for arm64-v8a and x86_64, the tests, and the APK. Code behind
  `#[cfg(target_os = "android")]` is only compiled there: read it carefully, it is not built
  on Linux.

## Traps

- Touch targets are at least 48 dp; nothing needs a hover; Back steps back (a page to its
  list, a dialog closed), never out of the app unexpectedly.
- No new Android permission: a feature that needs one is not one for a bot.
- An emulator has no vibration and the Mac's emulator draws no window: what only a real phone
  can show is not claimed done.

## Lessons

- 2026-12-10: Background download implementation (foreground service, ongoing notification, wake lock) exists in crates/edm-android and crates/edm-desktop-base but was never compiled for Android target; all host tests pass.
- 2026-12-10: Android QA script (scripts/android-qa.py) drives EDM via control port enabled by debug.edm.control=1 system property; verifies P01-P12 contracts.
- 2026-12-10: The 30s timeout for content:// shares is implemented in shared.rs::within (spawns thread with timeout) and tested in shared/tests.rs::a_copy_that_never_ends_is_given_up_and_the_next_share_is_taken; all 35 edm-android tes
