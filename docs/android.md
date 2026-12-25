# EDM on Android

## Test on the Mac with Android Studio

Open the Gradle project in Android Studio, press Run, and EDM comes up on an emulator or a phone.
Gradle builds EDM's Rust library itself before it packs the APK, so there is nothing to build by
hand first. First run on a Mac (Apple M1) on 2026-11-20: the APK builds, installs and starts,
and EDM picks a renderer; the window is not drawn on the Mac's emulator (below, "The emulator on
an Apple-silicon Mac"). On a phone (Samsung SM-M156B, Android 16, Mali-G57 over Vulkan,
2026-11-21) the window draws and the checklist's downloads, notifications, Back and a magnet
work; from a terminal: `./gradlew installDebug -Pedm.abis=arm64-v8a` with `JAVA_HOME` a JDK 17 and
`ANDROID_HOME` the SDK.

### Install once

1. **Rust,** with rustup (https://rustup.rs), if it is not there yet:
   `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
2. **Rust's Android targets,** from the repository's folder, so they go to the Rust that
   `rust-toolchain.toml` names (1.98.1):

   ```sh
   cd path/to/the/repository
   rustup target add aarch64-linux-android x86_64-linux-android armv7-linux-androideabi
   ```

3. **cargo-ndk:** `cargo install cargo-ndk`
4. **The NDK and CMake,** in Android Studio: Settings › Languages & Frameworks › Android SDK ›
   SDK Tools, tick "Show Package Details", then under "NDK (Side by side)" tick **27.2.12479018**
   (the one `app/build.gradle.kts` names) and tick "CMake"; Apply. Another NDK version works too:
   the build then says which it used, or name it with `edm.ndkVersion=<version>` in
   `~/.gradle/gradle.properties`.
5. **Android 15's platform** (API 35) comes with Android Studio; if not, SDK Platforms › Android
   15. **JDK 17.** Gradle 8.14.3 does not run on Java 25, which newer Android Studios carry:
   in Settings › Build › Gradle › Gradle JDK pick a 17 (Download JDK… › 17), or from a terminal
   set `JAVA_HOME` to one.

### Open and run

1. File › Open, and choose `crates/edm-android/android` (this folder, not the
   repository's top). Android Studio writes `local.properties` (where the SDK is) and syncs.
   The sync downloads Gradle 8.14.3 (`gradle/wrapper/gradle-wrapper.properties`, checked
   against its SHA-256) and the Android Gradle plugin; the first one takes a few minutes.
2. Tools › Device Manager › Create Virtual Device: a phone (Pixel 8, say), the system image
   **API 35, arm64-v8a** (on Apple silicon the images are arm64). Make a second one with an
   **API 29** (Android 10) arm64-v8a image: the oldest Android EDM takes (the maintainer,
   2026-11-22).
3. Choose the device in the toolbar and press Run (the green triangle). Gradle runs
   `cargoNdkDebug` first, which runs, from the repository's root:

   `cargo ndk --platform 29 -t arm64-v8a -o …/app/build/rustJniLibs/debug build -p edm-android --lib`

   The first build compiles all of EDM and takes a long time (many minutes); later ones only
   what changed, and Gradle skips the step when no file under `crates`,
   `vendor`, `assets`, `Cargo.toml` or `Cargo.lock` changed. The processor is
   the one of the device chosen (arm64-v8a on an Apple-silicon Mac and on phones); to build
   others, put `edm.abis=arm64-v8a,x86_64` in `~/.gradle/gradle.properties`.
4. A phone works the same: Developer options › USB debugging on, plugged in, chosen in the
   toolbar.

If a tool is missing, the build stops with a message naming it and the command that installs
it (cargo, cargo-ndk, a Rust target, the NDK). Android Studio started from the Dock does not
see the shell's PATH; the build looks for cargo in `~/.cargo/bin` itself. A release build
(Build › Select Build Variant › release) builds the Rust with `--release`.

From a terminal instead, with the wrapper in this folder (it fetches Gradle 8.14.3 and checks
its SHA-256): `./gradlew installDebug` (`gradlew.bat` on Windows).

### The least GPU

EDM's window needs Vulkan, or OpenGL ES 3.1 or later (GPUI's renderer uses storage buffers). A
phone with only OpenGL ES 3.0 starts EDM and downloads, but its window stays black. Android 10's
emulator image is such a device: CI checks EDM's start and a download there, and the window on
Android 15's.

### The emulator on an Apple-silicon Mac

2026-11-30: the `dmci` image (API 35, arm64) with `-gpu host` draws EDM's window, and the app
can be used there as on a phone (0.10.5's draft was). What was found on 2026-11-20 (emulator 36,
images API 35 and 37), none of which drew it then:

GPUI's renderer needs storage buffers (OpenGL ES 3.1 or Vulkan).

- `-gpu host`, API 35: Vulkan through MoltenVK, which fails to compile GPUI's quad shader
  (`prepare_gradient_color`, the emulator's log), and the device is lost.
- `-gpu host`, API 37: that image's Vulkan driver cannot open its render node, so only OpenGL
  ES 3.0 is offered, which has no storage buffers ("scene too large … maximum of 0").
- `-gpu swiftshader_indirect`, API 35: Vulkan in software; making the render pipelines never
  returns (the thread waits in `vkCreateGraphicsPipelines` on the emulator).

EDM itself starts in each (`adb logcat | grep gpui`: "Selected GPU adapter"). See the window on a
phone with USB debugging; an x86-64 computer's emulator, with its GPU's own Vulkan, may also do.

### Hand EDM a link, a magnet, a `.torrent`

- **Share a link:** in the emulator's Chrome, open a page with a file to download, then the
  menu › Share › EDM. Or from the Mac's terminal (`adb` is in
  `~/Library/Android/sdk/platform-tools`):

  ```sh
  adb shell am start -a android.intent.action.SEND -t text/plain \
      --es android.intent.extra.TEXT https://example.com/file.zip
  ```

  Android asks which app; pick EDM. With EDM already open the link reaches it at once
  (`EdmActivity.onNewIntent`).
- **A magnet:** tap a magnet link on a web page, or
  `adb shell am start -a android.intent.action.VIEW -d 'magnet:?xt=urn:btih:<hash>'`.
- **A `.torrent`:** download one with the emulator's Chrome, then open it from Files
  (or Chrome's Downloads) and pick EDM. Or push one and open it:
  `adb push file.torrent /sdcard/Download/` and open it from Files › Downloads.

Downloads land in EDM's own folder on the phone's storage and each finished one is put in
`Download/EDM` (Files › Downloads › EDM).

### Where the logs are

Android Studio's Logcat (View › Tool Windows › Logcat), filtered with
`package:com.edm.android` (everything EDM's process writes), or `tag:gpui-android` (the Rust's
log: EDM's and the window's messages, and a Rust panic as `PANIC at <file>:<line>`). A crash
of the app as a whole is under `adb logcat -b crash`. The same from a terminal:
`adb logcat --pid=$(adb shell pidof com.edm.android)`.

### What to try

Each line is something not yet run on a phone; this tries it for the first time.

- [ ] **EDM starts (N3, N16, N17).** EDM's own window comes up, not a black screen, on API 35 and
      on API 29. Turn the emulator sideways and back: the window is laid out again, EDM does not
      start over (no restart in Logcat).
- [ ] **The narrow layout (N7).** At a phone's width: one top bar (Places, "EDM", Add URL, ⋮),
      each download a card (name, bar, size, speed, state, time left), no table and no side
      panel. ⋮ opens a sheet with the toolbar's commands, then Tasks, File, Downloads, View,
      Help; Places opens the drawer of categories and queues, a place chosen closes it. Tap a
      card: chosen; tap it again or double-tap: what a double-click does; ⋯ or a long press:
      the row menu as a sheet. Typing in Add URL brings up the keyboard.
- [ ] **Windows and Back (N16).** Open Options (⋮ › Tasks › Options): it fills the screen,
      clear of the status bar and the navigation bar only where its view keeps to GPUI's safe
      area (owed otherwise); taps and keys go to it. Back closes it and the list is drawn again,
      as it was. Open a dialog (Add URL, then a download's Download details, or Help › About):
      over the list, full screen; Back closes it as its Cancel does; a question it asks comes
      over it and Back answers it as its Cancel. In the narrow layout with the ⋮ sheet in a
      submenu: Back goes back to the menu, Back again closes the sheet; with the drawer open,
      Back closes it. On the list with nothing open: Back sends EDM to the background (Recents
      still shows it, downloads go on, no quit in Logcat); tapping EDM brings the list back.
- [ ] **Add URL downloads (N2, N3).** A download added in the window runs, segmented, and
      finishes; the file is in Files › Downloads › EDM. Stop it halfway and Resume: it goes on
      from where it was.
- [x] **A shared link (N5).** Shared to EDM while EDM is closed: EDM opens and the link is added
      as a link dropped on the window is. Shared while EDM is open: it arrives at once
      (`EdmActivity.onNewIntent`; "Checked by hand" below). Paired with a
      computer, one link opens in Add URL instead. Text with no link in it: nothing
      added.
- [x] **A copied link (N5).** Options › General, "Offer to download links I copy" on. In
      Chrome, copy a link to a file, then switch to EDM: the bar "Link on your clipboard:" with
      Download and Dismiss is above the list within a second (Android 12 and up also say that
      EDM read the clipboard). Switch away and back without copying anything: the bar is as it
      was, not offered again; Dismiss, switch away and back: not offered. A link copied before
      EDM was started is not offered (as on a desktop). With "Take a copied link at once":
      Download details opens instead.
      Seen 2026-11-22 (Samsung SM-M156B, Android 16): a link copied in Chrome's address bar was
      offered on coming back to EDM; away and back kept the bar as it was; Dismiss, away and back
      offered nothing. The bar showed the link as "…" at a phone's width: Download and Dismiss
      now go under the link there (`clipwatch.rs`, a window test at 412 points).
- [ ] **A magnet and a `.torrent` (N5, N8).** Each opens EDM and adds the torrent; the magnet's
      name appears once its metadata comes; it downloads. Switch the emulator's network off and
      on (the status bar's Wi-Fi) mid-way: it carries on.
- [ ] **In the background (N6).** With a download running, press Home: an ongoing notification
      "EDM is downloading" is up while it runs and goes when nothing runs. Lock the screen for a
      minute: the download went on. Stop All, Retry and the foreground service: "Checked by
      hand" below. On Android 13 and up EDM asks to post notifications once.
- [ ] **A finished download's notification (N6).** It appears; tapping it opens the file.
- [ ] **Where files land (N9).** `Download/EDM`, seen in Files.
- [ ] **Choosing files and folders (N9).** ⋮ › File › Import: the system's document picker
      opens; a `.dmlist` or a `.torrent` picked from Downloads is imported. Export: no panel, the
      list is written to `Download/EDM` (`downloads.dmlist`, then `downloads (1).dmlist`; on API
      29, EDM's own folder), the phone's index told so the picker shows it, and the top bar
      says where for twelve seconds (a phone has no status line). Seen 2026-11-22 on a phone:
      a list written before the index was told was missing from the picker's Downloads (found
      under the phone's own storage); Import's "Imported 5 downloads." under the title. Back
      up EDM and Restore the same way. Options › Save to Browse…: a prompt offers EDM's own
      folder, saying "On a phone EDM downloads only into these folders."; Cancel leaves the
      field as it was.
- [x] **Secrets (N11).** Save a site's login in EDM, close EDM, open it again: the login is
      still there, and `files/EDM/secrets/` holds `.sealed` files, not the login in clear.
      Seen 2026-11-22 (Samsung SM-M156B, Android 16): a login for httpbin.org written in clear
      into `settings.json` was moved at start into `secrets/…httpbin.org%0Admuser.sealed`
      (52 bytes, the password not in it; keystore2 made `edm-secrets` in the TEE) and cleared from
      the file; after a force-stop and a fresh start a share of
      `https://httpbin.org/basic-auth/dmuser/dmpass123` downloaded `"authenticated": true`.
- [ ] **Phone's rules (N10).** Options › Downloads has "Wi-Fi only", "Not while roaming" and
      "Pause when Data Saver is on" (on a phone alone). Wi-Fi only on, the emulator's Wi-Fi off
      (mobile data on): a running download waits, its row saying "the phone is not on Wi-Fi",
      and goes on with Wi-Fi back. "On a metered connection: wait" holds on mobile data, and the
      battery line below its level off the charger (`adb shell dumpsys battery set level 10`,
      `unplug`).
- [ ] **Nothing crashed.** `adb logcat -b crash` holds nothing of `com.edm.android`.

Note what broke, with the Logcat lines around it; each finding becomes a row in `docs/gaps.md`.

EDM's phone app is Rust (2026-11-20, "EDM on Android with GPUI"): the
desktop's own window, edm-gpui's (`edm_gpui::run_app`), which starts the desktop's engine and
`edm-shell`'s `Backend` as on a computer, run from `crates/edm-android`. GPUI has no Android platform of its makers', so EDM carries one:
`vendor/gpui-android`, gpui-mobile's Android platform at a pinned commit, moved to EDM's
`gpui-pre` 0.3.12 (`vendor/README.md`). What only a phone has is reached
through JNI. The activity is gpui-mobile's NativeActivity with two small Java classes of
gpui-mobile's (below), packed by a minimal Gradle project; there is no Kotlin.

## What is in the crate

| File | What it does |
|------|--------------|
| `src/android.rs` | `android_main`: EDM's home (`files/EDM`) and the phone's storage (`android/storage.rs`) first; the phone's services handed to `edm_desktop_base::phone::set_phone`; EDM's folders (`EDM_HOME` = `files/EDM`, `TMPDIR` = `files/EDM/tmp`, the Keystore's store for secrets, `edm_core::folders::set_phone_folders` with the download folder: EDM's own folder on the shared storage, else one in EDM's home); then `edm_gpui::run_app(&[], …)` with GPUI's application on gpui-android's platform, until the activity is destroyed. EDM said to run in this process (`receivers::edm_started`) once its folders are set, for a receiver's Retry or Stop All and a new intent |
| `src/phone.rs` | `Phone`, EDM's `PhoneServices` over the calls into Android (`Java`): a finished file indexed before its notification (a tap opens it), a failure's with Retry, the wake lock and the ongoing notification together while EDM is busy (`busy`, its words at most once a second; the foreground service starts and stops with the notification), the schedule's alarm set when its time changes (`next_start`), open, reveal, the clipboard (readable only while EDM is in front, `clipboard_readable`), a finished file published to `Download/EDM` (`publish`), the folders EDM downloads and saves into (`Places`: Browse…'s choices, Export's folder), the connection and battery for the phone's rules (`network`), the Trash refused. Tested on the host |
| `src/wakeup.rs` | When the schedule's alarm goes off (a minute early, as the desktop's wake timer) and what the phone's start does (tested on the host) |
| `src/shared.rs` | What a shared intent hands over (tested on the host) |
| `src/storage.rs`, `src/android/storage.rs` | The phone's storage, worked out once at start: the shared Download folder looked up once, the folders EDM writes by path, each probed with a file (`phone::Places`: the default download folder, what Browse… offers, where Export writes), where downloads land (EDM's own folder) and each finished file put in `Download/EDM` through the media store; the decisions tested on the host |
| `src/android/java.rs` | `Java` over JNI: notifications, the media index, opening a file (by its media index address, else `file://`), the system's Downloads, the clipboard and whether EDM is in front (`in_front`, gpui-android's `is_active`), the ongoing notification (the foreground service's), the wake lock, the schedule's alarm, publishing a finished file (`storage`), the connection and battery (`network`) |
| `src/android/network.rs` | The connection and the battery for the phone's rules: `ConnectivityManager`'s active network (metered, roaming, Wi-Fi or a cable), Data Saver, the battery's sticky broadcast; what they mean decided in `edm_desktop_base::phone::network` |
| `src/android/intent.rs` | The activity's intent, read once EDM's window is up (a thread waiting for gpui-android's `is_active` the first time) and for each new one (`EdmActivity.onNewIntent`), one read at a time: SEND text and VIEW magnet or web address go to `edm_desktop_base::phone::shared`, a `.torrent` is copied into `files/EDM/torrents` and goes to `phone::shared_file`; the window adds both as it adds a dropped link |
| `src/android/notify.rs` | Notification channels and messages, a failure's Retry and the ongoing notification's Stop All (broadcasts to `EdmActionReceiver`), the ongoing notification, the partial wake lock, the permissions asked for once the window is up |
| `src/android/service.rs` | The foreground service (`EdmService`, dataSync): started when EDM becomes busy (the ongoing notification is its `startForeground` notification), stopped when not; Android 15's `onTimeout` stops it cleanly |
| `src/android/receivers.rs` | What `EdmActionReceiver` and `EdmBootReceiver` hand over: Retry and Stop All left in the running EDM's inbox, Open, the schedule's alarm (`AlarmManager`), the phone's start |
| `src/android/natives.rs` | The native methods of EDM's Java classes, by their exported `Java_com_edm_android_<Class>_<method>` names |
| `src/android/open.rs`, `jvm.rs` | Opening a file; the Java machine and EDM's context (the activity, or the application's where a receiver started the process) |
| `java/` | The Java classes (below) |
| `android/` | The Gradle project that makes the APK: `app/src/main/AndroidManifest.xml` (package `com.edm.android`, Android 10 (API 29) and up, built against API 35, the permissions and the intent filters) and `app/build.gradle.kts` |

edm-gpui's start does the rest as on a computer: the engine, the settings, the queue, the window,
and on GPUI's quit (the activity destroyed) the downloads stopped and saved to be resumed.
`android_main` and the JNI modules are built only for Android; on the host the crate's tests
check `phone.rs` and `shared.rs`.

## The Java classes

NativeActivity alone cannot hold the soft keyboard's composition (an IME's `InputConnection`
lives on Android's UI thread), and gpui-android calls these classes by name through JNI, so
they are fixed by its symbols. Java and Gradle as gpui-mobile has them, at the maintainer's word
(2026-11-20, "use gpui-mobile."). EDM's own four, one per feature, each small and doing nothing
but hand its event to Rust through a `native` method, at the maintainer's word (2026-11-20,
asked "Allow one small Java file per feature that just hands its call to Rust?": "Yes, all
four"). Gradle compiles all of `java/` (`java.srcDirs("../../java")`).

Their native methods are found by exported name, `Java_com_edm_android_<Class>_<method>`
(`src/android/natives.rs`), as gpui-android's are, not registered from `jvm::init`: Android
starts EDM's process for the service or a receiver alone (the phone's start, an alarm), before
or without `android_main`, so each class loads `libedm_android.so` itself (`System.loadLibrary`
in a static block; the activity through gpui-mobile's `onCreate`), and each native method keeps
the Java machine and a context first (`jvm::adopt`).

| Class | From | Why |
|-------|------|-----|
| `dev.gpui.mobile.GpuiInputActivity` | gpui-mobile, Enter changed | The activity the manifest names: a NativeActivity with a hidden `EditText` whose `InputConnection` reports composition and commits to `Java_dev_gpui_mobile_GpuiInputActivity_nativeIme` (gpui-android `jni.rs`), and `gpuiShowKeyboard`/`gpuiHideKeyboard`/`gpuiResetComposition`, which gpui-android calls. The keyboard's Enter goes as a key press, not as a line break, so it presses a dialog's main button. It also loads `libedm_android.so` with `System.loadLibrary` so the JNI methods resolve |
| `dev.gpui.mobile.GpuiPathPicker` | gpui-mobile, unchanged | GPUI's `prompt_for_paths`: the system's document picker, the documents imported into the app's cache as paths; EDM's Import, Restore and Choose… ask through it (N9) |
| `com.edm.android.EdmActivity` | EDM (N5) | The activity the manifest names: `GpuiInputActivity` with `onNewIntent` made the activity's intent (`setIntent`) and handed to Rust (`newIntent`), so a link shared while EDM is open reaches the window's Add at once |
| `com.edm.android.EdmService` | EDM (N6) | The foreground service, type dataSync, not exported: `onStartCommand` (`started`), `onTimeout` (Android 15, `timedOut`), `onDestroy` (`stopped`) handed to Rust, which calls `startForeground`, `stopForeground` and `stopSelf` |
| `com.edm.android.EdmActionReceiver` | EDM (N6, N12) | Not exported: `com.edm.android.RETRY` (the row in `com.edm.android.ROW`), `STOP_ALL`, `OPEN` and `SCHEDULE`, with the notification's number, handed to Rust (`received`) |
| `com.edm.android.EdmBootReceiver` | EDM (N12) | `BOOT_COMPLETED` (exported, the sender holding `RECEIVE_BOOT_COMPLETED`) handed to Rust (`booted`) |

gpui-mobile's two are taken under GPL-3.0-or-later, as gpui-android is; EDM's four carry EDM's
licence header.

### How a notification's button reaches EDM

A button is a `PendingIntent.getBroadcast` (immutable) to `EdmActionReceiver`. Rust leaves the
order in the running EDM's inbox (`edm_shell::shell`), the path a second launch and the desktop
notification's Retry already use, which the engine's own watcher takes up whether or not the
window is drawn: Retry is `ask_running_to_retry` (the row tried again, as the window's Retry),
Stop All is `ask_running_to_stop_all` (`stop-all`, which the watcher carries out as
`Command::StopAll` does: `DownloadList::pause_all`). The window follows from the queue's change.
An EDM that is not running takes them at its next start.

### Lock EDM

Options › General › Starting and updating › "Lock EDM" (phone only, off by default;
`general.lock_edm`; coded, host-tested, never run on a phone). The decision is
`edm_desktop_base::phone::lock` (30 seconds out of sight lock it again), the cover is the main
window's (`window/lock.rs`), and the phone's side is `EdmActivity.secure` (`FLAG_SECURE`) and
`askUnlock` (`KeyguardManager.createConfirmDeviceCredentialIntent`, request code 9011, answered
to `unlockResult` and so to `lock::answered`). To check on a phone: turn it on, swipe EDM away and
open it (the system's prompt, then the list); press Home, wait a minute, return (covered, asked);
look at the recent apps (EDM's picture is blank); cancel the prompt (the cover stays, no new
prompt until Unlock is tapped); on a phone with no screen lock set, EDM stays open.

### Sending a link to the computer

Options › Advanced › "Your computer" takes the computer's address and the key it shows (Options ›
Browser there; `edm_shell::from_phone`, port 9667). Once both are set, Add URL has "Send to
computer", and one link shared from another app opens in Add URL, to send or to download here.
Where the computer does not answer the link stays in its field. Run once from the emulator to a
Mac (2026-12-25): the file arrived whole, and with EDM closed on the Mac the link was kept.

### Going on once EDM is closed

Options › Downloads › "Keep downloads and torrents going when EDM is closed" (off by default;
`downloads.keep_after_close`). Swiping EDM away from the recent apps ends `android_main`
(android-activity's `onDestroy` waits for it); the window's quit has by then stopped every
download and put it back in line. With the setting on and a saved row running or waiting
(`edm_core::saved_rows`, `wakeup::goes_on`), `android_main` starts EDM again on a thread of its
own, as `--headless` runs on a computer (`src/android/engine.rs`), and returns. The queue
resumes, a finished torrent is shared, and the foreground service with its ongoing notification
holds the process (Stop All reaches the headless EDM through the inbox). Once nothing has been
downloading, waiting or sharing for ten seconds the headless loop ends
(`headless::QUIT_WHEN_IDLE`) and the process with it. The window's awake watch is retired as
the window winds down, before its downloads stop (`awake::retire_phone_watch` in `wind_down`):
left to speak, it let go of the foreground service at the stop, and Android's low-memory killer
ended the process in the moment before the headless EDM took over (seen on the phone). The
headless EDM's own watch then alone holds the service.

Checked on a phone (2026-11-21, Samsung SM-M156B, Android 16) with two public torrents: closed
from the recent apps mid-download, EDM went on at 2 to 7 MB/s under its notification while the
low-memory killer reaped other processes; opened again, it came back in a fresh process with the
torrent where it got to and going on; closed again, the torrent finished, went to
`Download/EDM/Tears of Steel`, and the process ended about ten seconds later, leaving "Download
finished".

Opened again while the headless EDM runs, the new `android_main` stops it (all saved, as Exit
saves it), starts EDM's launch activity in a new task and ends the process: GPUI's platform is
made once a process (gpui-android's `init_platform`), so the window cannot be made twice in one,
and Android starts the activity in a fresh process that resumes the queue. The process ends with
`_exit` (`engine::end_process`), never `std::process::exit`, whose C exit handlers free the Java
runtime's statics under its running threads: that left a SIGSEGV in 4 of 10 reopens. Seen on a
phone (Samsung SM-M156B, Android 16, 2026-11-22): EDM swiped away while a 1 GB download ran, then
its notification tapped, ten times running; EDM opened each time, with no crash in the log, and
the download went on to the end.

### The schedule and the phone's start

edm-desktop-base's wake watch hands the schedule's next start to the phone every minute
(`PhoneServices::next_start`; on a phone always, not only where "wake the computer" is ticked);
`Phone` sets an `AlarmManager` alarm for it, a minute early, only when its time changes
(`setExactAndAllowWhileIdle`, or `setAndAllowWhileIdle` where Android 12 and up do not allow
EDM exact alarms), and keeps its time in `files/EDM/next-start`. The alarm sends `SCHEDULE`:
where EDM runs, the foreground service holds it up for three minutes (an exact alarm lets an app
start one from the background) and EDM's own schedule starts the queue; where the process was
started for the alarm, a notification says the schedule is due and its tap opens EDM. EDM's
window needs the activity (GPUI draws in it), so neither the alarm nor the phone's start runs
EDM without it. At the phone's start (`BOOT_COMPLETED`) the alarm is set again from
`next-start`, and where the saved list (`edm_core::saved_rows`) has downloads that were running
or waiting, or the schedule's time went by, a notification says "EDM has downloads to resume"
(or "EDM's schedule is due"); its tap opens EDM, whose start goes on with them.

## Building the APK

You need Rust's Android targets, the Android SDK with platform 35 and build tools 35, the NDK,
JDK 17, Gradle 8.14.3 (`./gradlew`, the wrapper made by Gradle 8.14.3 itself, its jar checked
against the SHA-256 Gradle publishes, 2026-11-22), and cargo-ndk.
Gradle builds the Rust itself (`app/build.gradle.kts`): `cargoNdkDebug` before `preDebugBuild`
and `cargoNdkRelease` (with `--release`) before `preReleaseBuild` run `cargo ndk --platform 29
-t <abi> -o app/build/rustJniLibs/<type> build -p edm-android --lib` from the repository's root, into a
folder per build type that the build type's source set packs (so `gradle assemble`, both
types at once, never packs one type's library in the other's APK). Its Gradle properties:

| Property | Default | What it does |
|----------|---------|--------------|
| `edm.abis` | the device Android Studio runs on, else `arm64-v8a` | the processors, comma-separated: `arm64-v8a`, `armeabi-v7a`, `x86_64` |
| `edm.skipCargo` | `false` | `true`: no Rust built; the library is already in `app/src/main/jniLibs` (CI) |
| `edm.ndkVersion` | `27.2.12479018` | the NDK under the SDK's `ndk/` (also the one the Android Gradle plugin strips with); `ANDROID_NDK_HOME` wins for cargo-ndk |

cargo is looked for on PATH, then in `CARGO_HOME/bin` and `~/.cargo/bin`; a missing cargo,
cargo-ndk, Rust target or NDK stops the build with the command that installs it. Gradle skips the
step when nothing under `crates` (this Gradle project aside), `vendor`,
`assets`, `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml` or `rust-toolchain.toml`
changed; cargo decides what to rebuild.

```sh
cd crates/edm-android/android
gradle assembleDebug -Pedm.abis=arm64-v8a,x86_64   # app/build/outputs/apk/debug/app-debug.apk
adb install app/build/outputs/apk/debug/app-debug.apk
```

Or the library by hand, as CI builds it:

```sh
cargo ndk --platform 29 -t arm64-v8a -t x86_64 \
    -o crates/edm-android/android/app/src/main/jniLibs build -p edm-android --lib --release
cd crates/edm-android/android
gradle assembleDebug -Pedm.skipCargo=true
```

`app/src/main/jniLibs/`, Gradle's `build/` and `.gradle/`, Android Studio's `.idea/` and
`local.properties` are not kept in git. A debug APK is signed with
the debug key Gradle makes. A release APK is signed with EDM's own key when
`EDM_ANDROID_KEYSTORE_FILE` and its passwords are in the environment (below); otherwise it comes
out unsigned (`app-release-unsigned.apk`).

## In CI

`.github/workflows/android.yml` has three jobs:

| Job | When | Its steps |
|-----|------|-----------|
| `android` | each push to main, each pull request touching `crates/` | cargo-ndk check for arm64-v8a and x86_64; clippy for arm64-v8a with `-D warnings` (`missing_const_for_thread_local` allowed: on Android it flags every `const { }` thread-local); edm-android's host tests; the x86_64 library with cargo-ndk; Android 35's platform and build tools from the runner's SDK; Gradle 8.14.3, checked against its SHA-256; `gradle assembleDebug -Pedm.skipCargo=true` (the library built above; the runner's NDK as `edm.ndkVersion`); the APK kept as the artifact `edm-android-x86_64-apk` |
| `emulator` | after `android`, for API 29 and API 35 | KVM opened to the runner's user; the emulator, platform-tools and Google's x86_64 system image through `sdkmanager`; an AVD at a phone's size (1080 x 2340, 420 dpi), booted without a window, the GPU in software (SwiftShader); `scripts/android-emulator-check.sh`; what it saw kept as `edm-android-emulator-api<N>` |
| `release` | a tag `android-v<version>`, after both above pass | the three Rust targets; the tag checked against edm-android's `Cargo.toml` and Gradle's `versionName`; the library for arm64-v8a, armeabi-v7a and x86_64 (paths remapped); platform and build tools; Gradle; EDM's key from the secrets, else a notice; `gradle assembleRelease -Pedm.skipCargo=true`; `apksigner verify --print-certs`, its certificate's SHA-256 required to be the README's (gaps H22) and written into the release's notes; the merged release manifest held to `manifest-kept.txt` (`cargo xtask android-manifest`, gaps H17); `edm-<version>.apk` (or `edm-<version>-unsigned.apk`) and its `.sha256` attached to a draft release, never marked latest |

No action of anyone else's boots the emulator: the runner's own SDK tools do it from the command
line, and `sdkmanager` checks each package it fetches.

`scripts/android-emulator-check.sh` installs the debug APK with its permissions granted, starts
`com.edm.android/com.edm.android.EdmActivity` and, 20 seconds later, needs EDM's process
(`pidof`), its activity as the resumed one (`dumpsys activity activities`) and EDM's window
not blank (`screencap`, the status and navigation bars left out: at least 16 colours, and 2 % of
the pixels unlike the commonest, the background). Then it stops EDM, serves 3 MiB of random bytes from the
runner (`python3 -m http.server`, which the emulator reaches as `10.0.2.2`), starts EDM with a
share (`am start -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT
http://10.0.2.2:8765/edm-ci-probe.bin`), and needs the file whole (its SHA-256) within two
minutes in one of the folders EDM downloads to (`Download/EDM`, the app's own folder on shared
storage, or `files/` read through `run-as`), nothing of EDM's in logcat's crash buffer, and EDM
still running. EDM is stopped before the share, so the share starts it (a share to a running EDM
is N5's `onNewIntent`, on the checklist below). With `EDM_VIDEO_PAGE` set to a video page's
address it shares that page too, and needs the row completed within five minutes, the file in
`Download/EDM` with the SHA-256 EDM noted, and no process of EDM's user but EDM itself ("Video
pages" is linked in). CI leaves it out: it needs the internet, and YouTube refuses the runners at
times. The artifact holds `screen.png`, `logcat.txt`, `activity.txt`, `gfxinfo.txt`,
`surfaces.txt`, `notifications.txt`, `server.log` and the emulator's log.

### Checked by hand on a phone or the emulator

The script does not reach these; each needs a run with its result written down:

- [x] A link shared while EDM is open (`am start -a android.intent.action.SEND -t text/plain
  --es android.intent.extra.TEXT <url>` with EDM in front) reaches the window's Add at once,
  once (seen 2026-11-22 on a phone); a `.torrent` the same way, not yet.
- [x] The on-screen keyboard's Enter in Add URL starts the download (seen 2026-12-24 on the
  emulator, API 35).
- [x] Options has no Connectors page and offers no way to add one (seen 2026-12-24 on the
  emulator, API 35).
- [ ] A download started, then Home and the screen off for ten minutes: it goes on (`adb shell
  dumpsys activity services com.edm.android` shows `EdmService` foreground, type dataSync); the
  ongoing notification is the service's; when nothing runs the service and the notification go.
- [ ] Stop All in the ongoing notification stops every download, each resumable.
- [ ] A failure's notification shows Retry; pressing it tries the row again and the
  notification goes.
- [ ] Android 15: the service's time running out (six hours of dataSync a day) ends it cleanly
  through `onTimeout`, with no crash; EDM downloads on while the process lives.
- [ ] Android 12 and up from the background: a refused `startForegroundService` is logged in
  EDM's words and the plain ongoing notification stays.
- [x] A queue start set in the Scheduler two minutes ahead: `adb shell dumpsys alarm` shows
  EDM's alarm (exact where allowed); it went off on the minute (2026-11-22, a phone), and was
  set again for the next day.
- [ ] `adb reboot` with a download running: after the start, "EDM has downloads to resume";
  its tap opens EDM and the download goes on; a schedule set before the reboot is in `dumpsys
  alarm` again.

## A release

Raise `versionCode` by one, then tag the commit `android-v<version>`, where the version is
edm-android's `Cargo.toml` and Gradle's `versionName` (both 0.10.6 now). Not `v*` (the
extension's releases, `release.yml`) or `desktop-v*` (the desktop's). The release job drafts a
GitHub release holding one APK for the three processors and its SHA-256.

EDM's key is four repository secrets:

| Secret | What it is |
|--------|------------|
| `DM_ANDROID_KEYSTORE` | the keystore (PKCS12 or JKS), base64: `base64 -w0 edm-release.keystore` |
| `DM_ANDROID_KEYSTORE_PASSWORD` | the keystore's password |
| `DM_ANDROID_KEY_ALIAS` | the key's alias in it |
| `DM_ANDROID_KEY_PASSWORD` | the key's password |

Making one costs nothing: `keytool -genkeypair -v -keystore edm-release.keystore -storetype
PKCS12 -alias EDM -keyalg RSA -keysize 4096 -validity 10000`. Keep the keystore and its
passwords out of git and somewhere safe: Android installs an update only over an APK signed with
the same key, so a lost key means every user uninstalls EDM to take the next one. The job writes
the keystore into the runner's temporary folder and deletes it after Gradle; Gradle's `release`
signing config (`app/build.gradle.kts`) reads its path (`EDM_ANDROID_KEYSTORE_FILE`) and the
passwords from the environment. Without the secrets the release still goes out, the APK named
`-unsigned` and a notice in the run, as R1's unsigned desktop builds do; Android installs it only
once someone signs it (`apksigner sign --ks …`).

Google Play is BLOCKED: its developer account has a fee, the same rule as R1 and R4, until the
maintainer says.

## F-Droid

F-Droid is free and builds every app itself, from source, on its own servers. Nothing has been
submitted. What it needs, and where EDM stands:

- **Free software only.** EDM is GPL-3.0-or-later; the Android side adds gpui-android and the two
  Java classes (gpui-mobile's, GPL-3.0-or-later), `android-activity`, `jni` and `wgpu` (MIT or
  Apache-2.0), all free. No Google Play Services, Firebase, analytics or AndroidX; the one
  Gradle plugin is the Android Gradle plugin, which F-Droid builds with. `cargo deny`
  (`deny.toml`) already holds every crate's licence to the allowed list. Prebuilt
  binaries in the source are not allowed: `jniLibs/` is not in git, and EDM carries none but
  Gradle's own `gradle-wrapper.jar`, which F-Droid's scanner accepts by its published checksum.
- **A build recipe** (fdroiddata's `metadata/com.edm.android.yml`; a draft is `fdroid/com.edm.android.yml`,
  not run, F-Droid's own build being its test; whoever submits checks it):
  the repository; the tag `android-v<version>` as the commit; `subdir:
  crates/edm-android/android`; `gradle: [yes]`; the NDK by version (`ndk:`, the one the
  release run prints); `sudo` installing Rust 1.98.1 with rustup (with the three Android
  targets) and cargo-ndk; and a `prebuild:` running the release job's `cargo ndk … build
  --release --locked` from the repository's root, with `gradleprops: [edm.skipCargo=true]` so Gradle does
  not build it again. `UpdateCheckMode: Tags ^android-v.*$`, which reads
  `versionName` and `versionCode` from `app/build.gradle.kts` (both literal there for that
  reason).
- **Reproducible builds,** so F-Droid can ship EDM's own signed APK: the same Rust (1.98.1,
  `rust-toolchain.toml`), `--locked`, the same NDK, `--remap-path-prefix` for the checkout and
  cargo's folder (the release job does it), and the same Gradle and build tools. Whether two
  builds come out identical has not been tried; until then F-Droid signs with its own key.
- **Anti-features** the listing would likely carry: `NonFreeNet` (EDM can fetch from services
  such as YouTube, which are not free).
- **Store text and pictures** in fastlane's layout (`fastlane/metadata/android/en-US/`:
  `title.txt`, `short_description.txt`, `full_description.txt`, `images/phoneScreenshots/`),
  which F-Droid reads from the repository: written 2026-12-05 (title, short and full description, the
  changelog of versionCode 7, one screenshot, the icon), each release adding `changelogs/<versionCode>.txt`;
  better screenshots of the phone's window are still to take.

## Which certificates EDM trusts

One rule for every connection EDM makes, on the phone as on a computer: a server's
certificate must chain to one of the public roots EDM is built with (`webpki-roots`, the list
Mozilla keeps), and to nothing else. The system's store is never read: a root a person, a
company's device profile or another app added to the phone vouches for no server to EDM, and
neither does Android's own list. The rule is in one place, `edm-net`'s `root_store`, which every
HTTP client (`with_tls`), FTPS and the trackers' client
(librqbit's `tracker_tls`, `EDM(roots)`) take. The app's Java does no networking and sets no
`networkSecurityConfig`. Tests: `the_roots_are_the_public_ones_alone` (EDM's store holds the
public roots and nothing more) and `every_client_in_dms_crates_takes_dms_roots` (no client is
built with reqwest's own `Client::new()` or `Client::builder()`, which would check with the
system's store). The one exception is a test's: `EDM_BENCH_CA`, the benchmark's own server. A
person's own root, trusted when they say so in Options, is not built (it adds a setting).

## Still owed

- **EDM's window on a phone (N3, N16, N17, N7).** Drawn on a phone since 2026-11-21 (Vulkan);
  on CI's Android 10 emulator, whose GPU is OpenGL ES 3.0, nothing draws (gaps, Mobile first's
  step 2). The narrow layout's rows wait for the maintainer's word (N7).
- **Downloading in the background (N6).** The wake lock and the ongoing notification are in,
  held while a row runs, a queued one is due or a finished torrent is shared
  (`awake::watch_phone` telling `PhoneServices::busy`); the notification says the count and the
  speed in the status bar's words, changed at most once a second, and a tap brings EDM to the
  front. Seen on a phone 2026-11-21 and 2026-11-22: downloads going on in the background under the
  notification, and EDM reopened from it; Retry and Android 15's `onTimeout` are still to be seen.
- **The schedule and the phone's start (N12).** Neither starts EDM without its window: a
  notification asks for a tap. Where Android 12 and up allow EDM only inexact alarms, EDM asks
  once, in a notification saying why, whose tap opens Android's Alarms & reminders page for EDM.
  Seen on a phone 2026-11-22: the ask, the alarm exact once allowed and going off on the minute.
  A resume after the phone restarts is still to be seen.
- **Where files land (N9).** EDM downloads into its own folder on the shared storage
  (`Android/data/com.edm.android/files/Download/EDM`) and puts each finished file in
  `Download/EDM` through the media store (`src/storage.rs`, `src/android/storage.rs`); Export and
  Back up EDM write `Download/EDM` by path and tell the media index. A torrent's files
  stay in EDM's folder, where its seeding reads them. A folder of the person's own through the
  system's storage picker is owed.
- **The same as the desktop, the phone's way (N20 to N24, N31, `docs/gaps.md`).** Found by
  reading the code on 2026-11-22: web pages (Help, About's links) and Open with… do nothing;
  Undo after Remove, choosing several downloads and a place's menu cannot be reached by touch;
  lines with no meaning on a phone (View's columns, the drop target, Sounds, Check for updates,
  the system's proxy, GIF, the Trash) are shown and are to be hidden; the dialogs not yet seen at
  a phone's width.
- **Testing (N13, N14).** CI's emulator job is green on API 35 and fails on API 29 (above); the
  release job has had no run. Also owed: the phone's contract rows (below, waiting for the
  maintainer's word) and their QA script, an F-Droid submission.

## Proposed contract rows for the phone, waiting for the maintainer's word

A proposal only: none of this is in `docs/behaviour-contract.md`, and none of it binds anyone
until the maintainer approves it in words; then it goes there as a section of its own, with its
QA script beside `human-qa.py`. The rows are in the contract's own form. Reference A is a
Windows program with no phone app of its own, so that column names the desktop row each one
follows. A row that needs what is not built yet says so (N5, N6, N7, N17).

| ID | A person does | What must happen | Reference A |
|---|---|---|---|
| P01 | Shares a link from another app (a browser's Share › EDM) while EDM is not open | EDM opens and adds the download at once; it starts, its card shows its progress, and a notification "Download finished" names the file at the end. The file lands in `Download/EDM`, which the Files app shows. With N7's Add sheet, the sheet opens instead, as Download details does (B02) | no phone app; as B02 and B03 |
| P02 | Shares a link while EDM is already open | The same as P01, in the open EDM (`EdmActivity.onNewIntent`, N5; coded, not run) | no phone app; as P01 |
| P03 | Shares text with no link in it | Nothing is added; a notification "EDM added nothing" (or "EDM could not add it") says why | no phone app; as B01 |
| P04 | Opens a magnet link (taps it in a browser, picks EDM) | EDM opens and adds the torrent; its name appears once its metadata arrives, and it downloads as the desktop's torrents do | no phone app; EDM's own torrent rows |
| P05 | Opens a `.torrent` (from Files, a browser's downloads or a mail, picks EDM) | EDM copies it into its own folder under the name the sending app gave and adds it, as P04; a file that is not a torrent is refused in words and nothing is added | no phone app; EDM's own torrent rows |
| P06 | Opens EDM on a phone (a narrow screen) | A top bar (EDM's name, Add, an overflow menu holding the desktop's menus and toolbar), each download a card (name, bar, size, speed, time left), no table of columns and no side panels. Not yet: N7 and N17 | no phone app; the desktop's layout (B25) at a phone's width |
| P07 | Taps the top bar's menu button | A drawer slides in with the categories and the queues, as the desktop's side panel lists them; tapping one shows only its downloads and closes the drawer. Not yet: N7 | no phone app; as the desktop's categories |
| P08 | Taps a download's card | Its details open as a full screen (address, folder, size, connections, Stop / Resume, Delete), with a Back that returns to the list where it was. Not yet: N7 | no phone app; as the desktop's properties |
| P09 | Leaves EDM (Home, another app) with downloads running | They go on; an ongoing notification says "EDM: N downloads running" with the speed and the count waiting, changed at most once a second, and goes away when nothing runs. A foreground service (N6, coded, not run) keeps Android from stopping EDM | no phone app; downloads run with the window closed (the desktop's tray) |
| P10 | Taps a finished download's notification | The file opens in the app the phone uses for its type; with none, Android says so. A failed download's notification opens EDM | no phone app; as the desktop's "Download complete" Open |
| P11 | Taps Stop All in the ongoing notification | Every running download stops, keeps what it fetched and can be resumed (B04, B05); the notification goes (`EdmActionReceiver`, N6; coded, not run) | no phone app; as Stop all on the desktop |
| P12 | Turns the phone sideways, or changes its font size | The same window, laid out again for the new size; no download restarts and EDM is not started again | no phone app |
