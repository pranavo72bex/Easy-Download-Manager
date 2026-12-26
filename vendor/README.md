# Crates dm builds with a change of its own

Each is the published crate as it is on crates.io, with dm's change, used in
place of it through `[patch.crates-io]` in `desktop/Cargo.toml`. When the
crate is upgraded, its change is carried over or, once the crate does it
itself, the copy is removed. One, gpui-android, is not on crates.io: it is
made from a pinned commit of gpui-mobile on GitHub, and dm-android names it
by its path (below).

Every copy is made the same way (gaps rows P3, A17 and X5): the published
crate, checked against its SHA-256, with what dm's build does not use removed
and `patches/<crate>.patch` applied. `cargo xtask vendor` makes all eight again
(`cargo xtask vendor gpui_platform_linux` one), the same on Windows, macOS and
Linux (`desktop/xtask/src/vendor.rs`, which holds each crate's version and
SHA-256 and what is removed from it, and for gpui-android the repository and
commit, fetched as GitHub's archive of it; it needs `curl`, `tar` and `git`, which
Windows 10 and later have, `git` from Git for Windows). Nothing from the
crates is run, and run on a clean tree, `git status` then shows no change.
The crates are unpacked in `DM_VENDOR_WORK` where that names a folder, and
otherwise in a new folder of the system's own, removed after.
Each patch explains its hunks at its head, where `git apply` skips the text.

Each week CI tries the next GPUI release (`.github/workflows/vendor-next.yml`):
where crates.io has a `gpui` newer than the one pinned, it makes both GPUI
copies from it with `cargo xtask vendor --version <new> gpui_platform_linux
gpui_platform_windows` (`--version` takes a version that has no SHA-256 held, and
says so) and checks `dm-gpui` on Linux with it pinned; its summary says whether
each patch still applies and whether the build passes. It commits nothing:
moving to the new release is the change below, made by hand.
Each change in a copy is marked in its code `dm(<tag>):`, the tag one row of
the table below; `cargo xtask layers` (`desktop/xtask/src/vendor_marks.rs`)
fails on a mark with no tag, a tag with no row and a row no mark names.

## Every change

The other systems: why a system that builds another copy, or the published
crate, does not need the change. Upstream told: whether the change has been
offered to the crate's makers.

| Tag | The change | Copy | Marks | The other systems | Upstream told |
| --- | --- | --- | --- | --- | --- |
| `x11-a11y` | AccessKit told where the X11 window stands on the screen, when its adapter starts and on each move or resize; upstream defines the update and nothing calls it | gpui_platform_linux | `src/linux/x11/window.rs`, 4 | Wayland tells a program nothing of its window's place; on macOS and Windows AccessKit's adapter asks the system where the window is | not yet; worth offering, a fix: main still defines the update and calls it nowhere |
| `x11-place` | Where a configure event resizes the window, its place asked of the X server rather than kept | gpui_platform_linux | `src/linux/x11/window.rs`, 1 | X11's configure events alone; Wayland has no place, macOS and Windows tell the window its place | upstream's main has it (2026-12-25, after 0.3.0): drop it at the next release |
| `links` | A dropped line that is not a file's address (a link dragged from a browser) handed on as the "path" it says, which dm reads as a link; upstream dropped it | gpui_platform_linux | `src/linux/x11/client.rs`, `src/linux/wayland/client.rs`, 1 each | macOS and Windows: dm takes links off the drag itself (its own drag methods and OLE drop target, `dm-gpui` `platform/drops.rs`) | dm's alone as it is: a link handed on as a "path" is a trick; upstream would want a dropped link in GPUI's own API, a discussion first |
| `x11-insets` | A window manager that makes a window the size asked plus its `_GTK_FRAME_EXTENTS` (COSMIC under XWayland) asked for that much less; a dialog fitted to what it holds grew without end | gpui_platform_linux | `src/linux/x11/window.rs`, 3 | Frame extents are X11's alone: Wayland's sizes are told as geometry, and macOS and Windows have their own frames | not yet; worth offering, a fix, with steps that show it on COSMIC |
| `x11-drop-all` | A drop's data read whole, in pieces; upstream read its first 4 KiB | gpui_platform_linux | `src/linux/x11/client.rs`, 1 | XDND's property read is X11's alone | not yet; worth offering first, the smallest fix: main still reads 4 KiB |
| `x11-drag-out` | Files dragged out of the window on X11 (`start_external_drag`), XDND spoken as the drag's source | gpui_platform_linux | `src/linux/x11/drag_out.rs` (new), `x11.rs`, `x11/client.rs`, `x11/window.rs`, 5 | macOS and Wayland: upstream has it; Windows: `win-drag-out` | not yet; worth offering last, a feature (every other system has it on main): a discussion first |
| `wl-copy` | A drag out on Wayland offers a copy only; upstream offered a move too | gpui_platform_linux | `src/linux/wayland/client.rs`, 1 | macOS: upstream offers other programs a copy only; X11 and Windows: dm's own drags (`x11-drag-out`, `win-drag-out`) offer copy or link | dm's alone: a program that edits files, as Zed does, may mean to move them |
| `mica` | Mica behind the whole window, the frame spread over it (`DwmExtendFrameIntoClientArea`) | gpui_platform_windows | `src/window.rs`, 3 | Mica is Windows 11's backdrop; dm asks for it on Windows only | not yet; main sets Mica another way, so look on Windows first whether it still needs this |
| `theme` | The app's own Light or Dark (`set_window_appearance`, empty upstream on Windows and Linux): on Windows each window told by `WM_DM_APPEARANCE_CHOSEN`; on Linux kept beside the desktop's look (`chosen_appearance`, `system_appearance`) and each window told at the event loop's next turn | gpui_platform_windows, gpui_platform_linux | Windows: `src/events.rs` 3, `src/platform.rs` 1, `src/util.rs` 3; Linux: `src/linux/platform.rs` 2, `src/linux/display_connection.rs` 1, `src/linux/wayland/client.rs` 2, `src/linux/x11/client.rs` 2 | macOS: upstream has it | Windows: upstream's main has it (2026-12-25, after 0.3.0): drop it at the next release. Linux: not yet, worth offering: main says other systems ignore the choice |
| `win-drag-out` | Files dragged out of the window on Windows, made by the shell (`SHDoDragDrop`) from a posted message | gpui_platform_windows | `src/drag_out.rs` (new), `events.rs` 2, `gpui_platform_windows.rs` 1, `window.rs` 1 | macOS and Wayland: upstream has it; X11: `x11-drag-out` | upstream's main has it (2026-12-25, after 0.3.0): drop it at the next release |
| `dwrite-rtl` | A line whose first strong letter is right to left read right to left (gaps row U35): upstream places right-to-left runs itself from 0.3.0, but reads every line left to right, so a Hebrew or Arabic sentence with an English word or a full stop in it came out in the wrong order | gpui_platform_windows | `src/direct_write.rs`, 4 | macOS (CoreText) and Linux and Android (cosmic-text through gpui_renderer_wgpu) take a line's direction from its text already | upstream's main has it (2026-12-25, after 0.3.0): drop it at the next release |
| `mse` | Encrypted peer connections (Message Stream Encryption) | librqbit | `Cargo.toml` 1, `src/mse.rs` (new), `lib.rs`, `peer_connection.rs` 4, `session.rs` 1, `torrent_state/mod.rs` 1 | One crate on every system | not yet |
| `listener` | A failed check of an incoming connection no longer stalls the others (`task_listener`) | librqbit | `src/session.rs`, 1 | One crate on every system | not yet |
| `names` | A torrent's file names checked before any file is made | librqbit | `src/storage/filesystem/fs.rs`, 2 | One crate on every system (the danger is Windows' drive names, the check is made everywhere) | not yet |
| `no-axum` | axum-extra and the dual-stack listener's axum support only with the HTTP API | librqbit | `Cargo.toml`, 1 | One crate on every system | not yet |
| `ring` | reqwest's rustls without aws-lc-rs; ring installed as the process's provider | librqbit | `Cargo.toml` 2, `src/session.rs` 1 | One crate on every system | not yet |
| `roots` | The trackers' HTTPS checked against webpki-roots, not the system's verifier (Android's needs a JNI context reqwest is never given; one https tracker stopped every source of peers) | librqbit | `Cargo.toml` 2, `src/session.rs` 2 | One crate on every system | not yet |
| `trim` | The `[[example]]` targets and the test that read `resources/` left out with the files removed | librqbit | `Cargo.toml` 1, `src/session.rs` 1 | One crate on every system | dm's alone: upstream keeps those files |
| `checks` | A torrent's info refused before the library works from it where it cannot be true: a piece length of 0 (a divide by zero), hashes that are not 20 bytes a piece, more than 2^22 pieces, lengths whose sum overflows; and metadata a peer sends before its handshake an error, not a panic (gaps rows H10, H32) | librqbit | `src/session.rs` 3, `src/peer_info_reader/mod.rs` 1 | One crate on every system | not yet |
| `numbers` | A bencoded integer or byte string's length past its type's end refused rather than read: atoi's checked readers in place of its unchecked ones, which multiplied past the end (a panic where overflow is checked, found by the nightly fuzz run on `d1::166666666666661666666666613`; elsewhere a wrapped number another client reads as the one written) | librqbit-bencode | `src/deserialize.rs`, 3 | One crate on every system | not yet |
| `caps` | What peers and trackers can make a torrent hold, bounded: at most 5,000 peers known (PEX messages of 5,000 new addresses each grew the table without end), PEX's dropped peers not added, a tracker's answer within 30 s and no redirect to another host, and a peer with more than 500 piece requests waiting to be uploaded cut off (each counted from its request until its chunk is written: a peer reading nothing grew the queues until the write timed out) ; an HTTP tracker's answer at most 1 MiB and its next announce no sooner than 60 s, whatever interval it gives (gaps rows H10, H33, H33b, H33d, H33e) | librqbit, librqbit-tracker-comms | `src/session.rs` 1, `src/peer_connection.rs` 3, `src/torrent_state/live/mod.rs` 5, `src/torrent_state/live/peers/mod.rs` 1; tracker-comms `src/tracker_comms.rs` 3 | One crate on every system | not yet |
| `android-only` | gpui-mobile cut to its Android platform: the manifest written again (gpui-android, no feature flags), the iOS platform, components, packages, platform views and host-driven entry removed, and what called them | gpui-android | `Cargo.toml` 1, `src/lib.rs` 1, `src/android/mod.rs` 1, `src/android/jni.rs` 5 | Android's alone | dm's alone: upstream is all of gpui-mobile |
| `port` | Moved from gpui-pre 0.3.6 to dm's gpui 0.3.0: `platform_info`, `on_displays_changed`, `refresh_interval`, `on_display_changed` (new in the traits), `gpu_specs` an `Option`, `RequestFrameOptions`' new fields, GPUI's own `HeadlessAtlas` in place of `FallbackAtlas` | gpui-android | `Cargo.toml` 1, `src/android/platform.rs` 3, `src/android/display.rs` 1, `src/android/window.rs` 4 | The other copies are 0.3.0's own | not yet |
| `android-stack` | GPUI's windows as a stack on the phone's one surface: the newest shown drawn over all of it, whatever size it asked for, and given the input; one closing uncovers the one below, drawn again in full, and puts away the keyboard its field had up; the status and navigation bars told as GPUI's safe area (`insets`); Back is Escape given to the window on top, then, where it did nothing with it, that window closed as its close button closes it, or, on the first window, the task sent to the background (`moveTaskToBack`) so downloads go on. Upstream gave every window the same surface, each taking its callbacks from the last, and Back was Escape alone | gpui-android | `src/stack.rs` (new) 1, `src/android/layers.rs` (new) 1, `src/android/window.rs` 17, `src/android/jni.rs` 1, `src/android/mod.rs` 1, `src/android/platform.rs` 1, `src/lib.rs` 1 | Android's alone: the desktops give each window a window of the system's | not yet |
| `android-look` | The phone's own look: the window's light or dark from the phone's night mode at its first frame (upstream started Light and changed only on a later configuration change; the platform answered Dark always); the status and navigation bars' insets as the safe area (`set_system_insets`, told by dm's `DmActivity`, since NativeActivity's content rect is the whole screen when drawn edge to edge), the window laid out again when they change; the phone's `NotoSansSymbols` fonts loaded, which hold ⋮ ✕ ✓ ▸ ▾ ⋯ that Roboto lacks; each living script's font loaded under whichever name the phone ships it (`-Regular` or, from Android 12, `-VF`), where upstream named fixed files that newer phones lack, so Hindi or Thai drew as boxes | gpui-android | `src/android/window.rs` 4, `src/android/jni.rs` 3, `src/android/platform.rs` 4 | Android's alone | not yet |
| `android-keys` | A key with a character that GPUI's key dispatch left unhandled (no binding, no action) is typed into the focused field through its input handler, as GPUI's Linux and Windows platforms do; upstream dispatched the key alone, so a hardware keyboard's (and `adb shell input`'s) typing reached no field | gpui-android | `src/android/window.rs` 2 | Android's alone | not yet |
| `android-flush` | The main thread's queued tasks run with the platform's state lock released (the dispatcher taken out first); upstream held the lock across them, so a task that opened a window (`open_window` asks for the primary window, which takes the same lock) left the main thread waiting on itself: the window black and Android's "not responding", seen 2026-11-21 when a YouTube link shared to dm opened its progress window | gpui-android | `src/android/platform.rs` 1 | Android's alone | not yet |
| `android-links` | `open_url` opens the address in the app the phone has for it (`Intent(ACTION_VIEW, uri)` from the activity): Help, the Help menu's pages and About's links; upstream only logged "Intent launch not yet implemented" | gpui-android | `src/android/jni.rs` 1, `src/android/platform.rs` 1 | Android's alone | not yet |
| `android-release-log` | A release build logs warnings and errors alone (Info in a debug build): upstream logged a heartbeat every five seconds and each lifecycle event in every build | gpui-android | `src/android/mod.rs` 1 | Android's alone | not yet |
| `android-enter` | The on-screen keyboard's Enter pressed as a key (event kind 5 of `GpuiInputActivity`); upstream had it as the text "\n", which a one-line box drops | gpui-android | `src/android/text_input.rs`, 1 | Android's alone | not yet |
| `gl-limits` | An OpenGL ES adapter asked for the limits it has; upstream asked every native adapter for `downlevel_defaults`, whose compute limits GLES has not, so the device was refused and the window stayed black (on the Android emulator, and phones or Linux computers without Vulkan) | gpui_renderer_wgpu | `src/wgpu_context.rs`, 1 | macOS draws with Metal; Windows with DirectX | not yet; 0.3.0 asks a lesser OpenGL adapter for fewer limits itself, so try the emulator without this first |
| `android-one-backend` | On Android one backend, chosen before the window's surface is made: Vulkan where an instance with no window finds a Vulkan adapter, else GL alone. A Vulkan surface connects Android's window at once, so where no Vulkan adapter then worked, EGL found the window "already connected" and GL failed too | gpui_renderer_wgpu | `src/wgpu_context.rs`, 1 | Android's alone: a desktop's window takes a surface of each kind | dm's alone: GPUI has no Android of its makers' |
| `software-gl` | Where no GPU is, OpenGL in software tried before Vulkan in software: Mesa's lavapipe presents nothing on Xvfb and no check sees it, so the window stayed black (the AppImage catalog's test of 0.10.7). A GPU's Vulkan still comes first | gpui_renderer_wgpu | `src/wgpu_context.rs`, 1 | Linux's alone: Android has one backend, macOS draws with Metal, Windows with DirectX | not yet; worth offering, a fix: main still tries software Vulkan first |
| `variable-weight` | A variable font's weights: a face asked for at a weight its `wght` axis holds is an instance of its own, shaped, measured and drawn at that weight; upstream shaped and drew every weight of one variable file at its default, and Android 12 and up ship Roboto as one variable file, so every semibold and medium on a phone drew at 400 (gaps row 225) | gpui_renderer_wgpu | `src/cosmic_text_system.rs`, 5 | macOS (CoreText) and Windows (DirectWrite) pick a variable font's weight themselves | upstream's main has it (2026-12-25, after 0.3.0): drop it at the next release |
| `sha1` | `sha1-ring` backed by the pure-Rust sha1 and sha2 crates rather than aws-lc-rs | librqbit-sha1-wrapper | `Cargo.toml` 1, `src/lib.rs` 2 | One crate on every system | not yet |

## gpui_renderer_wgpu (Android's renderer)

`gpui_renderer_wgpu/` is the crate published on crates.io at 0.3.0, GPUI's wgpu
renderer, which Linux and Android draw with; dm's change is in
`patches/gpui_renderer_wgpu.patch` (rows `gl-limits`, `android-one-backend`,
`software-gl` and `variable-weight` above). Removed: its `Cargo.lock`, `.cargo_vcs_info.json` and `.cargo-ok`.
Found on 2026-11-20 running dm on the Android emulator: before the change the
window stayed black with "No GPU adapter found that can configure the display
surface".

## librqbit and its SHA-1 wrapper (gaps row P3)

`librqbit/` and `librqbit-sha1-wrapper/` are the crates published on crates.io
at 9.1.0, with dm's change to each in `patches/librqbit.patch` and
`patches/librqbit-sha1-wrapper.patch`. Removed from each: `webui/` (the web
interface, built only with the `webui` feature, with upstream's notes for an
AI assistant in it), `resources/` (test torrents), `examples/` (and their
`[[example]]` targets, in the patch), the crate's own `Cargo.lock` (dm's is
`desktop/Cargo.lock`), `Cargo.toml.orig`, `.cargo_vcs_info.json` and
`.cargo-ok`: 95 files, 810 KB. Upstream's one test that read `resources/`
(`session.rs`, `test_torrent_file_from_info_and_bytes`) is left out by the
patch. The other `librqbit-*` crates (core, bencode, peer protocol, DHT,
trackers and the rest) are used from crates.io as published, at 9.1.0.

From 9.0.1 to 9.1.0 upstream fixed, among others: a nesting limit of 128 in
the bencode reader (librqbit-bencode), a piece offset out of the piece's
bounds in a stream's read (librqbit-core `lengths.rs`), a piece downloaded
again when its file was chosen anew during its hash check, a handshake that
came in more than one read, and a listener that panicked once every branch
of its `select!` was disabled (`session.rs` `task_listener`, `else =>
continue`, kept beside dm's change there, below). To move to another
version: change `LIBRQBIT_VERSION` and the SHA-256s in `xtask/src/vendor.rs`,
run `cargo xtask vendor librqbit librqbit-sha1-wrapper`,
mend any hunk `git apply` refuses, and write each patch again as the `git
diff` from the published crate (with the same files removed) to the mended
copy.

## librqbit 9.1.0

Encrypted peer connections (`dm(mse)`: `src/mse.rs`, and changes in
`peer_connection.rs`, `session.rs`, `torrent_state/mod.rs`,
`torrent_state/live/mod.rs`, `lib.rs`, `Cargo.toml`): BitTorrent's Message
Stream Encryption (MSE/PE: a 768-bit Diffie-Hellman exchange, then RC4), which
upstream librqbit does not have (dm's gaps row 150). A peer that hangs up on a
plaintext handshake is asked again encrypted, so one that takes only
encrypted connections is reached; a connection that comes in encrypted is
answered for whichever of the session's torrents it names, and a plaintext one
is passed through. `PeerConnectionOptions::require_encryption` (off in dm)
makes and takes encrypted connections only; the tests use it for a seeder that
refuses plaintext. MSE hides BitTorrent from simple traffic shaping and
reaches peers that insist on it; with RC4 and a 768-bit group it is not
strong encryption, and dm does not present it as such.

Also fixed on the way, in `session.rs` `task_listener` (`dm(listener)`): a
check of an incoming connection that failed disabled the branch that collects
the checks (the pattern `Some(Ok(..))` in `tokio::select!`), so the checks
still under way were not polled until another connection came in; an
encrypted handshake, which takes several round trips, stalled behind any
refused connection.

A torrent's file names checked before any file is made (`dm(names)` in
`src/storage/filesystem/fs.rs`, `init` and `plain_relative`): only plain parts, no root,
no `..`, no drive and, on Windows, no `:`. On Windows a name such as `D:x` made
`PathBuf::push` start again on drive D:, so the storage made empty files outside the
torrent's folder before dm's own check refused the torrent (dm's gaps row 159 b). Tests:
`dm_tests` in that file (`cargo test --lib dm_tests` here) and dm-core's
`tests/torrent_names.rs`.

No second crypto library and no web server (`dm(no-axum)` and `dm(ring)` in
`Cargo.toml` and `src/session.rs`; dm's gaps row P7). Upstream's `rust-tls`
feature asked for reqwest's `rustls`, which brings aws-lc-rs as rustls's
provider, and for the SHA-1 wrapper's `sha1-ring`, which is aws-lc-rs too: a C
library built with cmake, beside the ring that dm's own TLS uses. `rust-tls`
now asks for `reqwest/rustls-no-provider`, and `Session::new_with_opts` makes
ring the process's default provider when none is installed, so the clients
this session and its trackers build have one (a reqwest client built with
none panics). The SHA-1 wrapper is a patched copy of its own, below. And
`axum-extra` and `librqbit-dualstack-sockets`' `axum` feature, which only the
HTTP API (`http-api`, which dm does not turn on) uses, come with that feature
now, so dm builds no axum outside its tests. `cargo tree -i aws-lc-sys`,
`-i cmake`, `-i axum-extra` and `-e normal -i axum` (from `desktop/`, with
`--target all`) are empty.

Checked against another implementation, libtorrent 2.0.8 (the library most
BitTorrent clients are built on) set to make and take only encrypted
connections, both ways (`scripts/mse-interop.sh`,
`dm-core/tests/mse_interop.rs`), and in `dm-core/tests/torrent_features.rs`
`a_seeder_that_takes_only_encrypted_connections_is_reached`. The protocol's own
tests are in `src/mse.rs` (run from `desktop/vendor/librqbit` with
`cargo test --lib mse`, as the crate is not a workspace member).

## librqbit-tracker-comms 9.1.0

The client librqbit announces to trackers with (gaps rows H33c to H33e), with
`resources/` (a test's fixture) removed as from the other librqbit crates. Its
change, `dm(caps)` in `src/tracker_comms.rs`: an HTTP tracker's answer is read a
piece at a time and refused past `MOST_HTTP_ANSWER` (1 MiB; a list of 50 peers
is under a kilobyte), and the wait before announcing to it again is never under
`LEAST_HTTP_INTERVAL` (60 s), as the UDP side holds a least of its own: an
interval of 0 had dm announce again at once, thousands of times a minute.
Tests: dm-core's `tests/torrent_network.rs`,
`a_tracker_answering_interval_zero_is_not_asked_again_at_once` and
`a_trackers_endless_answer_is_cut_off_at_the_cap`.

## librqbit-sha1-wrapper 9.1.0

The SHA-1 and SHA-256 behind librqbit's piece checks and info hashes, under
the feature name librqbit and librqbit-core ask for, `sha1-ring` (`Cargo.toml`
and `src/lib.rs`, `dm(sha1)`; dm's gaps row P7). Upstream backs that
feature with aws-lc-rs, a C library built with cmake, a second crypto library
beside ring; here it is the pure-Rust `sha1` and `sha2` crates (RustCrypto),
which dm builds already. The `sha1` crate uses the processor's SHA
instructions where it has them (x86 SHA-NI, ARMv8 SHA). The other backend,
`sha1-crypto-hash` (the system's library), is as published. A test of the
FIPS 180 "abc" vector for SHA-1, fed in two parts, is added beside upstream's
SHA-256 one (`cargo test --features sha1-ring --no-default-features` here).
Licence Apache-2.0, as published.

## gpui_platform_linux 0.3.0

`gpui_platform_linux/` is the crate published on crates.io at 0.3.0 (GPUI's own
Linux platform, published by its makers since 2026-12-09; until then dm used
the `gpui-pre` snapshots, which stopped at 0.3.16;
licence Apache-2.0, its `LICENSE-APACHE`), with dm's change in
`patches/gpui_platform_linux.patch` (25 hunks in seven files, one of them new). It is
the version the GPUI window (`crates/dm-gpui`, pinned `gpui` 0.3.0) is
built with on Linux. Removed: the crate's `Cargo.lock`, `.cargo_vcs_info.json`
and `.cargo-ok`; `Cargo.toml.orig` is kept. The other `gpui_*` crates are
used as published. To move to another release: change `GPUI_VERSION` and the
three GPUI SHA-256s in `xtask/src/vendor.rs` (with the version
`desktop/Cargo.toml` pins, which a test of that file holds them to), run
`cargo xtask vendor gpui_platform_linux gpui_platform_windows gpui_renderer_wgpu`, mend any hunk `git apply` refuses, and write each patch again as the
`git diff` from the published crate (with the same files removed) to the
mended copy, keeping the text at the patch's head.

`src/linux/x11/window.rs` (`dm(x11-a11y)`): AccessKit is told where an X11
window stands on the screen when its adapter starts and each time the window
moves or is resized (`X11WindowStatePtr::dm_a11y_bounds`, called from
`set_bounds` and `a11y_init`; `a11y_update_window_bounds` now calls it too).
Upstream defines that update but nothing calls it, so AT-SPI gave every
control its place inside the window as if the window stood at the screen's
top-left corner: a screen reader's pointer and a click at a control's place
missed it (`scripts/linux-gui-check.sh` with `DM_WINDOW=gpui` clicked Add URL
at (8, 39) and opened nothing, 2026-11-11). Wayland does not tell a program
where its window is, so the Wayland window is unchanged.

The same file's `set_bounds` (`dm(x11-place)`): where a configure event resizes the window, its
place is asked of the X server (`TranslateCoordinates`) rather than kept as it was. Upstream
keeps the old place, since such an event's own often counts from the window manager's frame;
openbox, keeping a resized window on the screen, moved it 13 points up, and the menu titles'
places (for a screen reader, and a click aimed from them) and the window's own `bounds()`
stayed 13 points low.

The same file's `resize` and `set_bounds` (`dm(x11-insets)`): COSMIC under XWayland makes a
window the size asked plus its `_GTK_FRAME_EXTENTS`, the shadow `gpui_component::Root` draws.
The Grabber, fitted to what it holds, asked again from that on every frame and grew past 4,000
points on a 1,261-point screen (2026-12-23). The first answer that is exactly the insets larger
is asked again without them, and each size after that. A window manager that answers as asked
sees nothing new.

Links dropped on a window (`dm(links)`: `src/linux/x11/client.rs`, `SelectionNotify`, and
`src/linux/wayland/client.rs`, the data device's drop): a file's address
becomes its path, as upstream; any other line of the drop (a link dragged
from a browser, as `text/uri-list` or, on X11, as text) is handed on as the
dropped "path" it says, which dm reads as a link
(`dm_shell::app::links::links_at`). Upstream kept file addresses alone, so a
link dragged from Firefox onto the window did nothing. Checked with real
drags: `scripts/linux-drag-check.sh` (X11) and
`scripts/linux-wayland-drag-check.sh`. On X11 the drop's data is read whole,
in pieces (upstream read its first 4 KiB; `dm(x11-drop-all)`). The drop's
place in the window's points, once dm's change, is upstream's own from 0.3.0.

Files dragged out of a window (`dm(x11-drag-out)`: `src/linux/x11/drag_out.rs`, new, and
`x11.rs`, `src/linux/x11/window.rs` and `client.rs`): upstream hands an
element's drag to the system once it leaves the window
(`PlatformWindow::start_external_drag`) on macOS and Wayland, and on X11
declines it. Here X11 starts it too: the press's grab on the window's
connection is let go of, and a connection of its own, on a thread, speaks
XDND as the drag's source (the earlier window's `dm-desktop` `xdnd.rs`, moved
here), handing the files over as `text/uri-list`; when it is over it sends
the window `_DM_DRAG_ENDED`, which ends GPUI's drag as the other systems'
end does. On Wayland (`src/linux/wayland/client.rs`, `dm(wl-copy)`) the drag
offers a copy only, where upstream offered a move as well: a file manager
taking a move would carry the download away from where dm saved it. Owed to
the Linux pass: `scripts/linux-drag-check.sh` and
`scripts/linux-wayland-drag-check.sh` dragging out of the GPUI window
(docs/gaps.md G10).

## gpui_platform_windows 0.3.0

`gpui_platform_windows/` is the crate published on crates.io at 0.3.0 (GPUI's own
Windows platform; its renderer is a crate of its own, `gpui_renderer_d3d11`,
used as published; licence Apache-2.0, its
`LICENSE-APACHE`), with dm's change in `patches/gpui_platform_windows.patch` (16
hunks in seven files, one of them new). It is the version the GPUI window is
built with on Windows. Removed and kept as for `gpui_platform_linux`, and moved to
another release with it. macOS builds the published `gpui_platform_macos`
unchanged.

Mica behind the whole window (`dm(mica)` in `window.rs`,
`extend_frame_into_client`): Windows puts a system backdrop behind the frame it
draws itself only, and this window draws its own title bar, so what it left
clear for Mica showed black (dm's gaps row G11). The frame is spread over the
whole window (`DwmExtendFrameIntoClientArea`, margins of -1) for Mica; an
opaque window is left as upstream draws it. Not yet enough: the frame is drawn one flat colour
(gaps row G11).

The app's own Light or Dark (`dm(theme)` in `util.rs`, `platform.rs` and `events.rs`):
upstream leaves `Platform::set_window_appearance` empty on Windows, so
Options › General › Theme did nothing and every window followed Windows' mode
(dm's gaps row 211). The choice is kept in `util.rs` (`choose_appearance`) and
`system_appearance` answers with it where one is chosen; each window is posted a
message of dm's own (`WM_DM_APPEARANCE_CHOSEN`, as Windows will not post
`WM_SETTINGCHANGE` with its string) and takes the new look, and its title bar's
dark mode, from its own message loop (`events.rs` `follow_appearance`, which
Windows' own `ImmersiveColorSet` change goes through too). Upstream's Linux
platform leaves `set_window_appearance` empty as well, so on Linux too the choice
was ignored until 2026-11-29 (found by the maintainer's /unslop on Linux): the Linux
copy keeps the desktop's look (`system_appearance`, from the portal's colour scheme)
and the app's choice (`chosen_appearance`) apart in `LinuxCommon`, shows the choice
while one is set, and tells every Wayland and X11 window at the event loop's next
turn (`insert_idle`), outside the update that chose it, as the Windows copy's own
message does; a window opened later takes it from `common.appearance`.

Files dragged out of the window (`dm(win-drag-out)`: `src/drag_out.rs`, and changes in
`gpui_platform_windows.rs`, `window.rs`, `events.rs`): upstream offers GPUI's
`start_external_drag` on macOS and Wayland only, so a finished download could
not be dragged from the Windows window into Explorer, a mail or a chat (dm's
gaps row G10). The window now takes it: the files become shell items, the
items a data object as Explorer's own (`BHID_DataObject`), and the shell's
`SHDoDragDrop` makes the drag with its own drop source, copy or link, never
move. That call holds a modal loop until the drop lands, so it is made from a
message posted to the window (`WM_DM_DRAG_OUT`), outside any update of GPUI's,
and GPUI is then told the drag is over (`FileDropEvent::Ended`), as the X11
copy does.

## gpui-android (gpui-mobile at 5fd54f45, gaps row N16)

`gpui-android/` is GPUI's Android platform from gpui-mobile
(https://github.com/itsbalamurali/gpui-mobile, commit
`5fd54f4554263ae06753e90472c7f2e2ff5d7495`, 2026-10-23; crates.io's
gpui-mobile 0.1.0 is a stub). gpui-mobile is offered under GPL-3.0-or-later,
AGPL-3.0-or-later or Apache-2.0; dm takes it under GPL-3.0-or-later, and all
three licence files are kept. `cargo xtask vendor gpui-android` fetches
GitHub's archive of the commit (`codeload.github.com`, checked against the
SHA-256 held in `xtask/src/vendor.rs`), removes all but the Android platform
(`GPUI_ANDROID_REMOVE`: the iOS platform, the components, the packages and
their no-op features, the platform views, the host-driven `SurfaceView`
entry, the example and its screenshots, CI and notes), and applies
`patches/gpui-android.patch`. It is not on crates.io, so `desktop/Cargo.toml`
names it by its path in `[workspace.dependencies]` (and in `exclude`), not
through `[patch.crates-io]`; its manifest pins `gpui` and
`gpui_renderer_wgpu` at `=0.3.0`, as the other copies' manifests pin theirs.

What it is: `AndroidPlatform` (GPUI's `Platform`) over android-activity 0.6's
NativeActivity, the window from the `ANativeWindow` drawn by gpui_renderer_wgpu
(Vulkan, else GLES), text by cosmic-text from the system's fonts, touch as
pointer events with fling momentum, frames paced by the Choreographer, the
soft keyboard through gpui-mobile's Java `GpuiInputActivity` and file
prompts through `GpuiPathPicker` (`desktop/crates/dm-android/java`,
docs/android.md).

Moved from upstream's `gpui-pre` 0.3.6 to dm's `gpui` 0.3.0 (`dm(port)`): the
traits gained `Platform::platform_info` (Android, native) and
`on_displays_changed` (a phone's one display: never called),
`PlatformDisplay::refresh_interval` (none: the NDK window does not say, and
frames follow the vsync), `PlatformWindow::on_display_changed` (never
called); the renderer's `gpu_specs` became an `Option`; `PlatformAtlas` gained
three calls, so GPUI's own `HeadlessAtlas` takes the place of upstream's
`FallbackAtlas`; and
`RequestFrameOptions` gained `signal_at` and `signal_source`, which only
GPUI's `profiler` feature reads (left at their defaults). Checked with
`cargo check --target aarch64-linux-android -p gpui-android`; not yet
linked, packed or run on a phone or the emulator (N16). To move to another
commit or snapshot: change the commit and SHA-256 in `xtask/src/vendor.rs`
(or the versions in `Cargo.toml`'s hunk), run `cargo xtask vendor
gpui-android`, mend what `git apply` or the build refuses, and write the
patch again as the `git diff` from the trimmed archive to the mended copy,
keeping the text at its head.

Windows as a stack on the one surface (`dm(android-stack)`, gaps row N16): a
phone shows one screen and NativeActivity gives the app one `ANativeWindow`;
upstream handed that same surface to every window GPUI opened, each
registering its callbacks in place of the last, so the newest took the
frames and the input and, once it closed, nothing drew the one under it
again. Each window (`AndroidPlatformWindow`) now keeps its callbacks in a
layer of a stack (`src/stack.rs`, plain logic with its tests, run on any
machine with `rustc --edition 2021 --test src/stack.rs`; `src/android/layers.rs`
the forwarders): frames, touches and keys go to the window on top; size,
appearance and visibility to every window; active status true to the top
alone, told at the next frame, outside GPUI's own update. A window GPUI
drops leaves the stack; where it was on top, the one below is drawn again in
full at the next frame. Every window is the surface's size whatever it asked
for (as before), and `insets` tells the status and navigation bars as GPUI's
safe area, which a view keeps its controls out of. Back (on its release) is
Escape pressed and released in the window on top, as the keyboard's mapping
already gave it, so a dialog's own Escape (its Cancel) closes it and the
app's in-window overlays close first; where the window did nothing with it
(GPUI's result says the key went on, and the window on top is unchanged),
the window is closed as its close button closes it (`on_should_close` asked
first), and with only the first window left the task goes to the background
(`Activity.moveTaskToBack(true)`), not finished, so downloads go on. The
patch was written again on 2026-11-20 without the network, by the method
above: the trimmed archive made again by reversing the previous patch on
the copy (that patch then made again from it byte for byte), and the new
patch the `git diff` from it to the copy, checked to make the copy exactly.

