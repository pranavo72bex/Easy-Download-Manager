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

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5fe0fe5e4dd7966acad6a974df14d84ec14f53a65bf2d16e6d14397366a43fdc -->

## Changes since 2026-12-15

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:fdd172687bf42d5e3a690774843d013a5f0c823a5ed1b2dd8bedcf7f05d1752e -->

- The Blood queue reads both saved list formats through the shared decoder and rejects ambiguous wrappers. Saving a queue leaves directories named `queue.journal` untouched.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:8d01bd7068c3aa04f4e34de61348c3d5cfda0c7915b5874422d0124e61a9df74 -->

- The Blood downloader rejects malformed saved range plans with extra values in a range or an invalid validator field.
- 2027-01-02: Blood can move a legacy data folder into place. The helper leaves an existing destination alone and falls back to the legacy path if the rename fails. Startup will keep requiring an explicit data folder until Phase 7.3’s backup and shared lock are in place.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:0185dc18c5bc849a89e9e32c28f57f8bf5cf1f0ee0be2691f0348242df7fe513 -->

- Blood restores download-limit usage from saved values separated by tabs, newlines or Unicode whitespace, as the Rust reader does. Invalid usage values leave the existing meter unchanged.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:8bd97c6e003f6ce9fac62941fd9253a980ad9f96beb619c16e7cd1af195969c6 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d4e17521b2abe7135b922b42c38214180467627b638d6a1cf7e00044fbd78a66 -->

- Blood's queue reader accepts an empty URL string, as Rust does, while retaining support for the partial rows already read by Blood.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:2118db07b15a7529f9ebe31d9da478e8db044054c7ea9cd1e0d6e056dd9cda4c -->

- Blood's queue journal reader rejects malformed headers and stops at entries with multiple variant keys, as the Rust reader does. Earlier valid entries remain applied.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:7545a581865483ab2bd2a496bbe98ff1c42003cba4706b19e5e3ce7a3d9dcf57 -->

- Blood's saved-file format reader follows Rust when it recognizes ASCII whitespace and reads format numbers: invalid JSON, duplicate format fields and non-integer numbers return format 0. Escaped JSON keys are read correctly.

<!-- /coderabbit-ai-generated:v1 -->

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
- 2026-12-31, issue 416 (the maintainer: "implement the feaure request for desktop"): a small
  progress window, asked for in spite of the removal of 2026-12-16 and off at first. Options ›
  General › "Show progress when a download starts" (`general.compact_progress`, a new key, so an
  old file's `show_progress` does not turn it on); one window for all downloads, resizable, never
  on a phone (`edm-gpui/src/dialogs/compact.rs`, `window/list/compact.rs`). Not in it: keeping it
  over other programs' windows, and the picture's diagram of connections. After its review: a
  failed download retried opens it again, it stays open between two downloads in line, and its
  graph keeps speeds by age. Options, any setting: one changed and changed back while Options is
  open is put back in force (`Options::apply_now` tells a change from what it last applied).
- 2027-01-01, issue 416's second list (the maintainer: "implement these suggestion in this
  update"). With the small progress window on, a browser's download no longer raises EDM's window:
  the native host starts EDM with `--hidden`, and a running EDM raises it only for a link already
  in the list or one that could not be added. The small window says its status
  in its title and has a pin in Maximize's place (none under Wayland or on a phone, where
  Maximize stays). Its size and the pin are kept in `window-sizes.json` (`window/sizes.rs`), and
  with them the sizes of Options, Statistics, the activity and the connections windows, for the
  same comfort. A window as tall as what it holds (`widgets::fit`) still sizes itself.
  `general.install_updates`, off at first (`edm-shell/src/app/update/silent.rs`): the weekly
  check's find is fetched and checked against the signed manifest's digest, never installed while
  EDM runs. An AppImage is replaced where it is; Windows' setup waits in the home's `update`
  folder and runs at the next start by the person (`/S /R`), once. Not on macOS (until issue 423), a package or a
  portable copy: there the switch is not shown and About offers the update. Not run on a real
  Windows.
- 2027-01-01, issue 423 (found on macOS with 0.10.12). GPUI opens a macOS window at its content's
  size and gives its bounds with the system's title bar, so a kept size grew 32 points at each
  opening: `window/sizes.rs` keeps the content's there. The main window draws under its title bar
  and was right. And `general.install_updates` works on macOS: the new disk image's EDM.app is
  copied beside the installed one, its signature checked, and the two change places in one step
  (`renamex_np`, `platform/bundle.rs`). About offers the update for portable copies, copies
  run from a disk image, and copies that keep their data inside EDM.app or that the account
  cannot replace because it cannot write to EDM.app or its parent. Signed ad hoc, a new
  version may be asked again for a folder's permission, as one
  installed by hand is.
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
- 2026-12-31, LinkedIn posts: a video in a LinkedIn post, on the feed too, is downloaded from the
  post's own page. Both panels take the post's address from the element the player is in
  (`edmPostOf` in `extension/content.js`), as the feed's address names no post, and the page
  reader takes the best of the files the page lists for its player (`data-sources`) before the one
  in its JSON-LD, which is a smaller copy; a list without the file JSON-LD or Open Graph names is another clip's
  and is passed over. LinkedIn also serves a newer page with neither: there
  it takes the tallest file of the list in the player's script (`"sources":[…]`), a way tried on
  any site only after the files the page publishes for itself and those its player names. On the feed its elements name no
  post, and the panel hands over the player's own stream. The page is read without a sign-in: a post only members
  can see still needs a player whose own file the panel can take. Checked signed out in Chrome on
  Linux on two public posts, with the address changed to `/feed/` and the player given a stream
  without a file, and on a saved copy of the newer page: whole with sound, 1280 tall. A
  signed-in feed is not checked.
- 2026-12-31, the site watch: a first try's failure stands when the second try is blocked, a
  YouTube failure before the bot check (or of the offline check) is a failure, and an issue that
  names no site closes only when every site works.
