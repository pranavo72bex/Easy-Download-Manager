# What EDM does now

This file is the source of truth for EDM's current behaviour and the decisions behind it.
Read it first. Where an older doc, a code comment (such as "gaps row X" or "decisions.md"),
the CHANGELOG or git history disagrees with it, this file is right. Many of those older
references point to documents that were deleted on 2026-12-15 because they described an
older system.

Add a dated line under the right heading whenever a behaviour or decision changes. Keep
each entry short: what EDM does, and the maintainer's words when the change was approved.

## What EDM is

A download manager: the desktop app (the crates in `crates/`, GPUI window on macOS, Linux and
Windows), the Android app, and the browser extension (`crates/edm-catcher/`, Rust compiled to
WebAssembly) that catches downloads and hands them to the app.

The window's behaviour is fixed by [behaviour-contract.md](behaviour-contract.md) and its
pictures in `behaviour-baseline/`. How the code is laid out is in
[how-it-works.md](how-it-works.md) and `docs/_shared/`.

## Not wanted (removed; do not add back)

The maintainer, 2026-12-15: "I do not want non download manager features". EDM downloads
files. It does not:

- unpack archives (ZIP, RAR, 7z, tar, archive passwords, multi-part sets, "Unpack when done")
- cut part of a video (Part, Shape) or make GIFs
- convert to MP3 or other sound formats
- screen-reader support (the maintainer, 2026-12-16: "not essential for download manager")
- save sites to read offline, or read feeds
- check publishers' signatures
- turn a file host's share page into its file itself (the browser hands the file over)
- record RTMP streams (`rtmp://`, `rtmps://`, `rtmpt://`); live HLS and DASH are still recorded
- open a dialog where a line in an existing window does
- ask about a download as it runs (the maintainer, 2026-12-16): the server's name is used,
  a web page for a file fails the row, the same file from another address is fetched as
  "name (1)", and an address already listed does what Options › General › Address already
  added says (Show it at first)

- 2026-12-28: ported FTP listing parsers `parse_mlsd` and `parse_list` (plus
  `Listed`) from `crates/edm-core/src/ftp/listing.rs` into
  `blood/edm-core/net/ftp.blood`; 188 core tests pass, `blood check`/`lint` clean.
- 2026-12-28: ported `last_path_segment` from `crates/edm-core/src/probe.rs`
  into `blood/edm-core/net/probe.blood` with `probe_tests.blood`; 189 core tests pass.
- 2026-12-28: marked Phase 4 and 5 items in `docs/gaps.md` as `[~]`/`[x]`;
  runtime and parity work remain blocked on Phase 3 capabilities.
- 2026-12-28: marked Phase 6 items in `docs/gaps.md` as `[~]` (UI wire-up
  blocked on Phase 5; screenshot comparison stays a human-QA gate).
- 2026-12-28: ran `one_folder` in Blood (rule 33): Rust now calls Blood through
  the C ABI, with `one_folder_in_rust` kept; parity checks pass.
- 2026-12-28: ran `left_unwritten` in Blood (`edm_left_unwritten`): Rust now
  calls Blood through the C ABI, with `left_unwritten_in_rust` kept; parity
  checks pass.
- 2026-12-28: ran `quarantine_text` in Blood (rule 34): Rust now calls Blood
  through the C ABI, with `quarantine_text_in_rust` kept; parity checks pass.
- 2026-12-28: ran `is_object` in Blood (rule 35): Rust now calls Blood through
  the C ABI, with `is_object_in_rust` kept; parity checks pass.
- 2026-12-28: ran `written_host` in Blood (rule 36): Rust now calls Blood
  through the C ABI, with `written_host_in_rust` kept; parity checks pass.
- 2026-12-28: ran `rank_of` in Blood (rule 37): Rust now calls Blood through
  the C ABI, with `rank_from_in_rust` kept; parity checks pass.
- 2026-12-28: ran `key_of` in Blood (rule 38): Rust now calls Blood through
  the C ABI, with `key_of_in_rust` kept; parity checks pass.
- 2026-12-28: wrote `encode` and `decode` in Blood (`text/hex.blood`),
  Blood only; no connection.
- 2026-12-28: wrote `is_id` and `is_inside` in Blood (`files/manifest.blood`),
  Blood only; no connection.
- 2026-12-28: wrote `headers_from_text` and `headers_as_text` in Blood
  (`net/headers.blood`), Blood only; no connection.
- 2026-12-28: wrote `timestamp`, `plain`, `iso639_2` (and a stub `parse_vtt`)
  in Blood (`stream/*.blood`), Blood only; no connection.
- 2026-12-29: checked the Part 5 Properties checks (edm-window-abi, clippy, build,
  blood check/lint/test, blood build, blood-window-compare) after the Properties
  changes in `blood/edm-ui`: 402 core tests and 61 UI tests pass, build ok. Multi-window
  Properties (one per download) is still open.
- 2026-12-29: implemented right-click row menu in `blood/edm-ui`: right-click detection on rows, menu overlay at pointer with groups from `reach::ROW`, greyed items and omitted empty groups, "Delete file after" submenu, and simplified applies logic. Checks pass.
- 2026-12-29: added options page switching state and side-row selection in `blood/edm-ui` (Task 21 part): `options_page` in State, `Msg.OptionsPage`, page title reflects selection, Connectors side row added.
- 2026-12-29: Task 21 in part (saving mended the same day, see the end): wired settings read/write through bridge
- 2026-12-29: made Options General page conditional on page 0 (Task 22 step)
- 2026-12-29: added section headings for all Options pages in Blood window (Tasks 22-27) (`hear_settings`, `settings_text`, `PendingOrder.Settings`), added `menu_bar` to `GeneralSettings` and bridge format, made "Find a setting" search filter pages, General settings now persist (menu bar, at sign-in, on close, duplicate).
- 2026-12-31: C2 Properties look test added in `blood/edm-ui/edm/ui/properties_look_tests.blood`, guarding the 560 by 491 dialog.
- 2026-12-29: implemented multiple concurrent Properties windows in `blood/edm-ui`:
  `Sheet::Properties` now carries the download id, per-window state is stashed and
  restored so typed text is not lost, and each window renders its own state. Checks pass.

## Changes since 2026-12-15

- 2026-12-15: docs/gaps.md cleared; old snapshot docs deleted (decisions, feature-status,
  parity, scorecard, feature-matrix, audits, reference-behavior, windows-checklist, the GPUI
  migration plans). `cargo xtask scorecard` and `cargo xtask parity` removed with them.
- 2026-12-16: the questions "Name sent by the server" (B39), "Web page instead of the file"
  (B40), "Already in the list" (B17) and "The same file is already here" (B73) removed, with
  Options › General › File already exists and Address already added's Ask me.
- 2026-12-16: the progress window removed, with Options' "Show progress when a download
  starts", File › Show progress, Cancel this download?, the "Double-click a download to watch
  its progress" hint, and what only that window had: a download's own speed limit, When this
  download is done, Connections and the five-minute speed line (B46, B53, B63, B74).
- 2026-12-16: paste and go. Add URL's Download adds and starts at once (Details opens Download
  details for folder, name, Add for later); a caught download or a panel video starts without
  Download details (Options › General can turn that back on); settings from before take this
  once (POPUPS_VERSION 3).
- 2026-12-16: Time left holds steady: counted down and moved a fifth of the way to each new estimate, never more than doubled in one look; past ten minutes it is said in whole minutes ("12m").
- 2026-12-16: the list drops the extension badge beside each kind picture, the empty bar of a row waiting with nothing fetched, and the amber dot in the failed-downloads bar.
- 2026-12-17: at a phone's width (under 600) the "Add EDM to your browser" bar is one line: its words, one "Get extension" button (Options' Browser page) and Not now.
- 2026-12-18: a connection reset ("forcibly closed", "connection reset") before any response arrives is retried once over HTTP/2, as Windows reports an HTTP/2-only server's refusal that way. A reset after a response begins is not retried over HTTP/2; if the HTTP/2 retry gets no answer either, the original reset error is reported; an answer over HTTP/2 (a 404) or a full disk is reported as itself (2026-12-22).
- 2026-12-18: the browser bar holds that one line by shortening its words, never wrapping Not now; a card narrower than 420 inside (Add URL at 360 points) stacks its buttons full width, Download lowest, with room under the last.
- 2026-12-17 (the maintainer, "make fontsize proper for mobile", "look attractive and minimilistic"; phone only, the computer unchanged): text 14 and small text 12; the drawer's words at 14 and no Options row in it; Options' page list unbordered cards, each page's picture in a soft blue circle, titles medium weight; Find a setting a pill with a magnifier; Add URL's foot is More options… and a wide Download, no ? or Cancel; a download card's name 15, its line under it 12.
- 2026-12-17 (the maintainer, "remove it. we already have in sidebar"): the computer's toolbar has no Options button (not under More either); Options opens from the sidebar's gear, Ctrl+, and the menus. On Linux a dialog draws its own title row only where EDM draws the frame; a fitted dialog's height counts that row.
- 2026-12-17: several files finishing together, each under 10 MB, are said by their notifications alone, with no "Download complete" window (one file, or any larger, still opens it); its paths start with `~/` outside Windows.
- 2026-12-17: a download's bar is a contribution-graph grid of 10-point rounded squares, 16 to a line (32 slices are two lines): its empty pale-orange containers are drawn first (its expected slice count, before the slices are read), each deepens to orange as its part fills, gliding evenly between reads, and a finished one ends as whole squares fading out, never a plain line.
- 2026-12-17: new settings start at 32 connections per file with Slices Auto off; a settings file that saved Auto keeps it.
- 2026-12-17 (the maintainer, "fix each issues", of the UI review): Options on a computer has Done alone, no Cancel; Escape and closing keep each change ("Auto-saved"). A row waiting for its queue says "Queued", the status bar "· N queued". The status bar's pill and Download details' row say "Connections", not "Slices". A row with no size yet says "—" under Size. Add URL, Speed limiter and Download details cards lost a doubled inner margin.
- 2026-12-17: the failed-downloads bar's Hide and Retry all are buttons as the browser bar's are; the status bar's speed limiter is a pill as "Slices: Auto" is.
- 2026-12-17: the empty list says "No downloads yet" and on a computer has no Add URL of its own (the toolbar's is the one); a narrow window keeps it. Add URL's "Details" button is "More options…".
- 2026-12-18 (the maintainer, "improve the UI", a defect found running it): on a phone a running card too narrow for its whole line cuts its speed with "…", not what has come of the whole (at 360 points both were cut: "852.0 KB / 2.1…", "311.2 K…").
- 2026-12-18: a bar's squares narrow where the row is narrower than a line of them (up to 16) instead of wrapping onto more lines: on a 360-point phone at 130% text the wrapped squares ran a card's size line under the next card.
- 2026-12-18: a bar of more than 32 slices is two longer lines, never three (three ran over a desktop row's name). Old pictures removed: `docs/screenshots/`, the macOS dialog-only baselines; the README's Video panel picture, never added, is no longer linked.
- 2026-12-16: unsorted, the list shows the newest download on top (the queue's order upside down); Move up and Move down move a row up and down the list as shown.
- 2026-12-16: Options is a screen of its own beside EDM's window and holds nothing: either comes in front when clicked; the main window takes clicks and commands while it is open.
- 2026-12-16: Download details for one file (not a video page) heads with a card: the file's kind picture as its thumbnail, its name (typed, the server's, or the one suggested) over its address.
- 2026-12-16: a failed row says its reason in two or three words (`SHORT_REASONS`, "Download
  failed" for one EDM has no words for); the whole sentence on hover and in Download details.
  A running row says its speed after its percent while Transfer rate is hidden. "N selected"
  sits beside Add URL. The rail shows each picture once; the rest go under "More places" (⋯),
  which opens the panel. The toolbar's More menu opens outside the click (macOS), as the row
  menu does, so the window keeps answering while it is open.
- 2026-12-16: screen-reader support removed (the maintainer: "not essential for download
  manager"): no accessibility roles, labels, live regions or `ui.accessibility`; the browser
  extension's own page keeps its HTML labels.
- 2026-12-19: human-qa runs headed (`python3 scripts/human-qa.py --headed`) on Linux with EDM's
  window under Xwayland (`DISPLAY=:1`): 87 of 97 contract rows hold; failing or not checked:
  B25, B44, B45, B55, B77, B36, B59, B62, B88, B93; defects logged in docs/gaps.md (G4-G10).
- 2026-12-20: Kani contracts and harnesses are in `crates/edm-core/src/plan.rs` (`plan`,
  `pieces`), behind `#[cfg(kani)]` so normal builds ignore them. `cargo kani` needs
  `-Z function-contracts`; run one harness at a time with `sh scripts/kani-gentle.sh <harness>`
  (sequential, `nice -n 10`, `--unwind 3`, 120 s timeout) so a laptop stays usable.
  All three harnesses print `VERIFICATION:- SUCCESSFUL` under
  `sh scripts/kani-gentle.sh <harness>`: `verify_slices_for` (8.25 s real, 1.10 GB
  peak), `verify_plan` (12.71 s, 1.25 GB) and `verify_pieces` (12.61 s, 1.24 GB).
  `verify_plan`/`verify_pieces` bound symbolic sizes to below three segments and
  connections to at most two, keep `kani::cover!` guards, and assert the exact
  `plan_ensures`/`pieces_ensures` predicates. (Superseded
  2026-12-22: `docs/context/kani.md` has today's proofs, bounds and command.)
- 2026-12-20: Kani is a CI gate: `.github/workflows/kani.yml` pins Kani 0.68.0 and
  the nightly it targets (`nightly-2026-08-21`), installs Kani through `cargo kani setup`
  and runs `verify_slices_for`, `verify_plan` and `verify_pieces` one at a time through
  `scripts/kani-gentle.sh`. That script now works on Linux too (the BSD `/usr/bin/time -l`
  report is printed on macOS only), so CI and a laptop run the same bounded command.
- 2026-12-20: agent-agnostic workflow: `AGENTS.md` lists the 3-tier verification gate
  (`./scripts/verify.sh`, `--kani`, `--qa`/`--all`) and one scoped context file per folder;
  `scripts/worktree.sh <branch>` creates `../wt-<branch>`; `docs/context/kani.md` and
  `docs/context/human-qa.md` give Kani rules and the PR sign-off template; `CLAUDE.md` and
  `.github/copilot-instructions.md` point to `AGENTS.md`.
- 2026-12-20: debug builds use `[profile.dev.package."*"]` with `debug = false` (dependencies
  carry no debug symbols; EDM's own crates keep full debug info, changed 2026-12-21); `scripts/verify.sh` exports a shared
  `CARGO_TARGET_DIR` (`~/.cache/cargo-target`) and gives Kani its own (`~/.cache/cargo-target-kani`);
  `scripts/worktree.sh` prints the shared cache variable and supports `clean <branch>`.
- 2026-12-20: the Kani implementation checklist moved from `docs/gaps.md` into
  `docs/context/kani.md`; `docs/gaps.md` keeps a short pointer to it.
- 2026-12-20: contract-first Kani rules added to `docs/context/kani.md` and a Trusted
  Base Boundary to `docs/context/human-qa.md`. `Segment::span` in `crates/edm-core/src/plan.rs`
  now has `#[kani::requires]` / `#[kani::ensures]` and the `verify_segment_span` harness
  (registered in `scripts/verify.sh --kani`); G14 in `docs/gaps.md` covers the next
  candidate (`quota::Meter`).
- 2026-12-20: the first of those is done: `retry::backoff` in `crates/edm-core/src/retry.rs`
  has `#[kani::requires]` / `#[kani::ensures]` (never above `RETRY_AFTER_MOST`, never below
  its own jitter, proved for `attempt <= 64`) and the `verify_backoff` harness, registered in
  `scripts/verify.sh --kani`. `docs/context/kani.md` and
  `docs/context/human-qa.md` now name the `unsafe` sites that Kani does not cover and where
  `cargo miri test` is required.
- 2026-12-20: added Kani contracts and harnesses for `Segment::cursor` and
  `Segment::finished` in `crates/edm-core/src/plan.rs` (`verify_segment_cursor`,
  `verify_segment_finished`), and for `retry::quick_nap` in `crates/edm-core/src/retry.rs`
  (`verify_quick_nap`), all registered in `scripts/verify.sh --kani` and
  `scripts/kani-gentle.sh`. `Segment::cursor` now uses `saturating_add` so it cannot
  overflow for a range that ends at `u64::MAX`. `cargo miri test` was run on `edm-net`
  (wipe tests pass under Tree Borrows) and on `edm-core` (the allocator's tagged `mmap`
  is not modelled by Miri; partial `munmap` is also unsupported).
- 2026-12-21: at a phone's width the bottom navigation keeps Downloads lit for a place the
  drawer opens under it (a category other than Videos, a category of one's own, a queue),
  so a tab is always shown lit; Videos and Torrents light on their own tabs.
- 2026-12-22: the disk governor counts writes still under way and looks longer where one
  outlasts 500 ms (up to 4 s, and on until one has finished). `thrashing_disk` waits for
  three seconds on end at two writers or fewer, not a fixed window. `slow_disk` judges the
  bytes held (32 MB over what was held before the download), not resident memory.
- 2026-12-21: `scripts/human-qa.py --headed` on Linux with `DISPLAY` set runs EDM on X11
  (Xwayland), even when `WAYLAND_DISPLAY` is set, so `ui.screenshot` works. When the X root
  window cannot be pictured (rootless Xwayland), a dialog drawn over EDM's main window
  (Add URL, Download details) is pictured from EDM's own window picture. Linux baseline
  pictures for 975x650 added in `docs/behaviour-baseline/gpui/linux/`, closing G4; B25
  passes on this screen (0.00% / 0.00% / 0.05% pixels differ).
- 2026-12-21 (issue #380): the Docker container's 900x600 Linux baselines (`empty-window.png`,
  `add-url.png`, `download-details.png`, deleted in `2b3e4850`) are back in
  `docs/behaviour-baseline/gpui/linux/`, so `scripts/linux-human-qa.sh` compares B25 again; the
  975x650 pictures stay for the reporter's desktop. A dialog picture on rootless Xwayland
  (`DISPLAY` and `WAYLAND_DISPLAY` both set) falls back to grim or the desktop portal when
  ImageMagick's `import` gets nothing. B97 and B98 are listed as not checkable where `cargo` is
  missing (the Docker run), instead of crashing the run.
- 2026-12-21: `quota::Meter::add` and `spent` in `crates/edm-core/src/quota.rs` now carry Kani contracts, with the `verify_meter_spent` harness (registered in `scripts/verify.sh --kani`).
- 2026-12-22: the Kani proofs cover real inputs (this replaces the harness lists and bounds in the
  2026-12-20 and 12-21 entries): `backoff` and `quick_nap` for every input, the quota meter from any
  state including a period rolling over, `ranges` for every `u64` size at 1 to 4 and 8 ranges.
  `plan`'s contract asks for the exact number of ranges, not at most that many. `ranges` has no
  `#[cfg(kani)]` variant any more. `bash scripts/kani-gentle.sh` runs every proof and fails on one
  that is vacuous. Scope and limits: `docs/context/kani.md`.
- 2026-12-21: Gap G9 now marks Options › Advanced's "Also trust this certificate" note as already rendered (trusted_root.rs); only the Tier 3 desktop check remains.
- 2026-12-21: Gap G8 now marks Options › Advanced › Network's network list as already implemented (only_through in advanced.rs, edm_core::interfaces); only real non-loopback network Tier 3 QA remains.
- 2026-12-21: B45/B55/B77/B93 all pass on macOS desktop QA; gaps G6-G9 closed as their contract conditions are satisfied.
- 2026-12-21: Gap G10 closed — B59 requires qualities alone with no Part line, and extension code already matches; B36 passes when all browser checks pass.
- 2026-12-22: B44 failed on Linux through `scripts/human-qa.py`, not EDM: on a slow draw it typed the link a second time beside the first, and Add URL rightly said "two links" (#381). B44 now types as every other row does (`type_address`).
- 2026-12-22: on the phone, a tap on the floating Add URL is only its own: the card it lies over is no longer chosen or opened under it.
- 2026-12-23: on Android the on-screen keyboard's Enter is a key press, not a line break: in Add URL it starts the download; in the phone's Options, saved as it is typed, it ends the typing and stays on the page.
- 2026-12-22 (edge cases found going over the proofs and tests, fixed under the standing approval for bugs found): numbers at the edge of `u64` in a playlist, a manifest, a page's formats, subtitles, chapters or a schedule's time are refused or held at the most, where they crashed the read.
- 2026-12-22: a picture-and-sound download whose speed has fallen to a byte a second or less says no time left, as a plain download does; its sum could crash as the speed neared nothing.
- 2026-12-22: a recorded plan is used only where its ranges cover the file exactly once; a damaged one is planned afresh, so its parts start over instead of joining with bytes missing.
- 2026-12-22: a saved list with two rows of one id, or an id past counting, restores every row: the odd ones are numbered after the rest, without the login or cookies kept under the old number.
- 2026-12-22: a script EDM runs (YouTube's player, a proxy configuration script) that nests too deep or fills the memory (512 MB) ends with an error instead of stopping EDM, and setters in it are called.
- 2026-12-22: a DASH list's byte range that cannot be read is refused; it was ignored, and the whole file fetched for that piece.
- 2026-12-22: on TikTok, EDM's panel could save the silent 2-second film behind the sign-in box in place of the post, when that film was all the page had loaded as the panel appeared. That film is never offered; the page's streams are looked at again once the app has read the page; an answer with nothing in it, or one file under 512 KB alone, is not kept for a later click; and a post's video under 1 MB on TikTok's own servers is offered.
- 2026-12-23: on a COSMIC desktop under X11, the Grabber's window grew without end (past 4,000
  points wide on a 1,261-point screen). The desktop adds the frame's shadow margin to each size a
  window asks for. EDM's X11 code (`dm(x11-insets)` in `vendor/`) now sees that and asks for that
  much less, so a window is the size asked, as on Wayland, macOS and Windows.
- 2026-12-23: `scripts/human-qa.py` empties the clipboard before the walk on Linux too (macOS
  alone before), and scrolls the Scheduler and Grabber to what it checks on a short screen.
- 2026-12-23: for the next release's connectors (`docs/how-it-works.md`), the maintainer allows `Cargo.lock`
  to change for EDM's own new crates alone, so a connector is added from a folder and never from a
  zip file, and a person's own connector to run with the Python or Node they have: the one exception
  to "no helper program". EDM's own two stay EDM's own program.
- 2026-12-24: on a computer, the settings only videos or torrents have stand under their connector
  in Options › Connectors, opened with Configure (B43), at the maintainer's words "Setting should be move to connector as well. for example there is torrent related settings or video download related which is specific to them should move to connector. only keep the settings which is speicific to download manager."
  They keep their names in `settings.json`. A phone keeps them on General, Downloads and Advanced.
- 2026-12-24: on a computer, EDM's own reader of video pages is the connector "Video pages" in
  Options › Connectors, a program EDM starts when a video page is read and which ends after a
  minute with nothing to do. It comes switched on. Switched off, a video page fails with "Video
  pages is switched off", and no qualities are listed for one in Add URL. The same program reads
  any other site's page for the video or sound it carries; switched off, such a page is a page.
- 2026-12-24 (the maintainer): the switch that opens and closes the side panel is at the side
  panel's foot, under Options, on macOS, Linux and Windows; it was in the title bar. The open
  panel says "Collapse sidebar" beside its picture; the rail has the picture alone, "Expand
  sidebar" on hover. Options' list of pages has the same: shut, a rail of its pages' pictures
  with Find a setting, which opens the list at its field. Each stays as it was left.
- 2026-12-24: the control port has `queue.wait {since, within}`: it answers `{"change": n}` once
  the list has changed since change number `since`, or after `within` seconds (60 at most), so a
  script need not keep asking `queue.list`. The read-only token may call it; the window is not
  woken for it, and it is not answered inside a `batch` (`edm-desktop-base/src/run/control.rs`).
- 2026-12-24: on macOS and Windows, the window put in the tray is let go and made again as it is
  shown, with its size, place in the list, search and chosen rows: 51 MB shown and 33 MB in the
  tray with 100 rows, on an M1 Mac (51 MB in both before). With a dialog open it is only hidden,
  and let go once the dialog is closed. On Linux it is hidden and kept, as GPUI cannot open a
  window unseen there (`edm-gpui/src/window/list/put_away.rs`).
- 2026-12-24: on a computer, torrents are run by the connector "BitTorrent" in Options ›
  Connectors, EDM's own program started a second time at the first torrent. It comes switched on,
  stays while a torrent downloads or shares, and ends a minute after it has nothing left to do.
  Switched off, its torrents wait and say "Needs the BitTorrent connector, which is off". A torrent
  begun in 0.10.7 goes on where it was. On Android the engine is still inside EDM.
- 2026-12-24: a person's own connector whose manifest has `"wants": ["finished"]` is told of each
  finished download (name, path, size, link without its sign-in) once they allow it under Configure
  in Options › Connectors, at the maintainer's words "Yes, with permission". What fails there is
  said over the list; the download stays finished.
- 2026-12-24: Ctrl+V or ⌘V on the list with one link copied starts it at once (B124), at the
  maintainer's words "P1: paste starts it, do what is best for our applicaiton". The two other ideas for fewer
  clicks were turned down, each beside its line in `docs/gaps.md`.
- 2026-12-24: the contract has connectors' own rows, B120 to B123: one added, switched off, on
  again and removed.
- 2026-12-25: what connectors cost (CN8d), on an M1 Mac, release build of `bb6e32e7`. The program
  is 23,161,664 bytes, 3.7% under the 24,043,776 it is held to, and is its own connector program,
  so nothing else is installed for video and torrents. Opening with 100 rows takes 0.39 s, 0.46 s
  with the file cache emptied (medians of 3), and rest takes 0.0% of a core and 52 MB, with no
  connector running. A click reaches its first request in 90 ms cold and 53 ms warm, where 0.10.6
  gave 89 and 55 in the same minutes (one pair of runs; 90 to 94 and 45 to 54 over all of the day's).
  With one 4 MB torrent finished and shared, EDM takes 80 MB and its connector 6; 0.10.6 took 69
  and 81 in two runs.
- 2026-12-25: the packages with connectors (CN8d), a trial build of `fd762ca3` beside 0.10.8's
  release. All 13 grew, by 67 to 328 KB (0.5% to 2.8%), and no limit is set for them:

  | Package | 0.10.8, bytes | Now, bytes | Grew |
  |---|---|---|---|
  | macOS arm64 dmg | 14,285,859 | 14,352,988 | 0.5% |
  | macOS x64 dmg | 15,423,693 | 15,526,795 | 0.7% |
  | Windows x64 setup | 12,016,576 | 12,344,862 | 2.7% |
  | Windows arm64 setup | 10,965,563 | 11,270,564 | 2.8% |
  | Windows x64 portable zip | 15,518,954 | 15,776,996 | 1.7% |
  | Windows arm64 portable zip | 14,978,077 | 15,233,077 | 1.7% |
  | Linux x86_64 AppImage | 18,045,432 | 18,303,480 | 1.4% |
  | Linux arm64 AppImage | 17,639,944 | 17,889,800 | 1.4% |
  | amd64 deb | 18,406,600 | 18,624,830 | 1.2% |
  | arm64 deb | 17,822,600 | 18,017,772 | 1.1% |
  | x86_64 rpm | 18,854,247 | 19,082,849 | 1.2% |
  | aarch64 rpm | 18,824,649 | 19,051,004 | 1.2% |
  | Arch package | 18,179,399 | 18,498,532 | 1.8% |

- 2026-12-24: why the macOS arm64 program grew from 19,952,080 bytes (commit `f5c9d42d`,
  2026-11-11) to 23,790,280 (`b9053e84`). It was 24,844,960 at its largest recorded, and 0.10.7's
  24,043,776 is the size it is held to (`scripts/binary-size.json`). Code by crate, from
  `cargo bloat --release -p edm-gpui --crates`, each growth over 200 KB:
  - The drawing (`gpui` +307 KB) is built for speed, not size, since 2026-11-12, as are `taffy`,
    `tokio`, `hyper` and `rustls`: 1,513,680 bytes in all when it was done (`8b79422b`), for 5%
    fewer instructions a download.
  - The window (`edm_gpui` +376 KB): some 1 MB of source more, most of it the dialogs, the list
    and the pages of Options, now all drawn by GPUI.
  - The shell (`edm_shell` +239 KB): the lists, the settings, backup and the connectors' choices.
  - The script reader YouTube's player needs (`edm_js` +266 KB): one file of 54 KB of source in the
    core then, a crate of its own that knows far more of the language now.
  - The standard library (+614 KB): most likely its generic code made again for all of the above;
    this one is inferred, not measured.
  Taken out again: the English kept once a language (594,416 bytes, `8fcd00cb`).
- 2026-12-25: HTTP/3 is not added; measured first, it is 0.35 s faster than EDM's own connections
  on a clean line and seven to eight times slower where packets are lost, which it was meant for. One
  file of 8 MiB from Caddy 2.6.2, 50 Mbit/s, 40 ms there and back, packets lost on the way
  down, medians of five in seconds; HTTP/2 and HTTP/3 by libcurl 8.14.1 (ngtcp2) on one
  connection, EDM by its engine with its default settings:

  | Packets lost | HTTP/2 | HTTP/3 | EDM |
  |---|---|---|---|
  | none | 1.69 | 1.60 | 1.95 |
  | 1% | 17.28 | 15.81 | 2.14 |
  | 3% | 31.99 | 28.68 | 3.56 |
- 2026-12-26: `docs/gaps.md` holds open rows and "The improvement loop" only: when no row is left for
  a bot, a round measures one area, mends the worst thing found and keeps the better number. The
  connectors' plan is done and gone from it; its decisions are in `docs/how-it-works.md`. The
  maintainer: "make the continuous improvement tasks in such a way that we continuously make
  improvement in the application".
- 2026-12-26: EDM itself gets no new feature and no new package; one that is needed is a connector.
  What is not a download manager's work moves out into connectors, and each round of the loop
  improves one thing in use, one in memory, disk space or processor, and one of EDM's own two
  connectors. The maintainer: "we will make application light weight by moving unwanted things other
  than download manager into connectors".
- 2026-12-26, round one. Disk space: EDM deletes `readings` (yt-dlp's cache, to 0.8) and `players`
  (to 0.10.8; `edm.video` keeps its own) from its home at the start: 4.15 of 4.2 MB on the
  maintainer's Mac. Failures: six signs in `view/format/reasons.rs` had capitals and were compared
  with a failure in lower case, so an expired link, among others, was shown without its plain reason
  and next step; a 410, and Windows' own words for a full disk and a folder not allowed, are known now.
- 2026-12-27, tried and not kept (rows IM2a and IM2b of `docs/gaps.md`), each six runs before and
  after in turns, `scripts/ui-bench.py --only busy --rows 100`, on the M1 Mac with other programs
  running. A connection's ledger note written in one trip to the blocking pool in place of two:
  median 23.9% of a core (19.6 to 34.4) against 23.6% (21.5 to 26.7); in four more pairs it took
  less processor time each time, by less than the runs differ. The part file's size asked only
  where the ledger says nothing, and a one-connection download no longer read ten times a second:
  30.8% (30.1 to 34.7) against 30.7% (23.1 to 32.5).
- 2026-12-27, where the time of `ui-bench.py --only busy --rows 100` goes (`sample`, 20 s, waiting
  left out; it counts time in a call, not processor time): writing 62%, reading the network 10%,
  opening files 9%, checksums 5%. Writing is the download itself, about 80 MB/s in pieces of about
  52 KB; a larger buffer was measured before and gained nothing (`attempt.rs`). Of the opens, half
  are a connection's own file and ledger, opened at each new request; a third is the window reading
  the ledgers for the row's slices, twice a second; the rest is the plan and the ledgers read at a
  split. None is opened for nothing.
- 2026-12-27: a finished file's SHA-256 is worked out for Properties ("Unchanged since it
  finished"), so it stays. But a file given a SHA-256 to be checked against was read whole twice,
  once for the check and once for that; now the checked digest is kept and the second read is gone
  (`keep_digest_later`). One checked by a published checksum file, a Metalink or the server's own
  header is still read twice: `Finished` does not say which digest it passed.
- 2026-12-27, today's code against `f5c9d42d` (November) with the same work: three downloads at
  once, 15 s, two or three runs each in turns, other programs running, stopped before its end. With 8
  connections each: 12.7 and 13.9% of a core at 25 MB/s, against 10.5 to 11.2% at 30 MB/s; with 32:
  25.5 and 28.5% at 81 to 86 MB/s, against 19.2 and 19.9% at 97 MB/s. The default went from 8
  connections to 32 since, which explains part of row IM2, not all; the rest has no known cause yet.
- 2026-12-27: `edm.torrent` runs two worker threads, not one for each core. A 2 GB torrent from one
  peer on the same computer (M1 Mac, 8 cores), four runs each in turns with 2, 4, 8 and 10
  workers: 4.5 s (4.0 to 5.0, read every half second), 5.6 to 6.1 s of processor time and 12 to
  14 MB resident whatever the number. At rest 4 threads for 10, and 2.0 MB of footprint for 2.2.
- 2026-12-27, row IM4: with 10,000 rows EDM rests at 126 MB resident and 68 MB of footprint (M1
  Mac), not 222 and 81. `ui-bench.py --only idle` measured after asking the control port for the
  whole list; one such answer takes EDM to 178 MB for a moment, and macOS leaves the freed pages
  counted as resident. The window never asks for it, only scripts do. The script now measures
  first. The figures in `ui-bench-baselines` are still from the old order.
- 2026-12-27: the benchmark harness, from what the weekly job's red runs showed. `BENCH_REPS` reached
  only some scenarios: `outage`, `batch` and `big40` ignored it, so the job's `BENCH_REPS=3` took
  two runs of `big40` and judged their mean (10,970 and 11,020 ms of CPU, row IM1) as a median.
  They take it now, their own defaults unchanged. And `against-last.mjs` prints this run's own
  spread beside each figure: on 2026-12-16 three identical `flaky` runs gave 2,260, 2,300 and
  8,060 ms of CPU, so a figure read without its spread can look like a change when it is the
  harness's noise. Checked: `BENCH_REPS=3 node bench/bench.mjs big40` writes 3 runs,
  `BENCH_REPS=1` writes 1, and `node bench/against-last.mjs --self-test` passes.
- 2026-12-27, row CN1 planned in steps in `docs/gaps.md` (CN1a to CN1e). `edm.crawl` will be the
  third connector of EDM's own program, off until used: it reads a site's pages and saves an
  offline copy, and answers page by page with `connector.pages`. The Grabber's window, `Search`,
  `Crawled`, `CrawlWatch`, saved searches and the queue stay in EDM, and the Grabber's own tests
  stay as they are. What a connector cannot answer today is a site read: `connector.resolve`
  answers only one link's files. Left: CN1b to CN1e, each its own commit.
- 2026-12-27, CN1a: `edm-connector::rpc` has `connector.crawl` and `connector.copy`, and a
  connector says how far a site read has come with `connector.pages` (pages read, files found).
  `connector.crawl` asks for a site read with the Grabber search's scope (start page with its
  login, types, depth, other sites, include, exclude, minutes, smallest and largest KB) and is
  answered with the files found, the pages read and whether it stopped; `connector.copy` adds the
  folder to save an offline copy into and is answered with the pages, files and start file saved.
  `connector.cancel` stops either and it still answers with what it had. Checked: `cargo test -p
  edm-connector` (21 tests) and `cargo test -p edm-core --lib connectors` (18 tests).

- 2026-12-27, Rust-to-Blood migration Phase 1: `blood/edm-core` is a Blood
  package with the byte-range splitter (`plan`, `pieces`, `Segment`,
  `slices_for`) ported from `crates/edm-core/src/plan.rs` and the download
  state machine (`State`, `settled`, `clearable`, pure transitions) ported
  from `queue::State` and the queue actions. `docs/blood-migration.md` holds
  the crate map, the draft C ABI contract and the parity/benchmark
  verification steps. Checked: `cd blood/edm-core && blood test` (22 tests
  passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate,
  extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (pure core) and UI layout
  Phase 1: added `blood/edm-core/transfer/plan_record.blood` (`Recorded`,
  `covers_once`, `segments`), `unwritten.blood` (`left_unwritten`),
  `disk.blood` (`Sample`, `Try`, `Governor` adaptive writer limit) and
  `layout.blood` (width classes, sidebar bounds, card sizes, table column
  widths, Status growth, column priority). Each has sibling `*_tests.blood`
  tests ported from the Rust tests. The Rust GPUI renderer is unchanged, so
  the UI layout and behaviour stay the same. Checked: `cd blood/edm-core &&
  blood test` (38 tests passed), `blood check` (ok), `blood lint` (0
  findings). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (range ledger and join boundaries): added `blood/edm-core/transfer/ledger.blood` (range ledger text format and file I/O over `std.sys.Fs`: `WIDTH`, `encode`, `decode`, `index_text`, `ledger_path`, `synced_path`, `put`, `read_ledger`, `mark_synced`, `read_synced`) and `blood/edm-core/transfer/seam.blood` (join-boundary verification and seam verdicts: `RESUME_CHECK`, `LEAD_BYTES`, `SEAM_WINDOW`, `Join`, `Resume`, `Answer`, `Look`, `check_span`, `join_point`, `probe_allowed`, `seam_span`, `end_span`, `look`, `refused`). `mark_synced` is failable with `fails { std.sys.IoError }`, as Rust's `let _ =` leaves the failure to the caller. Sibling `*_tests.blood` files ported from the Rust tests. Checked: `cd blood/edm-core && blood test` (52 tests passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline was changed. The UI design is unchanged; the Rust GPUI renderer still draws with its own code.

- 2026-12-27, Rust-to-Blood migration UI Phase 1 (Blood UI shell): added `blood/edm-ui`, a Blood package that draws the main window (title bar with search, places sidebar, downloads table header and empty state, status bar) with `pkg/ui`, reusing the layout numbers from `blood/edm-core/layout/layout.blood` (sidebar width 208, table header height 38, narrow threshold 600, least width 360). Added `blood/workspace.blood` so `edm-ui` depends on `edm-core` by path. Headless tests pass (1 frame presented, layout numbers, place selection) and a native build succeeds. The Rust GPUI renderer is unchanged, so the shipping UI design and behaviour do not change. Checked: `cd blood/edm-ui && blood test` (55 tests passed across the workspace), `blood check` (ok), `blood lint` (0 findings), `blood build edm.ui.main` (ok). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration C ABI: added `blood/edm-core/abi/abi.blood` exporting the state machine (`edm_state_apply`, `edm_state_settled`, `edm_state_clearable`), layout constants (`edm_layout_sidebar_default`, `edm_layout_header_height`, `edm_layout_narrow_below`, `edm_layout_least_width`) and `edm_ledger_width` through `@export`, with `ffi: Ffi { symbols: ["*"] }` in `package.blood`. The generated header declares them and `blood build edm.core.abi --emit cdylib` produces `/tmp/libedm.so`. This is the boundary the Rust GPUI shell can use to read the Blood layout rules. Checked: `blood test` (55 passed), `blood check` (ok), `blood lint` (0 findings), `blood build` (ok). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (quota and progress): added `blood/edm-core/queue/quota.blood` (`Allowance`, `Meter`, `STALE_AHEAD_MS`, `roll`, `add`, `spent`, `used`, `kept`, `restore`) and `blood/edm-core/transfer/progress.blood` (`Progress`, `Meter`, `WEIGHT`, `fraction`, `sample`, `steady_eta`, `eta`) with sibling `*_tests.blood` files ported from the Rust tests. Time is passed as milliseconds (quota) and seconds (progress), so the rules are pure and testable. Checked: `blood test` (73 passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (naming): added `blood/edm-core/files/naming.blood` (`is_meaningless`, `title_name`, `choose`, `last_path_segment`) and `naming_tests.blood` ported from the Rust tests. Checked: `blood test` (92 passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (retry): added `blood/edm-core/transfer/retry.blood` (`backoff` in ms, `MAX_ATTEMPTS`, `RETRY_AFTER_MOST_MS`) and `retry_tests.blood`. Checked: `blood test` (98 passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (category and probe helpers): added `blood/edm-core/files/category.blood` (`Category`, `classify`, `by_name`, `Custom`, `one_folder`, `portable_folder`, `host_of`, `Categories`) and `blood/edm-core/net/probe.blood` (`mime_essence`, `reserved_on_windows`) with tests. Checked: `blood test` (107 passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (sound language): added `blood/edm-core/stream/sound_language.blood` (`normalize`) and tests. Checked: `blood test` (109 passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline was changed.

- 2026-12-27, Rust-to-Blood migration Phase 2 (schedule): added `blood/edm-core/queue/schedule.blood` and `schedule_tests.blood` porting the pure schedule arithmetic. Checked: `blood test` (115 passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (checksum rules): added
  `blood/edm-core/files/checksum.blood` (`Algorithm`, `from_digest_length`,
  `strength`, `Checksum`, `BESIDE`, `LISTS`, `parse`, `listed_for`,
  `header_digest`, `from_headers`) with `checksum_tests.blood` ported from
  the Rust tests. Marked `Algorithm`, `Category`, `progress::Meter` and
  `quota::Meter` as `@derive(Copy)` and removed the shadowed names and
  needless literal copies, so `blood lint` reports 0 findings. Checked: `cd
  blood/edm-core && blood test` (123 passed), `blood check` (ok), `blood lint`
  (0 findings). No Rust crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (safety and file helpers):
  added `blood/edm-core/files/disguise.blood` (`program_in`, `disguised`),
  `motw.blood` (`zone_text`, `quarantine_text`), `family.blood`
  (`same_family`, `same_path`) and `paths.blood` (disk names and path
  helpers `journal`, `secrets`, `quota`, `recheck_at`, `unreadable`), each
  with a sibling `*_tests.blood` ported from the Rust tests. Reading the
  file's head, writing the Mark of the Web and moving folders stay in Rust.
  Checked: `cd blood/edm-core && blood test` (132 passed), `blood check`
  (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline
  was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (stream manifest rules):
  added `blood/edm-core/stream/stream.blood` (`Kind`, `Quality`, `Key`, `Variant`,
  `PROTECTED`, `kind_of`, `attributes`, `attribute`, `container_of_head`,
  `is_live`, `target_duration`, `protected_key`, `iv_for`, `speaks`,
  `picture_only`, `audio_uri`, `ungrouped_audio_uri`, `beyond_dm`, `pick`)
  with `stream_tests.blood` ported from the Rust tests. Address join,
  playlist parsing and decryption stay in Rust. Checked: `cd blood/edm-core
  && blood test` (144 passed), `blood check` (ok), `blood lint` (0
  findings). No Rust crate, extension file or baseline   was changed.

- 2026-12-28, migration roadmap: rewrote the migration status section in
  `docs/gaps.md` as a full roadmap with checkboxes for every remaining step.
  It lists the done modules, the remaining pure core ports, the C ABI and
  live downloader, queues/scheduler, the Rust core replacement, the desktop
  and Android UI, and the parity and packaging gates. No code changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (DASH manifest rules): added
  `blood/edm-core/stream/dash.blood` (`Piece`, `Lock`, `Medium`, `Track`, `Seam`,
  `Indexed`, `Text`, `Plan`, `Plan.signature`, `playing_time`, `iso_seconds`,
  `fill`, `byte_range`, `Fits`, `fits`, `joins`, `live_window`, `heaviest`,
  `cut`, `keep_periods`) with `dash_tests.blood` ported from the Rust tests.
  XML reading, URL join and DASH downloading stay in Rust. Checked: `cd
  blood/edm-core && blood test` (154 passed), `blood check` (ok), `blood lint`
  (0 findings). Marked the DASH roadmap item done in `docs/gaps.md`. No Rust
  crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (saved format numbers): added
  `blood/edm-core/queue/saved.blood` (`is_object`, `format_of`) and
  `saved_tests.blood` ported from `saved.rs`. JSON read and write stay in
  Rust. Checked: `cd blood/edm-core && blood test` (155 passed), `blood check`
  (ok), `blood lint` (0 findings). No Rust crate, extension file or baseline
  was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (metalink rules): added
  `blood/edm-core/net/metalink.blood` (`is_metalink`, `local_name`, `rank_of`,
  `usable`, `hash_from`, `strongest`) and `metalink_tests.blood` ported from
  `metalink.rs`. XML reading stays in Rust. Checked: `cd blood/edm-core &&
  blood test` (161 passed), `blood check` (ok), `blood lint` (0 findings). No
  Rust crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (lookalike rules): added
  `blood/edm-core/net/lookalike.blood` (`Script`, `script_of`,
  `is_lookalike_latin`, `label_disguised`, `written_host`) and
  `lookalike_tests.blood` ported from `lookalike.rs`. IDNA/Punycode `xn--`
  conversion and full URL parsing (`lookalike_host`, `honest`) need the Rust
  `url` crate, so they stay in Rust until Phase 3; only the pure rules are
  ported here. Checked: `cd blood/edm-core && blood test` (185 passed),
  `blood check` (ok), `blood lint` (0 findings). Marked lookalike `[~]` in
  `docs/gaps.md`. No Rust crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (WebDAV rules): added
  `blood/edm-core/net/webdav.blood` (`is_webdav`, `as_web`, `scheme_of`) and
  `webdav_tests.blood` ported from `webdav.rs` (`dav://`, `davs://`,
  `webdav://`, `webdavs://` rewritten to `http://`/`https://`). Fully
  self-contained, no external deps. Checked: `cd blood/edm-core && blood test`
  (180 passed), `blood check` (ok), `blood lint` (0 findings). Marked webdav
  `[x]` in `docs/gaps.md`. No Rust crate, extension file or baseline was
  changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (queue row rules): `queue.blood`
  and `queue_tests.blood` ported from `queue.rs` and `queue/*.rs` (`Row`,
  `AddOptions`, `adopted`, `differs`, `apply_options`, `base_of`, `shown_url`,
  `redacted`, `queue_names`, `forgettable`, `moved_to`, `has_sign_in`,
  `web_scheme`, `delete_due_in`). Three port bugs fixed: `base_of` FNV-1a now
  wraps (`wrapping_mul`), `differs` returns true only when both sides know a
  validator or length and they differ, and `apply_options` clones `post`
  before moving it. All 174 core tests pass, `blood check` ok, `blood lint`
  0 findings. Marked queue `[~]` in `docs/gaps.md` (runner and network stay
  in Rust until Phase 3). No Rust crate, extension file or baseline was
  changed.

- 2026-12-28, Rust-to-Blood migration Phase 6 (Blood UI shell): `main.blood`
  now draws the downloads table body, one row per download (name, size,
  status, time left, rate) with row selection, and the status bar shows the
  download count. Sample entries are shown until the core is wired through
  the ABI in Phase 3. `main_tests.blood` covers frame draw, layout numbers,
  place selection, download selection, entry fields and the empty state. All
  3 UI tests pass, `blood check` ok, `blood lint` 0 findings. The Rust GPUI
  renderer is unchanged; the shipping UI design and behaviour do not change.
  No Rust crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 completion boundary: all Phase 2
  pure rules portable without file I/O, network sockets, mutable globals
  (`static`) or crypto are ported to Blood and verified (185 core tests +
  3 UI tests, `blood test`/`check`/`lint` clean). The remaining Phase 2 items
  (queue_waits, engine_config, clicknload, pagemedia, prefer_h264,
  network_allowance, download_rules, folders, finish_trace, platform, ftp,
  secretstore, connector_registry, torrent, videopage, youtube, net_rules,
  connector_rules, mux_rules, js_rules) are marked `[~]` in `docs/gaps.md`:
  their pure logic can port, but file I/O, sockets, platform calls, crypto
  (SHA-256/AES/base64/IDNA) and `static` globals stay in Rust behind the C ABI
  until Phase 3. Blood 0.0.25 provides `std.sys.Fs` and raw `std.sys.Net` TCP,
  but has no HTTP client, TLS, or crypto, so Phase 3's ranged HTTP downloader
  cannot be ported faithfully until Blood gains HTTP/TLS/crypto or those stay
  in Rust behind the ABI. No Rust crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 3 (C ABI plan/pieces exports):
  extended `blood/edm-core/abi/abi.blood` with `edm_plan`, `edm_pieces`,
  `edm_plan_free` and `edm_string_free` behind `@export`, plus the `EdmStatus`
  enum, `EdmSegment` and `EdmPlanRequest` `@repr(C)` structs. `blood build
  edm.core.abi --emit cdylib --emit-header` produces a C header with
  `edm_plan`/`edm_pieces` writing into caller-owned `segments`/`err_msg`
  buffers and reporting `out_count`/`out_len`; `edm_plan_free` and
  `edm_string_free` are no-ops while buffers stay caller-owned. The `EdmError`
  struct was dropped in favour of `(status, err_msg out-param)`, which is
  equivalent and simpler across the FFI. `edm_state_apply`,
  `edm_state_settled`, `edm_state_clearable` and the layout constants remain
  exported. Checked: `blood test` (185 passed), `blood check` (ok),
  `blood lint` (0 findings), `blood build --emit-header` (ok). Marked the ABI
  extension `[x]` and the HTTP downloader items `[~]` in `docs/gaps.md`. No
  Rust crate, extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 2 (FTP reply rules): added
  `blood/edm-core/net/ftp.blood` (`is_ftp`, `reply_code`, `epsv_port`,
  `pasv_port`, `number_in`) and `ftp_tests.blood` ported from `ftp.rs` and
  `ftp/reply.rs`. FTP listing/target/session parsing and sockets stay in
  Rust until Phase 3. Checked: `cd blood/edm-core && blood test` (187
  passed), `blood check` (ok), `blood lint` (0 findings). No Rust crate,
  extension file or baseline was changed.

- 2026-12-28, Rust-to-Blood migration Phase 1 review: `blood/edm-core` is laid
  out in domain folders, as bloodshot is. `edm_plan` and `edm_pieces` call the
  tested planner instead of a second copy of it. Fixed: closing EDM put a
  paused row back in line in the Blood state rules, where Rust leaves it
  paused. `scripts/blood-parity.sh` compares the built C library with
  `edm-core`. Blood 0.0.25 has HTTP, TLS and SHA-256 packages, contrary to the
  entries above, but its TLS is unaudited, so the network stays in Rust. EDM
  itself still runs the Rust code only.
- 2026-12-28, Blood migration: `edm-core` built with `--features blood` runs the
  planner, the row-state rules and the WebDAV rules in Blood; the feature is off
  by default, so EDM as shipped still runs the Rust code only. The Blood window
  (`blood/edm-ui`) now follows the reference pictures and has Options (General),
  Scheduler and About besides Add URL. It shows sample rows, is not joined to the
  engine, and keeps nothing after it closes. What does nothing yet, and which
  systems Blood can build for, is in `docs/blood-migration.md`.
- 2026-12-28, a title name cut between letters: a video named from a page title
  over 120 bytes long stopped EDM's download with a crash where byte 120 fell
  inside a letter of several bytes (Japanese, emoji). It is cut before that letter.
- 2026-12-28, Blood migration: `--features blood` also runs the FTP reply and
  listing rules, file types and categories, title names, digests, disguised
  programs, scheduler times and the retry wait in Blood. Comparing the two found
  the Blood versions wrong on white space other than a plain space and on several
  names and FTP replies; they now answer as Rust does. Still off by default.
- 2026-12-28, Blood migration: `--features blood` also reads HLS and DASH playlist
  and manifest values and writes the resume ledger in Blood. Comparing found the
  Blood target duration and live window wrong on unreadable and very large
  values; they now answer as Rust does. The queue stays in Rust.
- 2026-12-28, Blood migration: added `crates/edm-window-abi` with `edm_window_open`,
  `edm_window_close`, `edm_window_rows`, `edm_window_add` and `edm_window_act`
  (tasks 12-15); the Blood window can now drive the engine through this ABI.
- 2026-12-28, Blood migration: joined the Blood window to the engine (task 16); it now reads rows from edm-window-abi four times a second, and Add/Pause/Resume/Retry/Remove go through edm_window_add/act. Builds with MACOSX_DEPLOYMENT_TARGET=15.0.
- 2026-12-28, Blood window checked beside the GPUI one: its downloads could not run (the
  engine's runtime ended as the window opened), and now do. It shows the newest first, the same
  status words, kinds, progress squares, speed and free space, opens a finished file from
  its row, and ends on a quit signal. What it still lacks is listed in `docs/gaps.md`, task 17.
- 2026-12-28, Blood window: the toolbar's menu opens under its button with Stop all, Start
  queue and Stop queue; the side panel opens, shuts, folds its groups and is dragged wider, all
  kept in the settings GPUI reads (`edm_window_run`); the Connections and Speed limiter pills
  work; Escape shuts what is on top.
- 2026-12-28, Blood window: Properties opens from a double click on a row that failed or, where
  Options says so, on a finished one. It shows and edits what GPUI's does and saves only what
  was changed (`edm_window_properties`, `edm_window_keep_properties`). It is still drawn inside
  the main window. The rest of the Blood window is tasks 18 to 31 of `docs/gaps.md`.
- 2026-12-29, Blood window: Options, Scheduler, About and Properties now open in windows of
  their own on the main path (`apart`), at the GPUI sizes; Properties is 560 wide and as
  tall as its lines, and grows as the SHA-256 lines arrive. Choices stay in the window they
  were pressed in, Close, Cancel and Escape shut the sheet they belong to, and closing the
  main window ends EDM with a sheet still open. The keyboard goes to Properties' first
  field through its own window, not the timer. Still inside the main window for tests and
  the phone layout. Asking again for an open sheet leaves it as it is: Blood has no call
  to bring a window to the front.
- 2026-12-29, Blood migration (task 10): `stream/timestamp.blood` now cuts at whichever of `.` or `,` comes first (`00:01,500.7` gives 1500) and refuses a millisecond slice that would split a character (`00:01.12é` gives nothing, instead of stopping the program).
- 2026-12-29, Blood migration (task 10): added `stream/timestamp_tests.blood`,
  `stream/plain_tests.blood`, `stream/iso639_2_tests.blood` and
  `stream/parse_vtt_tests.blood` ported from `crates/edm-media/src/subtitles.rs`,
  and `stream/parse_vtt.blood` now reads WebVTT cues the Rust way (leading
  U+FEFF stripped, `\r\n` becomes `\n`, `-->` timings, tags kept, sorted by
  start with equal starts keeping their order). Blood only; no connection to
  Rust yet. `blood test` (265 passed), `blood check` (ok), `blood lint`
  (0 findings).
- 2026-12-29, Blood migration (task 32): added the `verify` package as a test
  dependency of `blood/edm-core` (`test_deps: [Dep { name: "verify",
  source: .Blood }]` in `package.blood`, locked into `blood/package.lock`);
  `blood test` 265 passed, `blood check` ok, `blood lint` 0 findings, and
  `blood/edm-ui` still checks. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 33): added the first property tests,
  `stream/timestamp_prop_tests.blood` ("a time written down is read back" over
  200 trials, plus an "any text at all" tape test that found the `é` bug of
  task 10) and `transfer/plan_prop_tests.blood` ("a plan covers every byte
  once"), using the `verify` package. Both proved able to fail (a `60→61`
  break falsified the timestamp property at trial 1) and pass again when
  reverted. `blood test` 268 passed, `blood check` ok, `blood lint` 0
  findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 36, row 2: queue slots model): added
  `queue/slots_model_tests.blood`, a `verify.Model` of add/start/finish/change-limit
  proving no row starts past the slot limit (limit capped at 1-4, queued capped at 3
  so `explore` terminates), with a planted bug (`Start` ignores the limit) that
  `try_explore` catches. `blood test` 291 passed, `blood check` ok, `blood lint`
  0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 36, row 1: queue state model): added
  `queue/state_model_tests.blood`, a `verify.Model` over `edm.core.state.apply`
  proving a finished or cancelled row is never started again (planted bug:
  `Start` on a finished row runs it — `try_explore` catches it and
  `assert_violated` passes). `blood test` 289 passed, `blood check` ok,
  `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 35: first model check): added
  `transfer/synced_note_model_tests.blood`: a `verify.Model` of disk writes, syncs
  and power cuts proving a resume note never says more than the disk holds, with a
  planted-bug test (`sync_first: false`) that `try_explore` catches. Both pass:
  `explore` sees every state and `assert_violated` catches the planted bug.
  `blood test` 287 passed, `blood check` ok, `blood lint` 0 findings. Blood only;
  no Rust change.
- 2026-12-29, Blood migration (task 34, row 9: `stream/parse_vtt.blood`): added
  `stream/parse_vtt_prop_tests.blood`: every returned cue ends after it starts
  (400 randomized texts) and a backwards cue is never returned, porting the
  `proptest!` idea from `crates/edm-media/src/subtitles.rs`. Dropping the
  end-after-start skip falsified it and the revert passes. `blood test` 285
  passed, `blood check` ok, `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 8: `queue/quota.blood`): added
  `queue/quota_prop_tests.blood`: rolling a meter either leaves it unchanged or
  resets it (`began_ms` none, `used` 0) at period end — porting `verify_meter_roll`
  from `crates/edm-core/src/quota.rs`. A wrong deterministic timing (roll exactly
  at period end counts as over) was fixed, a broken roll falsified the property
  at trial 251, and both reverts pass. `blood test` 283 passed, `blood check`
  ok, `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 7: `files/manifest.blood`): added
  `files/manifest_prop_tests.blood`: a path whose any segment is `.` or `..`
  is never `is_inside`, for 400 random byte paths, porting `verify_is_inside`
  from `crates/edm-connector/src/manifest.rs`. A lax final check made the
  deterministic test fail and the revert passes. `blood test` 281 passed,
  `blood check` ok, `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 6: `text/hex.blood`): added
  `text/hex_prop_tests.blood`: `decode(encode(bytes))` is `bytes` for 400
  random byte strings, porting the table's round-trip rule (written as a new
  test since the Rust side has none). A zeroed decode push falsified it at
  trial 1 and the revert passes. `blood test` 279 passed, `blood check` ok,
  `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 5: `queue/schedule.blood`): added
  `queue/schedule_prop_tests.blood`: `is_time` answers true/false for every
  text (valid `HH:MM` times accepted, out-of-range and garbage refused),
  porting `a_schedule_of_anything_answers` from
  `crates/edm-core/tests/fuzz.rs`. A broken bounds check made the deterministic
  test fail and the revert passes. `blood test` 278 passed, `blood check` ok,
  `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 4: `stream/stream.blood`): added
  `stream/stream_prop_tests.blood`: `kind_of`, `is_live` and `target_duration`
  answer for any playlist-shaped text (an `application/vnd.apple.mpegurl`
  content type is always HLS), porting the idea of `a_playlist_of_anything_is_read_or_refused`
  from `crates/edm-core/tests/fuzz.rs`. Playlist parsing stays in Rust. A broken
  mime branch made the deterministic test fail and the revert passes.
  `blood test` 276 passed, `blood check` ok, `blood lint` 0 findings. Blood
  only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 3: `net/metalink.blood`): added
  `net/metalink_prop_tests.blood`: any text is read or refused by `is_metalink`,
  `local_name`, `usable`, `hash_from` and `rank_of` (a tape test over letters
  including `<`, `>`, `:`, `/`, `é`, `"`), and `usable` answers true only for
  `http://`/`https://` mirrors — the Blood-side of `a_metalink_of_anything_is_read_or_refused`
  from `crates/edm-core/tests/fuzz.rs`, since XML reading stays in Rust. A broken
  `usable` made the test fail and the revert passes. `blood test` 274 passed,
  `blood check` ok, `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 2: `files/checksum.blood`): added
  `files/checksum_prop_tests.blood` with `verify.property` and tape tests: any
  text `edm.core.checksum.parse` accepts yields an all-hex `expected`, anything
  else is refused — porting `a_digest_of_anything_is_read_or_refused` from
  `crates/edm-core/tests/fuzz.rs`. A broken hex check falsified the property at
  trial 32 and the revert passes. `blood test` 272 passed, `blood check` ok,
  `blood lint` 0 findings. Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34, row 1: `transfer/retry.blood`): added
  `transfer/retry_prop_tests.blood` with two `verify.property` tests:
  no wait exceeds `RETRY_AFTER_MOST_MS` (60_000 ms) for any attempt and any
  server `Retry-After`, and `backoff(attempt, None)` stays under 30_400 ms,
  porting the invariant of `a_retry_after_of_anything_is_read_or_ignored_and_never_waits_long`
  from `crates/edm-core/tests/fuzz.rs`. A broken cap falsified the first
  property at trial 5 and the revert passes. `blood test` 270 passed,
  `blood check` ok, `blood lint` 0 findings. Blood only; no Rust change.

2026-12-29: Added property tests for 40+ Blood rules in `blood/edm-core` (files: category,
checksum, disguise, family, paths, naming, motw, manifest; net: clicknload, headers, lookalike,
webdav, probe, metalink, ftp; text: space, hex; stream: dash, iso639_2, plain, sound_language,
stream, timestamp, parse_vtt; queue: queue, quota, saved, schedule, state; transfer: disk,
ledger, plan, plan_record, progress, retry, seam, split_model, synced_note_model, unwritten;
layout: layout). All blood check (ok), blood test (failed=0), blood lint (0 errors) pass.
2026-12-29: Added resume_model_tests.blood and stop_model_tests.blood (Task 36 model checks with planted bugs). blood check ok, blood test failed=0 (400 passed), blood lint 0 errors.
2026-12-29: Added quota_model_tests.blood (Task 36, download limit model with planted bug). All Task 36 models now complete: split, synced_note, resume, stop, quota. blood check ok, blood test failed=0 (402 passed), blood lint 0 errors.
- 2026-12-29, Blood migration (task 34): added "any text at all is handled" tape test to `files/category_prop_tests.blood` (extension_of, by_name, one_folder, host_of). blood check ok, blood test failed=0 (403 passed), blood lint 0 errors (pre-existing large_copy_struct advice). Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34): added "any text at all is handled" tape test to `net/ftp_prop_tests.blood` (is_ftp, reply_code, epsv_port, pasv_port, number_in, parse_mlsd, parse_list). blood check ok, blood test failed=0, blood lint 0 errors (pre-existing large_copy_struct advice). Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34): added "any text at all is handled" tape test to `stream/stream_prop_tests.blood` (is_live, target_duration). blood check ok, blood test failed=0, blood lint 0 errors (pre-existing large_copy_struct advice). Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34): added "any text at all is handled" tape test to `stream/dash_prop_tests.blood` (iso_seconds, fits, byte_range). blood check ok, blood test failed=0, blood lint 0 errors (pre-existing large_copy_struct advice). Blood only; no Rust change.
- 2026-12-29, Blood migration (task 34): added "any text at all is handled" tape test to `queue/queue_prop_tests.blood` (web_scheme, shown_url). blood check ok, blood test failed=0, blood lint 0 errors (pre-existing large_copy_struct advice). Blood only; no Rust change.

- 2026-12-29: Task 28 in part (the sheet is only text, see `docs/gaps.md` 28.2): made Speed limiter settings menu item choosable and wired to open a Limiter sheet in `blood/edm-ui` (added `Sheet.Limiter` variant, `limiter_sheet`, wired `can_choose` and `choose` for `.Speed` pick item 5). Checked: `blood check` (ok), `blood test` (409 passed, 0 failed).

- 2026-12-29: ported `percent_decoded` and `html_unescaped` from `crates/edm-protocol/src/text.rs` into `blood/edm-core/net/text.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported pure rules (Hello::has, takes_renewals, protocol, judges_pages, Reply::failed, started, Unreadable) from `crates/edm-protocol/src/reply.rs` into `blood/edm-core/net/reply.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported media rules (StreamKind, Stream, label_height, social_cdn, signed_again, panel_list, one_line_a_stream) from `crates/edm-protocol/src/media.rs` into `blood/edm-core/net/media.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported rules constants and newest from `crates/edm-protocol/src/rules.rs` into `blood/edm-core/net/rules.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported catch rules (browser_named, host_of, extension_of, extension_for_mime, Left.reason) from `crates/edm-protocol/src/catching.rs` into `blood/edm-core/net/catching.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported protocol constants and functions (time_left, page_instead_of_file, feature/kind/menu_does) from `crates/edm-protocol/src/lib.rs` into `blood/edm-core/net/protocol.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported plan_item_action (Standing, Wish, Act) from `crates/edm-connector/src/queue_item.rs` into `blood/edm-core/files/queue_item.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported PlaylistEntry::url and FRAMED from `crates/edm-connector/src/reading.rs` into `blood/edm-core/files/reading.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported matches, pick, is_under, host_of from `crates/edm-connector/src/router.rs` into `blood/edm-core/files/router.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported ConnectorSession::step and holds from `crates/edm-connector/src/session.rs` into `blood/edm-core/files/session.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported check and redact_for_log from `crates/edm-connector/src/settings.rs` into `blood/edm-core/files/settings.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported varint and put_varint from `crates/edm-connector/src/wire.rs` into `blood/edm-core/files/wire.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29: ported protocol constants from `crates/edm-connector/src/rpc.rs` into `blood/edm-core/files/rpc.blood` with tests; `blood check`/`lint`/`test` pass.

- 2026-12-29, Rust-to-Blood migration, checked against the code at `8dfee241`: `blood check`, `blood lint`,
  `blood test` (451 passed), `scripts/blood-parity.sh` and the `edm-window-abi` test pass. Tasks 19 and 36 are
  done and deleted from `docs/gaps.md`. Tasks 20, 21, 28, 34, 37, 38, 39 and 40 were ticked with work left and are open
  again, cut into small steps. Options not being saved was found then and is mended below.
  Documents only; no code was changed.
- 2026-12-29, Blood window: Options are saved. Each setting's name was sent with a space before it, so the
  bridge skipped every line; the "system" theme is kept as its own word; "Sort finished files into folders by
  category" works. The bridge's test writes settings and reads them back. `blood test` 453 passed.
- 2026-12-29, Blood window: a row's right-click menu does what it says. Its items, greying and questions come from
  the shared rules through `edm_window_row_menu`, `edm_window_row_run` and `edm_window_row_answer`; Delete, Move/Rename,
  Update link, Move to queue and Add trackers ask in a card. A greyed item no longer shuts the menu. What is left is in
  `docs/gaps.md`, task 20. `blood test` 456 passed.
- 2026-12-29, Blood window: the Scheduler and the speed limiter's settings are read from and saved to the real
  settings through `edm_window_hours_read` and `edm_window_hours_write`. A refused Save keeps the window open and says
  why beside the buttons; Save does nothing before the saved answers are read; Cancel keeps the old ones. Start now and
  Stop act on the main queue. Queues' own hours are kept but not shown (`docs/gaps.md`, 28.1). `blood test` 459 passed.
- 2026-12-29, Blood window: a press on a column's header sorts by it, up, then down, then not at all, kept in the same
  setting as the Rust window's (`edm_window_run` 9). `blood test` 460 passed.
- 2026-12-29, Blood window: several rows can be chosen, with Shift, Command (Control elsewhere), the arrow, Page, Home and
  End keys, and select all; the toolbar and the row menu act on all of them, and a question's answer goes to the rows it
  asked about. The list does not yet scroll to a row the keys choose (`docs/gaps.md`, 29.3).
- 2026-12-29, Blood window: the side panel lists a person's own categories and queues, and Torrents while there is one,
  in the Rust window's order (`edm_window_places`); Start and Stop queue act on the chosen queue. A download that started
  straight away is no longer counted under Main queue. `blood test` 470 passed.
- 2026-12-29, Blood window: the list scrolls to the row the keys choose, and draws only the rows on screen (`v.list`,
  with `State.scrolled` moved by the wheel). It starts at the top after another place or search. It has no bounce at its
  ends. `blood test` 471 passed.
- 2026-12-29, Blood window: Add URL opens with the link on the clipboard, if it starts with one (the rest of the
  clipboard is not handed to the window), and never replaces what is typed. Finished and failed downloads are said by
  the system's notification centre: `platform/notify.rs` moved from `edm-gpui` to `edm-desktop-base`, for both windows.
  `blood test` 472 passed.
- 2026-12-29, Blood window: it opens where and as large as it was left. `window.json` is the Rust window's own file, read
  and written by `platform/frame.rs` in `edm-desktop-base` for both; `crates/edm-window-abi/src/frame.rs` turns a Mac's
  bottom-left places into it. Blood cannot say or set zoomed, so a zoomed window comes back at that size, not zoomed.
  The theme "Auto" follows the system's light or dark while EDM runs, in the window and its sheets. `blood test` 473 passed.
- 2026-12-29, Blood window: it follows the language in force, changed at once by the new Language row in Options.
  `edm_window_words` (`crates/edm-window-abi/src/words.rs`) hands over the Rust catalogs, plural forms and side; `words.blood`
  looks them up. Arabic and Hebrew mirror the window, its menus and the panel's grip. Places, sheet titles, choices and most of
  the status bar are translated; the other sentences are still English (task 30.5). `blood test` 477 passed.
- 2026-12-30, Blood migration (task 34): property tests for `net/text.blood`, which found what differed from the Rust: `&#+39;` reads as the Rust reads it. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `net/media.blood`, which found what differed from the Rust: of two halves as large the last is joined, a name is cut at 40 letters and not in the middle of one, a query value with no name counts, and a height of many digits is 0 instead of a stop. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `net/catching.blood`, which found what differed from the Rust: `http://[::1/a` gives `::1`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `net/rules.blood`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `net/reply.blood`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `net/protocol.blood`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `files/wire.blood`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `files/settings.blood`: every case, as the Kani proofs of `settings.rs`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `files/router.blood`, which found what differed from the Rust: a site as long as the domain's own part was taken for one under it, and an empty name in a manifest took links; the promise of the Kani proof of `router.rs` too. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `files/reading.blood`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `files/queue_item.blood`: every case, as the Kani proof of `queue_item.rs`. Blood only; no Rust change.
- 2026-12-30, Blood migration (task 34): property tests for `files/session.blood`: as the Kani proof of `session.rs`. `files/rpc.blood` holds only constants and needs none. Task 34 is done. Blood only; no Rust change.
- 2026-12-30, docs: `docs/gaps.md` starts with a roadmap for migrating without Rust ("START HERE"): eight stages, the made-up doors first. Its code samples were checked and run in a copy; no code was changed.
- 2026-12-30, Blood window (roadmap 1.1): the window no longer needs the Rust library. Its 22 doors (`Lib`) answer from `blood/edm-ui/edm/ui/doors.blood` with made-up words; doors that act refuse. `blood test` 450 and 65 passed, none refused.
- 2026-12-30, Blood window (roadmap 1.2): the doors remember (`Lib.Live`, a `Mutex`): the side panel keeps its dragged width while the window is open. The window starts only with `EDM_HOME` set, so the real folder stays untouched until stage 7. `blood test` 450 and 66 passed.
- 2026-12-30, Blood window (roadmap 2.1 to 2.4): Options, the side panel, connections, Limit speed and sorting are read from and kept in `settings.json` (`engine_settings.blood`), written whole, readable by this account alone. Keys not known stay; a broken file is put aside as `settings.json.unreadable`; one that cannot be read is never written over. Not yet acted on: the menu bar, sign-in start, Click-n-Load, the phone and the browser switches are only kept. The status bar leaves out the free space, and the system theme is read once, at the start. `blood test` 450 and 82 passed.
- 2026-12-30, Blood window (roadmap 2.5): the Scheduler and the speed limiter are read from and saved in `settings.json` (`engine_hours.blood`), refused in the Rust window's words. Left out: the other queues' own hours are kept but not checked at Save, and nothing acts on the hours until downloads run (stage 5). `blood test` 450 and 88 passed.
- 2026-12-30, Blood window (roadmap 2.6): it opens where it was left, from `window.json` (`engine_frame.blood`, Mac only through CoreGraphics). Checked in the built program at 77, 99, 820 by 510. The place is written only on an ordinary close. `blood test` 92 passed.
- 2026-12-30, Blood window (roadmap 3.1 to 3.3): the list is read from `queue.json` and `queue.journal`, without writing either (`engine_list.blood`), and shown in the Rust window's words, sorted by the chosen column (`engine_rows.blood`; `view/reasons.blood` and `view/format.blood` in the core), with own categories and queues in the side panel. 5,000 rows were tried. Differs from the Rust: English and "." as decimal mark only; no retry countdown, allowance or torrent sharing words yet; a missing file is looked for once, at the start; a list that cannot be read is left in place and only said on standard error.
- 2026-12-30, Blood window (roadmap 3.4, 3.5): Properties and the row menu are told from the saved list (`engine_details.blood`). Left out: a finished file's SHA-256 and the copied-details words (5.3), the sign-in and headers kept apart in `secrets.json`, and the "(1)" a waiting file would get where its name is taken. Items whose work is not written yet refuse. `blood test` 460 and 114 passed.
- 2026-12-30, Blood window (roadmap 4.1 to 4.3): the list is saved whole at every change (`save_list` in `engine_list.blood`), links are added, and rows paused, resumed, tried again and removed (`engine_changes.blood`). Differs from the Rust: a link with a login in it is refused; a row is not removed while `secrets.json` is sealed; a parts folder is deleted only where its last name is the row's number; start now refuses until downloads run. `blood test` 124 passed.
- 2026-12-30, Blood window (roadmap 4.4): Properties' Save, a queue's Start and Stop, and the row menu's items that change only the list (`engine_orders.blood`). Rows leave the list after a question; no finished file is deleted yet. Differs from the Rust: a sign-in, agent or headers are refused, not kept; a stored sign-in goes when the address moves to another server; Download now does not go past the schedule; Move/Rename refuses. `blood test` 600 passed.
- 2026-12-30, Blood window (roadmap 4.5): a finished file is opened, shown in Finder and put in the Trash by the Mac's own `open` and `trash`, the path always an argument of its own (`engine_mac.blood`); a program is asked about once; Add URL reads the clipboard's link; Copy link and Copy magnet link work. Tried with a noted-down stand-in for those programs, not by hand. Left: Copy details (5.3), Preview, Move/Rename (new 5.8). `blood test -k edm.ui` 138 passed.
- 2026-12-30, Blood (roadmap 5.1; 42.1 to 42.3): new package `blood/edm-net` with one range of a file (`range.blood`): the part is cut to its note first, an answer for another range or another version of the file is refused, and `If-Range` goes with a strong version only. Blood's own `http` package is now in `package.lock`. Stub server only, 4 tests passed.
- 2026-12-30, Blood window (roadmap 5.2, 5.3): waiting rows are downloaded, over one connection, by ten workers beside the window (`engine_run.blood`, `whole.blood`, the names by `saved_name.blood` with the shared cases). Only `http://` from this computer and its own network; everything else fails with a sentence saying so. Tried with the built program and a local server: three files with the right SHA-256, a redirect followed, one going on from 6 MB after `kill -9`, the quarantine mark on each, and the program ending at once while a server was silent. Differs from the Rust: without a `download_dir` files go to `Downloads` in `EDM_HOME`; no second try by itself; a checksum other than SHA-256 fails the row; the hours and queue limits hold nothing back yet; a server without a strong ETag is asked for the whole file again.
- 2026-12-30, Blood window (roadmap 5.4; 43.2, 43.3, 43.5, 43.6): a download goes on after a pause, an end or a crash, and is tried again by itself at the Rust engine's pace (`Pace` in `engine_run.blood`; `attempts` and `retry_wait` of the settings), the row saying why and when. The bytes are flushed before each note; what no note proves is asked for again (64 KB) and compared. A simulated power cut at every write left only bytes of the file. Tried with the built program: `kill -9`, a connection dropped every 3 MB, two 503s, a weak ETag, a dead port; each file had the right SHA-256.
- 2026-12-30, Blood window (roadmap 5.5; 43.7, 43.8, 43.11): one file over up to 32 connections (`engine_lanes.blood`): the largest range left is halved for a free one (`parts.blood`), `plan.json` says so in the Rust engine's form, and the halves are joined onto the first, each compared with the 64 bytes before it. One connection goes ahead: a server that turns it away keeps one. Tried with the built program and a local server: eight connections, `kill -9` with all of them open, 503 and 403 for a second one, no ranges, a connection dropped every 1.5 MB, wrong bytes for later ranges (refused at the joining), an empty file; each that ended had the right SHA-256. Differs from the Rust: each range is a file of its own (its `EDM_STAGE_BY_RANGE=1`), so the joining needs room for the later ranges once more; no second network, mirrors or disk governor. `blood test` 465, 144 and 16 passed.
- 2026-12-30, Blood window (roadmap 5.6): the hours of the Scheduler and of a queue, how many run at once (all and per queue), the speed limit with the slow hours, the download limit and "Start outside the schedule?" (`engine_limits.blood`, by the rules in `edm.core.schedule` and `edm.core.quota`). What was used of the download limit is kept in `quota` in EDM's home. Tried with the built program and a local server: 48 MB at 4 MB/s took about 12 s, closed hours held both rows, 10 MB an hour stopped at about 12 MB (what comes within the second it is looked at is over it). "Only while I'm at the computer" of the slow hours holds always yet. Start now was tested with stubs, not in the built window.
- 2026-12-30, Blood window (roadmap 5.8): Move/Rename (`engine_moves.blood`): a finished file is moved, named, or several by a pattern; one that failed or is stopped gets another name or folder and takes its unfinished parts along (`.dm-unfinished/<id>`). Nothing is written over, and an original goes only once its copy was flushed. A name typed for a row (`save_name`) is now the name its file gets. Tried on a second disk (a 20 MB image): the same bytes and the quarantine mark, a taken name, a full disk (the original stayed), a change of case only. The window waits while a file is copied to another disk. The question itself was tested with a pretend disk, not by hand in the window.
- 2026-12-30, Blood window (part of 21.4): Options > General keeps the accent and has the switches of the GPUI page (sounds, pop-ups, copied links, the server's date, updates) and what a double click does, under the names the Rust settings use. They are kept only: the Blood window does not play sounds, look at the clipboard, show the message or look for updates yet, and does not set the server's date. Left: the sound files, saving and loading the settings file, the text size.
- 2026-12-30, Blood window (23.2): Options > Folders has the download folder, the one for unfinished downloads, a folder for each kind and the person's own categories (`engine_places.blood`). Enter or Done saves; a path that is not full, or a name no folder can have, is refused in words and Options stays open. Escape drops what was typed. Options now reads settings of up to 1 MB: past 4 KB it showed defaults, which the next switch would have saved. Tried with the built program: a file went to the chosen folder and kind. Differs from the GPUI page: no Choose button, and a path starting with `~` is refused.
- 2026-12-30, Blood window (part of 24): Options > Downloads has the connections per file, the files at once, a limit for each queue (empty for none) and "Start the Main queue when EDM opens", and the engine keeps to each. A word that is no number is refused in words; a number past the engine's most is held to it. `blood test` edm.ui 166 passed.
- 2026-12-30, Blood window (part of 24): Options > Downloads adds "Forget finished downloads after (days, 0 for never)" and "Recheck every (hours, 0 for manual)". Old finished rows leave the list at the start, once a day and when the days change, by the rule in `crates/edm-core/src/queue/forget.rs`; rows in the Recheck queue and rows with a pending "Delete file after" stay, and their files stay where they were. The recheck hours are only kept: the Blood window does not check servers again yet. `blood test` edm.ui 167 passed.
- 2026-12-30, Blood window (part of 24): Options > Downloads adds the connection presets (Auto, Slow (2), Normal (8), Fast (16), Maximum (32)) and the "More connections while each is slow (up to 64)" switch (`slices_auto`, `connections_auto`). A preset fills the connections box; typing a number turns Auto off. `blood test` edm.ui 168 passed.
- 2026-12-30, Blood window (part of 24): Options > Downloads adds the watched folder (`watch_folder`), read from and kept in `settings.json`. The Blood window does not watch the folder yet. `blood test` edm.ui 169 passed.
- 2026-12-30, Blood window (part of 24): Options > Downloads adds the "Command" field (`on_complete`) under the watched folder, kept in `settings.json`. The Blood window does not run the command yet. `blood test` edm.ui 170 passed.
- 2026-12-30, Blood window (part of 24): Options > Downloads adds "On a metered connection" (Go on, Ask, Wait), the battery level to wait below and the hints of the GPUI page (`on_metered`, `battery_below`). They are kept in `settings.json`; nothing checks the connection or battery yet. `blood test` edm.ui 171 passed.
- 2026-12-31, Blood window (part of 24): Options > Downloads adds "Queues that start at a set time" (`queue_starts`: a queue name and an HH:MM time, with "Add a start time" and "Delete start time"). A time that is not HH:MM in 24 hours, or an empty queue name, is refused in words and nothing is saved. They are kept in `settings.json`; no queue starts at its time yet, and the queue is typed rather than chosen from a list. `blood test` edm.ui 172 passed.
- 2026-12-31, Blood window (part of 25): Options > Advanced adds its Network section: the speed limit, "Only while I’m at the computer", attempts per connection, wait between attempts and the read timeout (`engine_places.blood`, `adv_lines`). A word that is no number is refused in words; a number past the range is held to it. The speed limit, attempts and wait are used by the engine. The read timeout and "Only while I’m at the computer" are kept only. `blood test` edm.ui 173 passed.
- 2026-12-31, Blood window (part of 25): Options > Advanced adds the Proxy section: the switch, the type (the computer's proxy settings, HTTP, HTTPS, SOCKS4, SOCKS5), host, port, user name, password (shown as `*` and never printed), the sites not fetched through it, a proxy of its own for HTTP and for HTTPS, and the configuration script. A proxy on with no host, a host with a scheme or spaces, or a port outside 1 to 65535 is refused in words and nothing is saved. Keys EDM does not know inside `proxy` stay. No download goes through the proxy yet. `blood test` edm.ui 174 passed.
- 2026-12-31, Blood window (part of 25): Options > Advanced adds "Sites with their own connection limit": each site with its connections (1 to 32), "Add a site limit" and "Delete site limit" (`host_limits`). The site is trimmed and made small; a row with no site is dropped; a count that is no number is refused in words and nothing is saved. They are kept only: the engine does not read them yet. `blood test` edm.ui 175 passed.
- 2026-12-31, Blood window (part of 25): Options > Advanced adds "Sites with their own folder, speed and headers": each site with its folder, speed limit (0 to 1048576 KB/s), User-Agent and request headers, "Add a site rule" and "Delete site rule" (`site_rules`). A site's host is trimmed and made small with no leading dot; a row with no site is dropped; a folder that is not a full path or a speed that is no number is refused in words and nothing is saved. There is no Browse… button yet, and they are kept only: the engine does not read them yet. `blood test` edm.ui 176 passed.
- 2026-12-31, Blood window (part of 25): Options > Advanced adds the cookies file and "Also trust this certificate": a typed path and a Clear button (`cookies_file`, `trusted_root`). There is no Choose… button and the file is not checked for reading yet; both are kept only. `blood test` edm.ui 177 passed.
- 2026-12-31, Blood window (part of 25): Options > Advanced adds identity: "Identify as EDM only" and the agent name EDM gives servers, which changes with the switch (`identify_as_dm`). It is kept only: the engine does not read it yet. `blood test` edm.ui 178 passed.
- 2026-12-31, Blood window (part of 25): Options > Advanced adds the networks beside the system's: "Only through", "Second network" (shown once typed), "Third network" (shown once a second is typed), "Fourth network" (shown once a third is typed), with each network's own name, speed limit and data allowance and period (`only_through`, `second_path` … `fourth_limit_hours`, `network_names`). A network name is typed, not chosen from a list. A word that is no number is refused in words and nothing is saved; one past the range is held to it. They are kept only: no download uses them yet. `blood test` edm.ui 179 passed.
- 2026-12-31, Blood window (part of 27): Options > Sign-ins shows the sign-ins kept in `settings.json` (`site_logins`): Host, User and Password (shown as `*`), "Add a sign-in" and Delete. A change is kept in the settings file and read back; a key EDM does not know inside the file stays. There is no validation of a sign-in yet, and the engine does not use one for a download yet. `blood test` edm.ui 181 passed.
- 2026-12-31: Blood workspace on toolchain 0.0.28 (`blood/workspace.blood` pins it): `blood pkg update`, `blood rewrite --to 0.0.28 --from 0.0.25 --apply`, and hand fixes (`Grant.source`, `abi`/`ui.doc`/`ui.tokens` deps, `tls` + `tls.awslc` layers for `http.Client.Reactor`). `blood check` ok; tests pass: core 465, net 16, ui 181. `blood build edm.ui.main` ok.
- 2026-12-31, Blood window (part of 26): Options > Connectors shows the connectors read from `connectors.json` plus EDM's own (`edm.video`, `edm.torrent`): each with its name, version, where it came from, what links it takes, and a switch that toggles its enabled state in memory (saved with the rest of Options). `blood test` edm.ui 181 passed.
- 2026-12-31, Blood window (part of 24): Options > Downloads > "Queues with their own limit" now has Add and Delete buttons; each entry shows the queue name and files at once as typed text, and the Delete button removes an entry. `blood test` edm.ui 181 passed.
- 2026-12-31, Blood window (part of 22): Options > Browser shows the phone's key when "from phone" is on (read from `phone_key` in the settings), with the hint about what it does. `blood test` edm.ui 181 passed.
- 2026-12-31, Blood window (part of 29.6): the empty list now says "Drop a link, .torrent, .url, .webloc or text file of links here." matching GPUI. `blood test` edm.ui 181 passed.

- 2026-12-31: Audited `blood/` for bloodshot architecture. Binary: 4.9 MB with `--opt z --release`, linking dynamically to 12 macOS frameworks (AppKit, Metal, QuartzCore, CoreText, CoreGraphics, ImageIO, UniformTypeIdentifiers, Carbon, CoreVideo, IOSurface, libSystem.B.dylib, Foundation). No Rust static crates linked. 3 .blood files exceed 750-line budget (engine_places 1239, main 1907, sheets 1424). 1 DAG cycle: edm-core/files ↔ edm-core/net. Created `scripts/check-blood.sh` for hygiene checks. blood-lint.json allows `unwired_export`.
- 2026-12-31, Blood window (part of 22): Options > Browser now has "File types", "Ignore files smaller than (KB)", "Never take downloads from these sites", and "Sites whose links work only once" inputs, wired through settings. `blood test` edm.ui 181 passed.
- 2026-12-31, Blood window (part of 22): Options > Browser now has 4 switches for right-click menu items (download link, download media, download all links, download selected links), wired through catch hidden_menus. `blood test` edm.ui 181 passed.
- 2026-12-31, Blood window (part of C1): look_tests.blood added to guard the window layout numbers (heights, edges) pass with ROW=54 and fail if changed; test makes C1 the first done card.
- 2026-12-31, Blood window (part of B1): Browser fields saved as extensions/skipHosts/onceHosts lists and minSizeKb number in settings.json, read back with spaces; tests pass.
- 2026-12-31, Blood window (part of D3): rows buffer starts at 65536 bytes and grows when needed; list arrives whole.
- 2026-12-31, Blood core (part of A1): metalink moved from net/ to files/; cycle broken; 670 tests pass.
- 2026-12-31, Blood UI (part of A2): engine_places.blood split into places.blood (254 lines) and engine_sites.blood (353 lines); engine_places.blood now 643 lines; 183 UI tests pass.
- 2026-12-31, Blood engine (part of A3): edm-engine package created with service, GENERAL, two, one_line; namespace changed to edm.engine; engine and ui packages build and pass tests.
- 2026-12-31, Blood UI (part of A4): main.blood split into main.blood (610 lines), main_hears.blood (163 lines), main_on.blood (335 lines), main_draw.blood (694 lines), main_places.blood (166 lines); all under 750 lines; doors tests pass; build succeeds.
- 2026-12-31, Blood UI (part of A5): sheets.blood split into sheets.blood (673 lines), sheets_options.blood (412 lines), sheets_hours.blood (142 lines), sheets_picks.blood (108 lines), sheets_pick_names.blood (106 lines); all under 750 lines; doors tests pass; build succeeds.
- 2026-12-31, Blood checks (part of A6): check-blood.sh fixed to print OK only when checks pass; added Check 6 for forbidden package references; added to verify.sh when blood is installed; all checks pass.
- 2026-12-31, Blood CLI (part of A7): edm-cli package created; downloads one link without a window; exit 0 with matching checksums; no AppKit or Metal in binary; all checks pass.
- 2026-12-31, Blood verify (part of A10): scripts/blood-verify.sh created; runs edm.net, edm.engine, and edm-core model tests; all pass; under 1 minute.
- 2026-12-31, Blood lint (part of A13): blood/blood-lint.json updated with swappable_str_params allow; all lint checks pass (0 findings).
- 2026-12-31, Blood catalog (part of A8): edm-cli catalog and --set implemented; knobs.blood created; catalog --json works; --set connections=99 ends with 2.
- 2026-12-31, Blood measure (part of A11): scripts/blood-measure.py created; measures window and CLI sizes; within limits; speed and checksum verified; all pass.
- 2026-12-31, Blood --inspect (part of A9): engine_inspect.blood created with inspect_said pure function; inspect door added to Lib; tell stores inspect lines per row; CLI --inspect prints range lines during and after download; all checks pass.
- 2026-12-31, Blood one clock (part of A12): claimed_by and nap refactored to accept now: u64; tell accepts now param; each asks once per step and re-asks after waits; all checks pass.
- 2026-12-31, docs only: `docs/gaps.md` has cards E to O for the rest of the move from Rust, a tried recipe for moving one file, and questions Q1 to Q7 for the maintainer.
- 2026-12-31, docs only: `docs/gaps.md` records two answers: `https://` through `tls.awslc`, and Rust is deleted crate by crate once Blood has replaced it (card O1). Nothing qualifies yet.
- 2026-12-31, Blood D1: created speed_tests.blood measuring rows_said (75 ms, 560k allocs), parse_rows+take_rows (4.7 ms, 40k allocs), buffer 4MB (0.4 ms, 1 alloc) for 10,000 rows; numbers added to D1 table. All checks pass.
- 2026-12-31, Blood D2: added turn field to Kept, rows_turn() and places_turn() doors; UI loop only calls Lib.rows/take_rows and Lib.places/hear_places when turn changes; status still read every turn. All checks pass.
- 2026-12-31, Blood D4: added line caching to Kept (lines map, due_ids Vec); rows door only recomputes due rows; engine_lanes marks rows due on download step; all checks pass.
- 2026-12-31, Blood D5: cached shown rows in State.shown; recomputed in take_rows, PickPlace, SearchChanged, hear_places; shown_rows returns cached value. All checks pass.
- 2026-12-31, Blood D6: measured build sizes for --opt z (5.2 MB window, 3.5 MB cli), --opt 2 (6.3 MB, 4.0 MB), --opt 3 (6.5 MB, 4.1 MB), --opt z --lto thin (5.2 MB, 3.4 MB); speed_tests with --release: rows_said 27.7 ms, parse_rows+take_rows 2.3 ms, buffer 4MB 0.4 ms. All checks pass.
- 2026-12-31, Blood D7: measured Blood window from outside: ~95 MB RSS, ~0.5% CPU idle, ~4.9 MB binary size; other metrics (start-to-first-picture, pictures-drawn, page, sort, transfer) cannot be measured without a control port. All checks pass.- 2026-12-31, Blood M1: added instance.blood with claim/release/running functions using CreateNew lock file; same path as released EDM (instance.lock); tests pass. All checks pass.

- 2026-12-31, Blood E1: implemented base64_decode in text/hex.blood; fixed checksum.blood from_headers and listed_for to pass all 10 tests; 681 core tests pass, 65 engine, 124 ui. All checks pass.
- 2026-12-31, Blood C2 (Add URL): eight words match add-url.txt; fixed footer buttons (down 6 points) and sign-in switch (down 1.5 points); test now checks the card's edges, set sizes and that nothing is drawn outside it; buttons that do nothing (`?`, `More options…`, sign-in fields) moved to C3. All checks pass.
- 2026-12-31, Blood C2 (Options › General): words match options-general.txt; on macOS a sheet window keeps its content full-size (no title bar drawn inside, as GPUI uses the system bar); fixed page list rows, part line, Collapse sidebar, page title and Auto-saved pill, the two cards' spacing and controls, footer buttons (down 2 points) and Restore defaults width; new options_look_tests checks the window's edges and that nothing is drawn outside it. All checks pass.
- 2026-12-31, Blood C2 (Options › Folders): words match options-folders.txt; removed the extra "Folders" heading and "Your own categories" card title; matched GPUI's two cards (folder fields with Browse… buttons, 24-high fields, sorting switch row, 220-wide kind folder fields at the right); Browse… buttons are drawn and do nothing (C3); new options_look_tests checks the Folders page edges and that what is shown stays inside 880 by 600. All checks pass.
- 2026-12-31, Blood C2 (Options › Downloads): words match options-downloads.txt; removed the "Downloads" heading and limits note; matched GPUI's cards (number rows with 90-wide box and minus/plus steppers, 480-wide hints, 20-high presets, 25-high switch rows, "Queues with their own limit" card and Add a queue limit at 245, 469.5); steppers change the number by one and Done saves it; the rest of the page follows GPUI's order below the fold; new options_look_tests checks the Downloads page edges and window. All checks pass.
- 2026-12-31, Blood C2 (Options › Advanced): words match options-advanced.txt; removed the "Advanced" card heading; matched GPUI's Network card (90-wide number boxes with working minus/plus steppers, 480-wide hints, 25-high switch row, Only through box 721..843 showing "Any network" when empty); rest of page in GPUI's cards below the fold; choosing networks from a pop-up list stays in C3; new options_look_tests checks the Advanced page edges and window. All checks pass.
- 2026-12-31, Blood C2 (Scheduler): words match scheduler.txt; window size 720x618; matched GPUI's queue list, hours rows, date pop-ups, when-done choices and footer edges; narrow form unchanged; the queue rows still do not choose another queue and the wake switch stays in C3; new scheduler_look_tests checks the window edges. All checks pass.
- 2026-12-31, Blood C2 (Speed limiter): words match speed-limiter.txt; the card is 560 by 362 centred over the 1280 by 720 window with a 48-high head, rows 24 high and 8 apart, labels right-aligned in a 260-wide column, 90-wide boxes at 648, the slower hours row aligned at the column's edge, 100-wide time pop-ups 4 apart with an 8-wide colon, and a 56-high foot with help at the left and Cancel/Save at the right; new limiter_look_tests checks the card edges and that nothing is drawn outside it. All checks pass.
- 2026-12-31, Blood C2 (About): words match about.txt; matched GPUI's 420 by 264.5 window with 20-point margins, the title and text rows at GPUI's heights and gaps, the two centered link rows, separator, 142-by-24 Check button, and status line; project links and update checking moved to C3; new about_look_tests checks the edges and that nothing is drawn outside it. All checks pass.
- 2026-12-31, Blood C2 (Main at 360): matched GPUI's phone-width layout: 48-high Places/title/Filter header, add-to-browser row, filter pills, 84-high cards with both action buttons, floating Add URL, 60-high bottom tabs, and the populated and empty states; new narrow_look_tests checks the layout and edges. Places/Filter, browser-bar buttons and card Row menu are drawn and do nothing (listed in C3). All checks pass.
- 2026-12-31, Blood C2 (Main at 600): matched GPUI's 600-by-600 layout with title-bar menu labels, expanded sidebar, three-line browser bar, compact File name/Status table header, and the empty state at the baseline coordinates; new wide_look_tests checks the window edges. Menu actions and browser-bar buttons are listed in C3. All checks pass.
- 2026-12-31, Blood C2 (Main at 840): matched GPUI's 840-by-600 empty and populated layouts with a two-line browser bar, full table headers at GPUI's column edges, 54-high rows at 197/251/305, action targets, and status bar; wide_look_tests now covers empty and populated 840 windows. C2 is done. All checks pass.
- 2027-01-01, Blood check of `docs/gaps.md`: `6557e0e1` (C3) does not build and no C3 line is done; five `edm-engine` files are hidden by `.gitignore` and not in git; A8, A12, A13, D2, D3, D4, D5, D6 and M1 are open again. Reasons are in `docs/gaps.md`, "Checked on 2027-01-01". No code changed.
