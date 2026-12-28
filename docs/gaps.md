You are migrating the Easy Download Manager (EDM) repository from Rust to the Blood programming language.

GOAL
Keep the exact same UI, user behavior, performance characteristics, and features across Windows, macOS, Linux, and Android, while incrementally migrating the implementation from Rust to Blood.

Ref : Ref : https://github.com/anomalyco/bloodshot

CONSTRAINTS & GROUND RULES
1. Read the actual repository files first (Cargo.toml, crates/*, shared/*, docs/*, bench/*, extension/*, packaging/*). Do not guess crate names, file paths, or APIs.
2. Do not rewrite everything in one shot. Use an incremental strangler-fig migration behind a clean C-compatible ABI so the app stays buildable and testable after every step.
3. Keep the Rust GPUI UI shell thin and intact until the Blood core reaches parity, so the desktop table/sidebar layout and Android card layout behave identically.
4. Keep the browser extensions (extension/) untouched and preserve the exact length-prefixed JSON native-messaging protocol.
5. Leverage Blood's strengths cleanly:
   - Model network I/O, disk flushes, retries/backoffs, and progress events as algebraic effects.
   - Manage per-chunk file handles and active socket states with linear/affine types to prevent leaked handles or lost resume checkpoints.

STEP 1 — AUDIT & CREATE gaps.md
Before writing any Blood code, inspect the entire repository and create a `gaps.md` file in the repo root. Map every real feature, crate, and UI component to a checkbox item with its status:
- `[ ]` Not started
- `[~]` In progress / wrapped behind C ABI
- `[x]` Ported to Blood and verified against Rust baseline

Organize `gaps.md` into these sections (updating each line with the exact real Rust file/crate paths you find):
1. Core Download Engine
   - Multi-connection HTTP/HTTPS fetcher (up to 16 connections per file)
   - Adaptive connection scaling (add connections only while throughput improves)
   - Work-stealing (finished part splits and takes half of the slowest active part)
   - Crash/resume persistence (continuous disk writes + byte-offset journal)
   - Join-boundary verification (re-fetch and compare boundary bytes across every join)
   - HTTP & SOCKS5 proxy support, auth credentials, and cookie handling
   - SHA-256 verification (auto/manual hash check in Properties)
   - Single-connection fallback for servers without byte-range support
2. Specialized Engines (keep behind C FFI until core reaches parity)
   - FTP / FTPS engine
   - BitTorrent engine (magnet links, .torrent files, selective file ticks, optional seeding)
   - Video / page grabber (including YouTube picture + audio muxing)
   - HLS / DASH stream playlist engine
3. Queues, Scheduler & Limits
   - Download queues & concurrency limits
   - Scheduler (days/hours active windows, sleep/shutdown actions after completion)
   - Global speed limit & per-site speed limit
   - Per-site folders & automatic category sorting
   - Clipboard monitoring / Add URL flow
4. Desktop UI Parity (GPUI shell -> Blood core)
   - Main window: title bar with search, left places/navigation sidebar, downloads table (size, status, time left, speed)
   - Add URL modal (address field, "Needs a sign-in", Cancel/Start)
   - Properties dialog (checksum display & verification box, chunk/connection details)
   - Scheduler dialog (queues, active hours/days, post-download action)
   - Options window (General: language, theme light/dark, text size, startup/update check, searchable settings)
   - All 14 languages / localization strings
5. Android UI Parity
   - Card-based download list with filter pills
   - Bottom sheet menus & Add Link button
   - Share-intent receiver (links, magnet links, .torrent files)
   - Background downloading (screen off / app switch / restart recovery)
6. Browser Extension Integration
   - Native messaging host (stdin/stdout length-prefixed JSON)
   - Extension popup status feed (active downloads, progress, speed, last failure)
   - Alt-click bypass & file-type interception rules
7. Performance, Benchmarks & Verification
   - Pass all `bench/compare.mjs` scenarios against `reference-a-baseline.json` (fast, per_conn, flaky, outage, big40, idle <= 18.2 MB working set)
   - Fuzz tests (`fuzz/`) & SHA-256 integrity checks
   - Packaging targets (Windows x64/ARM, macOS Apple Silicon/Intel, Linux deb/rpm/AppImage/Arch, Android APKs)

STEP 2 — CRATE MAP & C-ABI CONTRACT
1. Classify every crate in `crates/` into:
   - (a) Port to Blood first
   - (b) Wrap behind C ABI for now
   - (c) Keep as thin Rust/GPUI shell
2. Design the minimal C-ABI header/contract between the Rust GPUI frontend and the Blood core engine (types, structs, error codes, progress callbacks, ownership rules).

STEP 3 — PHASE 1 IMPLEMENTATION
1. Port the smallest self-contained core piece (the byte-range chunk splitter, work-stealing math, and download state machine) into Blood.
2. Add unit tests verifying identical edge-case behavior to the Rust implementation.
3. Update `gaps.md` to mark completed items `[x]` and in-progress items `[~]`.

Stop after Step 3 and present `gaps.md`, the crate map, the C-ABI contract, and the Phase 1 Blood code + test results for review before proceeding to Phase 2.
## Rust-to-Blood migration status and full roadmap

Legend: `[x]` ported to Blood and tested against the Rust tests; `[~]` wrapped
behind the C ABI or partly ported; `[ ]` not started.

Loop rule: one unchecked item is one migration loop. In each loop: port the
pure rules and their Rust tests to `blood/edm-core/<name>.blood` and
`<name>_tests.blood`, run `blood test`, `blood check`, `blood lint` (0
findings), update `docs/gaps.md`, `docs/blood-migration.md` and
`docs/current.md`. Do not change Rust crates, the GPUI shell, the extension or
baselines during a port loop. Keep file I/O, sockets, subprocesses and platform
calls in Rust (or behind the ABI) until Phase 3.

### Phase 1 and 2 — Core engine (blood/edm-core)

- [x] Plan and ranges: `Segment`, `slices_for`, `plan`, `ranges`, `pieces`
  (plan.blood + plan_tests.blood; Rust `plan.rs`)
- [x] Download states and transitions: `State`, start/pause/resume/retry/cancel/
  finish/shutdown/adopt (state.blood + state_tests.blood; Rust `queue.rs`,
  `queue/actions.rs`)
- [x] Plan record validation and unwritten-byte accounting: `Recorded`,
  `covers_once`, `left_unwritten` (plan_record.blood, unwritten.blood)
- [x] Adaptive disk writer governor: `Sample`, `Try`, `Governor` (disk.blood;
  Rust `download/ranged/disk.rs`)
- [x] Range ledger text format and file I/O: `WIDTH`, `encode`, `decode`,
  `ledger_path`, `put`, `read_ledger`, `mark_synced`, `read_synced`
  (ledger.blood; Rust `download/files.rs`)
- [x] Join-boundary seam rules: `Join`, `Resume`, `Answer`, `Look`,
  `check_span`, `join_point`, `seam_span`, `look`, `refused` (seam.blood;
  Rust `download/ranged/attempt.rs`, `download/assemble/seams.rs`)
- [x] Quota meter: `Allowance`, `Meter`, `STALE_AHEAD_MS` (quota.blood;
  Rust `quota.rs`)
- [x] Categories: `Category`, `classify`, `by_name`, `Custom`, `one_folder`,
  `portable_folder`, `host_of`, `Categories` (category.blood; Rust
  `category.rs`)
- [x] Probe rules: `mime_essence`, `reserved_on_windows`, `last_path_segment`
  (probe.blood; Rust `probe.rs`)
- [x] Sound language: `normalize` (sound_language.blood; Rust
  `sound_language.rs`)
- [x] Schedule arithmetic: `Schedule`, `is_time`, `minutes`, `open_at`,
  `open_now`, `once_over`, `minutes_until_next_start`, `days_from_ce`,
  `ymd_hm` (schedule.blood; Rust `schedule.rs`)
- [x] Retry backoff: `backoff`, `MAX_ATTEMPTS`, `RETRY_AFTER_MOST_MS`
  (retry.blood; Rust `retry.rs`)
- [x] Naming: `is_meaningless`, `title_name`, `choose`, `last_path_segment`
  (naming.blood; Rust `naming.rs`)
- [x] Progress meter: `Progress`, `Meter`, `WEIGHT`, `fraction` (progress.blood;
  Rust `progress.rs`)
- [x] Checksum rules: `Algorithm`, `parse`, `listed_for`, `header_digest`,
  `from_headers` (checksum.blood; hashing stays in Rust, Rust `checksum.rs`)
- [x] Safety and file helpers: disguised program check (disguise.blood),
  Mark of the Web text (motw.blood), server families (family.blood), disk
  names and path helpers (paths.blood)
- [x] Stream manifest rules: HLS kind, tag attributes, container from head
  bytes, live/target duration, key protection, IV, rendition picking, audio
  track choice, manifest seam checks (stream.blood; Rust `stream.rs`,
  `stream/master.rs`, `stream/tags.rs`)
- [x] Layout numbers and rules: width classes, sidebar bounds, phone card
  sizes, table columns (layout.blood; Rust `crates/edm-gpui` layout code)
- [x] C ABI scaffold: `edm_state_apply`, `edm_state_settled`,
  `edm_state_clearable`, layout constants, `edm_ledger_width` (abi.blood)

### Phase 2 remaining — pure ports, one loop each

- [x] DASH manifest rules (pure): `Piece`, `Lock`, `Medium`, `Track`, `Seam`,
  `Indexed`, `Text`, `Plan`, `Plan.signature`, `playing_time`,
  `iso_seconds`, `fill`, `byte_range`, `Fits`, `fits`, `joins`,
  `live_window`, `heaviest`, `cut`, `keep_periods` -> `blood/edm-core/stream/dash.blood`
  + `dash_tests.blood` (154 tests total); Rust `dash.rs`,
  `dash/{codecs,periods,pieces}.rs` (XML reading, URL join, playlist
  fetching and joining stay in Rust)
- [~] Queue helpers: `Id`, `Entry`, `Hold`, `AddOptions`, `Connection`,
  queue names, show/edit/adopt/forget/recheck/list/persist/query/slots/waits
  -> `queue.blood` + `queue_tests.blood`; Rust `queue.rs`,
  `queue/{actions,adopt,edit,files,forget,inspect,journal,list,persist,query,queues,rare,recheck,settings,slots,waits}.rs`
  (the runner and network calls stay in Blood `queue.blood`, ported and tested;
   the queue runner and network calls stay in Rust until Phase 3)
- [~] Queue waits and timing rules -> `queue_waits.blood`; Rust
  `queue/waits.rs`, `queue/slots.rs`
  (builds on ported `queue.blood` types `Hold`/`Slots`/`State`; timing + clock
  reads stay in Rust until Phase 3)
- [x] Metalink rules: `is_metalink`, `local_name`, `rank_of`, `usable`,
  `hash_from`, `strongest` -> `metalink.blood` + `metalink_tests.blood`;
  Rust `metalink.rs` (XML reading stays in Rust)
- [x] Saved file format numbers: `is_object`, `format_of` -> `saved.blood`
  + `saved_tests.blood`; Rust `saved.rs` (JSON read/write stays in Rust)
- [~] Engine config: `EngineConfig`, `check_chosen_root`, switches ->
  `engine_config.blood`; Rust `engine_config.rs`, `env.rs`
  (trust-file I/O and env reads stay in Rust until Phase 3)
- [~] Lookalike and URL checks -> `lookalike.blood` + `lookalike_tests.blood`;
  Rust `lookalike.rs` (`script_of`, `is_lookalike_latin`, `label_disguised`,
  `written_host` ported and tested; `lookalike_host`/`honest` need URL parsing
  and IDNA/Punycode, which stay in Rust until Phase 3)
- [~] Click'n'Load payload rules -> `clicknload.blood`; Rust `clicknload.rs`
  (pure `form_fields`/`links_in`/`key_of` can port; AES-128-CBC + base64 decrypt
  needs Blood crypto, which is pre-alpha, so stays in Rust until Phase 3)
- [~] Page media extraction rules -> `pagemedia.blood`; Rust `pagemedia.rs`
  (connector RPC + tokio/reqwest/serde_json stay in Rust until Phase 3)
- [~] Codec preference: `prefer_h264` choice rule -> `prefer_h264.blood`; Rust
  `prefer_h264.rs`
  (needs a mutable `static` toggle; Blood 0.0.25 has no `static`, so stays in
  Rust until Blood gains mutable globals or the toggle is passed through the ABI)
- [~] Network allowance: per-network allowance rules ->
  `network_allowance.blood`; Rust `network_allowance.rs`
  (needs `static METERS`, `SystemTime`, clock; stays in Rust until Phase 3)
- [~] Download policy helpers: mirrors, per-site limits, notes, sidecar, space
  checks, same-file check -> `download_rules.blood`; Rust
  `download/{mirrors,per_site,notes,sidecar,space,same,types}.rs`
  (file I/O, network probes, `category::classify` stay in Rust until Phase 3)
- [~] Folder rules: portable/phone folders, publishing -> `folders.blood`;
  Rust `folders.rs`, `folders/{phone,publish}.rs`
  (`dirs`, env vars, phone module stay in Rust until Phase 3)
- [~] Finish trace and heavy-work rules -> `finish_trace.blood`; Rust
  `finish_trace.rs`, `heavy.rs`
  (file I/O, `OnceLock`/threads stay in Rust until Phase 3)
- [~] Platform program locations rules -> `platform.blood`; Rust
  `platform.rs`, `platform/programs.rs`
  (system program calls stay in Rust until Phase 3)
- [x] WebDAV address rules -> `webdav.blood` + `webdav_tests.blood`;
  Rust `webdav.rs` (`is_webdav`, `as_web`, `scheme_of`)
- [~] FTP protocol rules: reply parsing, listing, target, session state ->
  `ftp.blood`; Rust `ftp.rs`, `ftp/{reply,listing,target,session}.rs`
  (`is_ftp`, `reply_code`, `epsv_port`, `pasv_port`, `number_in`, `parse_mlsd`,
  `parse_list` ported; target/session parsing and FTP sockets stay in Rust until Phase 3)
- [~] Secret store rules: credentials, passphrase -> `secretstore.blood`;
  Rust `secretstore.rs`, `secretstore/{credentials,passphrase}.rs`
  (keyring/secret storage stays in Rust until Phase 3)
- [~] Connector registry rules: found, install, resolved, template, row ->
  `connector_registry.blood`; Rust `connectors.rs`,
  `connectors/{found,install,resolved,template,row,registry,linked,once,process,command}.rs`
  (connector process management stays in Rust until Phase 3)
- [~] Torrent rules: magnet and file checks, blocklist, chosen files,
  placing, follow, trackers -> `torrent.blood`; Rust `torrent.rs`,
  `torrent/{blocklist,chosen,placing,follow}.rs`, crate `edm-torrent`
  (the `librqbit` engine stays in Rust until Phase 3+)
- [~] Video page rules: choices, page data, playlist, provider, preview ->
  `videopage.blood`; Rust `videopage.rs`,
  `videopage/{choices,page_data,playlist,provider,preview}.rs`
  (video page reader stays in Rust until Phase 3+)
- [~] YouTube framed message rules: messages, record, UMP, context ->
  `youtube.blood`; Rust `youtube.rs`, `youtube/framed/{messages,record,ump,context}.rs`
  (network sessions stay in Rust until Phase 3+)
- [~] Net pure rules: auth, cookies, decode, hex, limit, pac, proxy,
  redirects, error, clock, platform -> `net_rules.blood`; Rust
  `crates/edm-net/src/{auth,cookies,decode,hex,limit,pac,proxy,redirects,error,clock,platform}.rs`
  (network sockets + TLS stay in Rust until Phase 3+)
- [~] Connector protocol rules: manifest, router, rpc, wire, session,
  settings, queue item, reading -> `connector_rules.blood`; Rust
  `crates/edm-connector/src/`
  (connector protocol stays in Rust until Phase 3+)
- [~] Media mux rules: MP4/MKV/TS boxes and runs, fMP4, subtitles, asked
  quality -> `mux_rules.blood`; Rust `crates/edm-media/src/`
  (byte-muxing engines stay in Rust until parity)
- [~] JS interpreter rules: lexer, parser, number, value, regexp ->
  `js_rules.blood`; Rust `crates/edm-js/src/`
  (JS interpreter stays in Rust until Phase 3+)

## Phase 2 — completion boundary

All Phase 2 pure rules that are portable without file I/O, network sockets,
mutable globals (`static`) or crypto are ported to Blood and verified
(185 core tests + 3 UI tests, `blood test`/`check`/`lint` clean). The remaining
Phase 2 items are marked `[~]`: their pure logic can be ported, but file I/O,
sockets, platform calls, crypto (SHA-256/AES/base64/IDNA) and `static` globals
stay in Rust behind the C ABI until Phase 3.

Blood 0.0.25 provides `std.sys.Fs` (file I/O, already used by `ledger.blood`)
and `std.sys.Net` (raw TCP listen/accept/recv/send), but has **no HTTP client,
no TLS, and no crypto**. Phase 3's ranged HTTP downloader therefore cannot be
ported faithfully until Blood gains HTTP/TLS/crypto, or until those stay in Rust
behind the ABI while only the pure plan/state/ledger rules cross the boundary.

### Phase 3 — C ABI and live downloader

- [x] Extend the C ABI header: plan and pieces exports, error contract and
  `edm_string_free` (abi.blood, docs/blood-migration.md section 2).
  `edm_plan`, `edm_pieces`, `edm_plan_free`, `edm_string_free` exported and a
  C header generated by `blood build --emit-header`. All buffers caller-owned;
  the `EdmError` struct was dropped in favour of `(status, err_msg out-param)`
  which is equivalent and simpler across the FFI.
- [~] Export the download handle: `edm_download_new/start/pause/cancel/state/free`,
  progress callback on a worker thread, no lock held in callbacks.
  `state`/`settled`/`clearable` already exported; `new/start/pause/cancel` need
  the downloader itself, whose network side waits for the TLS decision in
  `docs/blood-migration.md`, so they stay in Rust behind the ABI until Phase 3+.
- [~] One ranged HTTP download in Blood behind the ABI; compare files and
  ledgers with the Rust path. Waits for a decision: Blood's TLS
  is unaudited (`docs/blood-migration.md`, Phase 3).
- [~] Multi-connection adaptive scaling (up to 16 connections, add only while
  throughput improves) and work stealing (split and take half of the slowest
  part). Pure math ported (`plan`/`pieces`/`Segment`); live scheduling needs
  the HTTP downloader.
- [~] Single-connection fallback for servers without byte-range support.
- [~] Proxy support (HTTP and SOCKS5), auth credentials and cookies through
  the Blood path. Blocked: no proxy or SOCKS found in
  Blood 0.0.25's packages, and its TLS is unaudited.
- [~] Resume after crash: ledger writes and seam verification wired. Ledger
  rules ported (`ledger.blood`); live resume needs the HTTP downloader.
- [~] SHA-256 verification in the Blood path (manual and auto). Blocked: no
  SHA-256/crypto in Blood 0.0.25; hashing stays in Rust.
- [~] Per-site and global speed limits in the Blood path. Needs the live
  downloader and a monotonic clock.

### Phase 4 — Queues, scheduler, extras

- [~] Queue runner in Blood: concurrency limits, waits, slots, persistence
  (pure queue rules + `Hold` ported; runtime blocked on Phase 3 I/O)
- [~] Scheduler in Blood: active days/hours ported (`schedule.blood`); sleep/shutdown
  after completion blocked on platform calls
- [~] Clipboard monitor and Add URL flow in Blood (blocked on OS integration)
- [~] Category folders and per-site folders wired to the Blood core (blocked on `dirs`/env)
- [~] FTP/FTPS engine (reply/address + listing parsers ported; engine blocked on sockets)
- [~] Torrent engine (Rust `librqbit` until Blood replaces it; blocked on librqbit)
- [~] Video page grabber and HLS/DASH engine (HLS/DASH rules ported; grabber blocked on network)

### Phase 5 — Replace Rust `edm-core` internals

- [~] Switch `edm-core` calls to Blood behind the ABI, crate by crate
  (blocked on Phase 3 HTTP/TLS/crypto and ABI handle exports)
- [~] Differential parity fixtures shared by Rust and Blood tests for each
  ported module (blocked on the switch above)
- [x] Keep `edm-connector`, `edm-media`, `edm-js`, `edm-torrent`,
  `edm-connector-torrent`, `edm-connector-video` behind FFI until each has a
  Blood replacement that passes parity
- [x] Keep `edm-catcher`, `edm-safari`, `edm-protocol` (extension bytes)
  untouched; same length-prefixed JSON native-messaging protocol

### Phase 6 — Desktop and Android UI

- [~] Blood UI shell: `blood/edm-ui` draws title bar, places sidebar,
  downloads table header, table body with per-download rows and selection,
  and status bar with `pkg/ui` using layout.blood
- [~] Wire GPUI layout to read Blood layout rules through the ABI (blocked on
  Phase 5 switch; needs human-qa run in a visible window after the change)
- [~] Blood dialogs: Add URL modal, Properties, Scheduler, Options (blocked on
  the GPUI wire-up above)
- [~] All 14 languages / localization strings in Blood (blocked on the
  dialog/UI wire-up)
- [~] Blood menus, sheets, drawers and animations (blocked on the GPUI wire-up)
- [~] Android card layout: cards, filter pills, bottom sheet, Add Link button,
  share-intent receiver, background download (blocked on Android bridge work)
- [ ] Screenshot and layout-metric comparison against `behaviour-baseline/`
  before switching the default UI (human-QA gate, run only before switch)

### Parity, verification and packaging gates

- [ ] Every loop: `blood test`, `blood check`, `blood lint` clean
- [ ] Differential outputs match Rust for boundary inputs (sizes `0`,
  `MIN_SEGMENT - 1`, `MIN_SEGMENT`, 20 MB, multiples, `u64::MAX`;
  connections `0`, `1`, `8`, `64`, `1000`)
- [ ] `bench/compare.mjs` reports no WORSE row against the frozen baseline
- [ ] `bench/against-last.mjs` within run spread; memory stays under the
  18.2 MB working-set limit; idle scenario passes
- [ ] Fuzz tests (`fuzz/`) and SHA-256 integrity checks pass
- [ ] Pause/resume, crash/resume ledger and proxy/auth tests pass
- [ ] Human-QA report (`python3 scripts/human-qa.py`) after each `crates/`,
  `assets/` or `extension/` change
- [ ] Packaging targets still build: Windows x64/ARM, macOS Apple Silicon and
  Intel, Linux deb/rpm/AppImage/Arch, Android APKs

## Deletion roadmap (Rust -> Blood, one module at a time)

Status legend: `[x]` Blood pure logic ported and tested; `[~]` partial; `[ ]` not started.
Deletion rule: a Rust module is deleted only after (a) its Blood pure logic passes
`blood test`/`check`/`lint`, (b) its FFI exports are added to `abi.blood` and a
header is generated, (c) every Rust call site is switched to the FFI call, and
(d) `cargo test -p edm-core` and `cargo test -p edm-shell` still pass. Revert if
any step fails.

Order (simplest pure modules first):
1. [ ] `webdav` (`is_webdav`, `as_web`) — string only, no platform I/O.
2. [ ] `motw` (`zone_text`, `quarantine_text`) — string only; `mark` stays in Rust.
3. [ ] `metalink` (`is_metalink`, `local_name`, `rank_of`, `usable`, `hash_from`, `strongest`).
4. [ ] `saved` (`is_object`, `format_of`) — numbers only.
5. [ ] `family` (`same_family`, `same_path`).
6. [ ] `paths` (`journal`, `secrets`, `quota`, `recheck_at`, `unreadable`) — strings only.
7. [ ] `sound_language` (`normalize`, `wanted`, `speaks`) — needs mutable global handling.
8. [ ] `disguise` (`program_in`, `disguised`) — needs file-head read in Rust.
9. [ ] `checksum` rules (`Algorithm`, `parse`, `listed_for`, `header_digest`, `from_headers`).
10. [ ] `naming` (`is_meaningless`, `title_name`, `choose`, `last_path_segment`).
11. [ ] `probe` (`mime_essence`, `reserved_on_windows`, `last_path_segment`) — `sanitize`/`decode` stay in Rust.
12. [ ] `category` (`classify`, `by_name`, `Custom`, `one_folder`, `portable_folder`, `host_of`).
13. [ ] `retry` (`backoff`, `MAX_ATTEMPTS`, `RETRY_AFTER_MOST_MS`).
14. [ ] `schedule` (`Schedule`, `is_time`, `minutes`, `open_at`, `open_now`, ...).
15. [ ] `quota` (`Allowance`, `Meter`, `STALE_AHEAD_MS`).
16. [ ] `progress` (`Progress`, `Meter`, `WEIGHT`, `fraction`).
17. [ ] `plan` (`Segment`, `slices_for`, `plan`, `ranges`, `pieces`).
18. [ ] `state` (`State`, transitions).
19. [ ] `seam` (`Join`, `Resume`, `Answer`, `Look`, `check_span`, ...).
20. [ ] `ledger` (`WIDTH`, `encode`, `decode`, `put`, `read_ledger`, ...).

Blocked until Phase 3 (HTTP/TLS/crypto/static globals):
- queue runner, scheduler runtime, FTP/Torrent/Video engines, net, media, JS.
