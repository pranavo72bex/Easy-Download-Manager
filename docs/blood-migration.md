# Rust to Blood migration: crate map, C ABI, Phase 1

Status: Phase 1 and Phase 2 core scaffold, plus UI layout Phase 1. Rust
remains the shipping implementation: `edm-core` calls Blood only when built
with its `blood` feature, which is off by default. With it on, Blood answers
for the planner, row states, WebDAV addresses, FTP replies and listings, file
types and categories, Windows' reserved names, metalink names, names made from
titles, written and header digests, disguised programs, scheduler times, the
wait between retries, HLS and DASH playlist and manifest reading (not the
XML, the address joining or the piece lists), the resume ledger's text, and
whether a saved name is one folder, and how many bytes an attempt read and did
not write, and the quarantine attribute's text, and whether saved bytes are a JSON object, the host as the address writes it,
mirror ranking, and the key a Click'n'Load page sends. The browser extension
is untouched.

## 1. Crate map

Migration status:

- **(a) Port to Blood now**: this work moves into `blood/edm-core` and is
  tested in Blood.
- **(b) Wrap behind C ABI**: keep the Rust crate and call it through the
  `edm_core` ABI until the Blood core has parity.
- **(c) Keep as thin Rust shell**: UI, platform, extension and boot code stay
  in Rust for now and call the core through the ABI.

| Crate | What it is | Status | Why |
| --- | --- | --- | --- |
| `edm-core` | Download engine: ranges, resume ledgers, queue, scheduler, checksum, HLS/DASH, mux calls | **(a)** | The product core. Phase 1 covers `plan` and `State`; the ranged downloader, ledger and queue runner come next. |
| `edm-net` | HTTP/TLS client, proxies, sign-ins, cookies, limits, error types | **(a)** | The Blood downloader needs the same network rules. Port the pure pieces first; keep Rust as fallback until parity. Blood's `pkg/tls` and crypto are pre-alpha and unaudited, so do not remove the Rust network path early. |
| `edm-connector` | What a connector is, link routing, connector messages | **(b)** | Small pure crate. Wrap it first, then port once the core connector boundary is stable. |
| `edm-media` | MP4/MKV/TS muxers, MP3/GIF code and decoders | **(b)** | Separate media engine. Keep Rust behind FFI until the core downloader is finished. |
| `edm-js` | JavaScript interpreter for YouTube player checks | **(b)** | Separate engine used by `edm-core::youtube`. Keep Rust behind FFI. |
| `edm-torrent` | BitTorrent engine over `librqbit` | **(b)** | Separate engine, per migration constraint 3. Keep Rust behind FFI. |
| `edm-connector-torrent` | BitTorrent connector process | **(b)** | Same as `edm-torrent`. |
| `edm-connector-video` | Video page reader (YouTube and other pages) | **(b)** | Separate video engine, per migration constraint 3. Keep Rust behind FFI. |
| `edm-catcher` | Browser extension logic (WASM) | **(c)** | Extension must stay untouched in this migration. Keep the Rust/WASM build. |
| `edm-safari` | Safari extension wrapper | **(c)** | Extension code stays untouched. |
| `edm-protocol` | Native-messaging message shapes shared by extension and app | **(c)** | The extension speaks these bytes. Keep the Rust implementation until the Blood core speaks the same protocol natively. |
| `edm-gpui` | GPUI window: table, sidebar, Android card layout | **(c)** | Keep the thin GPUI shell intact until the Blood core reaches parity. |
| `edm-shell` | Desktop app logic that is not the window | **(c)** | Becomes the Rust adapter that calls the Blood core ABI. |
| `edm-desktop-base` | Desktop boot and shared app setup | **(c)** | Same shell role as `edm-shell`. |
| `edm-android` | Android NativeActivity glue and phone layout entry | **(c)** | Keep the Android shell and its UI behavior unchanged for now. |
| `edm-assets` | Assets compiled into the binary | **(c)** | Build-time Rust helper. Not a migration target. |
| `edm-test-support` | Shared test fixtures and secrets for Rust tests | **(c)** | Test-only support for Rust crates that remain. |

Order of work:

1. Phase 1 (done): byte-range splitter and download state machine in Blood
   with unit tests.
2. Phase 2 (done as pure Blood): plan-record validation, unwritten-byte
   accounting, and the adaptive disk writer governor. The live ledger file
   I/O, join-boundary network checks and ABI exports remain.
3. Phase 3: one ranged HTTP download behind the ABI, then multi-connection
   adaptive scaling and work stealing.
4. Phase 4: queue, scheduler, per-site limits, SHA-256 verification, proxies.
5. Phase 5: replace Rust `edm-core` internals crate by crate; keep the Rust
   GPUI shell and all separate engines behind FFI until each has a Blood
   replacement that passes parity.
6. Phase 6: move the UI layout rules to Blood first (done for widths, classes,
   sidebar bounds and column widths), then replace GPUI drawing with a Blood
   UI that matches the desktop table/sidebar and Android card layout.

## UI migration status

The pure layout numbers and rules are in `blood/edm-core/layout/layout.blood`, with
tests taken from the Rust GPUI tests. A new Blood UI package, `blood/edm-ui`,
now draws the main window, Add URL, Options (its General page), Scheduler and
About with `pkg/ui`, after the reference pictures in `docs/`. **It shows sample
rows and is not joined to the download engine**, and what is chosen in it is
lost when it closes. The Rust GPUI renderer still draws the shipping app.

Options, Scheduler, About and Properties open in windows of their own through
`ui.app.Runner`, at the GPUI sizes; Properties still opens inside the main window
in the default mode that the tests and the phone layout use. Asking again for an
open sheet leaves it as it is; Blood cannot bring a window to the front yet.

What moved to Blood so far:

- Width classes and thresholds: `NARROW_BELOW = 600`, `EXPANDED_FROM = 840`,
  `LEAST_WIDTH = 360`, and `width_class_at`.
- Sheets as windows: Options, Scheduler, About and Properties each open in a
  window of their own, with a drawn title bar, at GPUI's sizes (Properties grows
  with its lines); closing a sheet shuts only its window, and closing the main
  window ends EDM even with a sheet open.
- Sidebar bounds: `SIDEBAR_WIDTH` 150 to 400, default 208, whole points,
  non-finite falls back to 208; `PHONE_DRAWER = 300`.
- Card sizes for the phone layout: 80 on a phone, 84 on a narrowed desktop,
  tile 44, quick button 40, floating Add button 56, long press 500 ms.
- Table layout: header height 38, row action 32, column default widths,
  column drag bounds 24 to 800, Status growth rule, numeric columns and
  column priority order.

Drawn, but a press does nothing yet:

- Main window: the rail's More and Sidebar, a finished row's Open, the
  Connections and Speed limiter pills, the phone's Torrents tab.
- Add URL: "?" and "More options…".
- Options: Language, Text size, Find a setting, Collapse sidebar, "?", and the
  Browser, Folders, Downloads, Advanced and Sign-ins pages.
- Scheduler: the queues at the left, Start now, Stop, the retry count, the
  program to run, "?".
- About: the four links and Check for updates.

Kept in memory, but nothing acts on them: Show menu bar, Open at sign-in, On
close, Address already added, and all the Scheduler's answers. Theme and Color
do change the window.

Not drawn: "+1 message", the empty list's "Drop a link…" line, the phone
header's menu and search buttons and the cards' ⋮, the address field's focus
ring, the other dialogs, and the 15 languages besides English.

Not moved yet:

- Text measurement and the widened `own_width` rule (needs fonts and layout).
- The rest of the window (`docs/gaps.md`, tasks 20 to 31), and replacing `edm-gpui`.

## 2. C ABI contract

The boundary keeps Rust and Blood independent: C types only, no Rust or
Blood layout assumptions, explicit ownership, and no panics across the
boundary. Blood `@repr(C)` structs and `@export` functions generate the same
shapes; `blood build edm.core.abi --emit cdylib --emit-header edm_abi.h`
produces the header.

### Scalar types and versioning

- `uint64_t` for byte offsets, counts, IDs, and timestamps.
- `uint32_t` for status codes; `0` is success, positive is an error (variants
  are numbered in declaration order).
- `uint32_t` for ABI version and flags.
- Every struct starts with `uint32_t struct_size` so later fields can be
  added without breaking old callers.

### Error codes

```c
typedef uint32_t EdmStatus;
enum {
    EDM_OK = 0,
    EDM_ERR_INVALID_ARGUMENT = 1,
    EDM_ERR_NO_MEMORY = 2,
    EDM_ERR_NOT_FOUND = 3,
    EDM_ERR_IO = 4,
    EDM_ERR_NETWORK = 5,
    EDM_ERR_PAUSED = 6,
    EDM_ERR_CANCELLED = 7,
    EDM_ERR_INCOMPLETE = 8,
    EDM_ERR_CHECKSUM = 9,
    EDM_ERR_INTERNAL = 10,
};
```

A call returns an `EdmStatus`. Where it fails, the code is positive and a
NUL-terminated message is written into the caller's `err_msg` buffer (byte
length in `out_len`). There is no cross-boundary allocation, so nothing is
freed by `edm_string_free` yet; the export is kept so the
`edm_string_free(char *)` ownership contract is stable when the core does
hand out an owned string.

### Ranges and plans

```c
typedef struct EdmSegment {
    uint32_t struct_size;
    uint64_t start;   // inclusive
    uint64_t end;     // inclusive
    uint64_t done;    // bytes on disk from start
} EdmSegment;

typedef struct EdmPlanRequest {
    uint32_t struct_size;
    uint32_t flags;       // bit 0: resumable, bit 1: size known
    uint64_t size;        // ignored when bit 1 is clear
    uint64_t connections;
} EdmPlanRequest;
```

Exports:

```c
EdmStatus edm_plan(const EdmPlanRequest *req,
                   EdmSegment *segments, size_t segments_len,
                   uint64_t *out_count,
                   uint8_t *err_msg, size_t err_msg_len,
                   uint64_t *out_len);
EdmStatus edm_pieces(const EdmPlanRequest *req,
                     EdmSegment *segments, size_t segments_len,
                     uint64_t *out_count,
                     uint8_t *err_msg, size_t err_msg_len,
                     uint64_t *out_len);
void edm_plan_free(void);
void edm_string_free(uint8_t *text);
```

Rules:

- An unknown size is `flags` bit 1 clear; the plan is one range
  `[0, UINT64_MAX]`.
- A zero-byte file is one range `[0, 0]`.
- Non-resumable files are one range `[0, size - 1]`.
- Output buffers are caller-owned: the shell provides `segments` and
  `err_msg` storage and reads `out_count`/`out_len`. Nothing is allocated
  by Blood, so `edm_plan_free` is a no-op in this release.
- `EDM_ERR_INVALID_ARGUMENT`: the request's `struct_size` is smaller than
  `EdmPlanRequest`, or there are no slots. `EDM_ERR_NO_MEMORY`: too few slots,
  and `out_count` says how many are needed. 64 slots always suffice for
  `edm_plan`, 128 for `edm_pieces`.
- No pointer from a request is retained after the call returns.

### Download states and events

The state enum matches `queue::State`. The reason text is omitted from the
enum and passed beside it to keep the layout stable.

```c
typedef enum EdmStateKind {
    EDM_STATE_QUEUED = 0,
    EDM_STATE_RUNNING = 1,
    EDM_STATE_PAUSED = 2,
    EDM_STATE_COMPLETED = 3,
    EDM_STATE_FAILED = 4,
    EDM_STATE_CANCELLED = 5,
} EdmStateKind;

typedef enum EdmEventKind {
    EDM_EVENT_START = 0,
    EDM_EVENT_START_NOW = 1,
    EDM_EVENT_PAUSE = 2,
    EDM_EVENT_RESUME = 3,
    EDM_EVENT_RETRY = 4,
    EDM_EVENT_CANCEL = 5,
    EDM_EVENT_FINISH_OK = 6,
    EDM_EVENT_FINISH_FAILED = 7,
    EDM_EVENT_SHUT_DOWN = 8,
    EDM_EVENT_ADOPT = 9,
} EdmEventKind;

uint32_t edm_state_apply(uint32_t state, uint32_t event,
                         const uint8_t *reason, size_t reason_len);
uint32_t edm_state_settled(uint32_t state);
uint32_t edm_state_clearable(uint32_t state);
```

`reason` is UTF-8 and read only for `EDM_EVENT_FINISH_FAILED`: `paused` and
`cancelled` give those states, anything else gives failed. The shell keeps the
failure's words beside the state.

State rules stay identical to Rust: settled rows ignore pause and cancel;
retry acts only on failed; resume only on paused; shutdown maps running to
queued and leaves a paused row paused; a state or event number the core does
not know changes nothing; adopt maps running and queued to paused; finish-failed
keeps paused and cancelled separate and puts other errors into failed.

### Progress callbacks

The Blood core pushes progress to the Rust UI; the UI never polls inside a
lock.

```c
typedef struct EdmProgress {
    uint32_t struct_size;
    uint64_t downloaded;
    uint64_t total;
    uint64_t speed_bytes_per_sec; // rounded; 0 when unknown
    uint64_t eta_seconds;         // 0 when unknown
    uint32_t flags;               // bit 0: total known, bit 1: total estimated,
                                  // bit 2: eta known
} EdmProgress;

typedef void (*EdmProgressCallback)(void *user_data,
                                    uint64_t download_id,
                                    const EdmProgress *progress);

typedef struct EdmCallbacks {
    uint32_t struct_size;
    void *user_data;
    EdmProgressCallback on_progress;
} EdmCallbacks;
```

Callback rules:

- Called on a core worker thread, never while a core lock is held.
- The `EdmProgress` pointer is valid only for the call; copy it if kept.
- The callback must not call `edm_download_*` functions synchronously.
- `user_data` stays owned by Rust and must outlive the download handle.

### Download handle surface (Phase 3 target)

```c
typedef struct EdmDownload EdmDownload;

EdmDownload *edm_download_new(const char *url, const EdmOptions *options,
                              const EdmCallbacks *callbacks, EdmError *err);
EdmStatus edm_download_start(EdmDownload *download);
EdmStatus edm_download_pause(EdmDownload *download);
EdmStatus edm_download_cancel(EdmDownload *download);
const EdmState *edm_download_state(const EdmDownload *download);
void edm_download_free(EdmDownload *download);
```

Threading: calls on one handle are serialized by the core; callbacks run on
the engine's thread pool. `edm_download_free` blocks until callbacks stop.
Ownership rules are documented in the generated header before these
functions ship.

## 3. Phase 1 Blood implementation

Folders follow [bloodshot](https://github.com/anomalyco/bloodshot): one folder
per domain, each test file beside its source. Namespaces stay flat
(`edm.core.plan`), so moving a file changes no caller.

| Folder | Holds |
|---|---|
| `abi/` | the C exports, and nothing that decides |
| `transfer/` | plan, plan record, ledger, seam, disk, progress, retry |
| `queue/` | state, queue, schedule, quota, saved rows |
| `net/` | probe, FTP, WebDAV, metalink, lookalike rules |
| `files/` | names, paths, categories, checksum, disguise, mark of the web |
| `stream/` | HLS, DASH, sound language |
| `layout/` | the window's layout numbers |
| `text/` | white space, as Rust's `trim` has it |

Files:

- `blood/edm-core/package.blood`: Blood package `edm_core`.
- `blood/edm-core/transfer/plan.blood`: port of `Segment`, `MIN_SEGMENT`,
  `MAX_CONNECTIONS`, `slices_for`, `plan`, `ranges`, `PIECES_PER_CONNECTION`,
  `MAX_PIECES`, `pieces`.
- `blood/edm-core/transfer/plan_tests.blood`: tests ported from
  `crates/edm-core/src/plan/tests.rs`, plus clamp, span overflow and pieces
  cap tests.
- `blood/edm-core/queue/state.blood`: port of `queue::State`, `settled`,
  `clearable`, and pure transitions for start, start-now, pause, resume,
  retry, cancel, finish, shutdown and adopt.
- `blood/edm-core/queue/state_tests.blood`: state and transition unit tests.

Run (after the Phase 2 and layout files are included):

```sh
export PATH="$HOME/.blood/bin:$PATH"
cd blood/edm-core
blood test
blood check
blood lint
```

Phase 2 core files added:

- `blood/edm-core/transfer/plan_record.blood`: `Recorded`, `covers_once` and
  `Recorded.segments`, ported from `plan.rs`.
- `blood/edm-core/transfer/unwritten.blood`: `left_unwritten`, ported from
  `download/unwritten.rs`.
- `blood/edm-core/transfer/disk.blood`: `Sample`, `Try` and `Governor` from
  `download/ranged/disk.rs`, with the same window-by-window writer limit rule.
- `blood/edm-core/transfer/ledger.blood`: `WIDTH`, `encode`, `decode`, `index_text`,
  `ledger_path`, `synced_path`, `put`, `read_ledger`, `mark_synced`,
  `read_synced` (range ledger text format and file I/O over `std.sys.Fs`),
  ported from `download/files.rs`.
- `blood/edm-core/abi/abi.blood`: C ABI exports (`edm_state_apply`, `edm_state_settled`,
  `edm_state_clearable`, layout constants, `edm_ledger_width`) behind `@export`,
  with a generated header; builds as `cdylib`.
- `blood/edm-core/queue/quota.blood`: `Allowance`, `Meter`, `STALE_AHEAD_MS` (quota meter) ported from `quota.rs`.
- `blood/edm-core/files/category.blood`: `Category`, `classify`, `by_name`, `Custom::takes`, `one_folder`, `portable_folder`, `host_of`, `Categories` ported from `category.rs`.
- `blood/edm-core/net/probe.blood`: `mime_essence`, `reserved_on_windows` ported from `probe.rs`.
- `blood/edm-core/stream/sound_language.blood`: `normalize` ported from `sound_language.rs`.
- `blood/edm-core/queue/schedule.blood`: `Schedule`, `is_time`, `minutes`, `open_at`, `open_now`, `once_over`, `minutes_until_next_start`, `days_from_ce`, `ymd_hm` ported from `schedule.rs`.
- `blood/edm-core/transfer/retry.blood`: `backoff` (ms), `MAX_ATTEMPTS`, `RETRY_AFTER_MOST_MS` ported from `retry.rs`.
- `blood/edm-core/files/naming.blood`: `is_meaningless`, `title_name`, `choose`, `last_path_segment` ported from `naming.rs`.
- `blood/edm-core/transfer/progress.blood`: `Progress`, `Meter`, `WEIGHT`, `fraction` ported from `progress.rs`.
- `blood/edm-core/transfer/seam.blood`: `RESUME_CHECK`, `LEAD_BYTES`, `SEAM_WINDOW`,
  `Join`, `Resume`, `Answer`, `Look`, `check_span`, `join_point`,
  `probe_allowed`, `seam_span`, `end_span`, `look`, `refused` (join-boundary
  verification and seam verdicts), ported from `download/ranged/attempt.rs`
  and `download/assemble/seams.rs`.
- Sibling `*_tests.blood` files for each, ported from the Rust tests.
- `blood/edm-core/files/checksum.blood`: `Algorithm`, `from_digest_length`,
  `strength`, `Checksum`, `BESIDE`, `LISTS`, `parse`, `listed_for`,
  `header_digest`, `from_headers` and `*_tests` ported from
  `crates/edm-core/src/checksum.rs` (hashing the file stays in Rust).
- `blood/edm-core/files/disguise.blood`: `program_in`, `disguised` and tests
  ported from `disguise.rs` (reading the file's head stays in Rust).
- `blood/edm-core/files/motw.blood`: `zone_text`, `quarantine_text` and tests
  ported from `motw.rs` (writing the stream or attribute stays in Rust).
- `blood/edm-core/files/family.blood`: `same_family`, `same_path` and tests
  ported from `queue/family.rs`.
- `blood/edm-core/files/paths.blood`: disk names and path helpers `journal`,
  `secrets`, `quota`, `recheck_at`, `unreadable`, with tests ported from
  `paths.rs` (moving or deleting folders stays in Rust).
- `blood/edm-core/stream/stream.blood`: `Kind`, `Quality`, `Key`, `Variant`,
  `PROTECTED`, `kind_of`, `attributes`, `attribute`, `container_of_head`,
  `is_live`, `target_duration`, `protected_key`, `iv_for`, `speaks`,
  `picture_only`, `audio_uri`, `ungrouped_audio_uri`, `beyond_dm`, `pick`
  with tests ported from `stream.rs`, `stream/master.rs`,
  `stream/tags.rs` and `stream/reddit_tests.rs` (address join, playlist
  parsing and decryption stay in Rust).
- `blood/edm-core/stream/dash.blood`: `Piece`, `Lock`, `Medium`, `Track`, `Seam`,
  `Indexed`, `Text`, `Plan`, `Plan.signature`, `playing_time`,
  `iso_seconds`, `fill`, `byte_range`, `Fits`, `fits`, `joins`,
  `live_window`, `heaviest`, `cut`, `keep_periods` with tests ported from
  `dash.rs`, `dash/codecs.rs`, `dash/periods.rs` and `dash/pieces.rs`
  (XML reading, URL join and DASH downloading stay in Rust).
- `blood/edm-core/queue/saved.blood`: `is_object`, `format_of` with tests ported
  from `saved.rs` (JSON read and write stay in Rust).
- `blood/edm-core/files/metalink.blood`: `is_metalink`, `local_name`, `rank_of`,
  `usable`, `hash_from`, `strongest` with tests ported from `metalink.rs`
  (XML reading stays in Rust).
- `blood/edm-core/net/webdav.blood`: `is_webdav`, `as_web` and `scheme_of`
  (`webdav://`, `davs://`, `dav://`, `webdavs://` over `http://`/`https://`)
  with `webdav_tests.blood` ported from `webdav.rs`. Fully self-contained,
  no external deps.
- `blood/edm-core/net/lookalike.blood`: `Script`, `script_of`, `is_lookalike_latin`,
  `label_disguised` and `written_host` with `lookalike_tests.blood` ported from
  `lookalike.rs`. The IDNA/Punycode `xn--` conversion and full URL parsing
  (`lookalike_host`, `honest`) stay with the Rust layer until Phase 3.
- `blood/edm-core/queue/queue.blood`: `Row`, `AddOptions`, `MAIN_QUEUE`,
  `RECHECK_QUEUE`, `Hold`, `ALL`, `queue_names`, `adopted`, `delete_due_in`,
  `forgettable`, `moved_to`, `differs`, `has_sign_in`, `shown_url`, `redacted`,
  `apply_options`, `base_of` and `web_scheme` with `queue_tests.blood` ported
  from `queue.rs` and `queue/{adopt,edit,files,forget,inspect,journal,list,
  persist,query,queues,rare,settings,slots}.rs`. The runner, JSON, file I/O,
  URL host normalization, header filtering and the queue runner stay in Rust.
  Fixed: `base_of` FNV-1a now wraps (`wrapping_mul`), `differs` compares both
  validator and length only when both sides know them, and `apply_options`
  clones `post` before moving it.

UI layout file added:

- `blood/edm-core/layout/layout.blood` and `layout_tests.blood`.

UI shell added:

- `blood/edm-ui/edm/ui/main.blood` (main window, Add URL), `sheets.blood`
  (Options, Scheduler, About), `palette.blood`, `icon.blood`, and
  `main_tests.blood`.

Expected: 187 core tests + 16 UI tests passed, check ok, 0 lint findings.

## Phase 2 — completion boundary

All Phase 2 pure rules portable without file I/O, network sockets, mutable
globals (`static`) or crypto are ported to Blood and verified (`blood test`/
`check`/`lint` clean). The remaining Phase 2 items
are marked `[~]` in `docs/gaps.md`: their pure logic can port, but file I/O,
sockets, platform calls, crypto (SHA-256/AES/base64/IDNA) and `static` globals
stay in Rust behind the C ABI until Phase 3.

What Phase 3 can use of Blood 0.0.25 is under "Phase 3 — capability boundary".

## 4. Parity checks and benchmark verification

### Differential parity before wiring

```sh
./scripts/blood-parity.sh
```

It builds the C library and has `crates/edm-core/src/blood_parity.rs` compare
its `edm_plan`, `edm_pieces`, `edm_state_settled`, `edm_state_clearable`
and WebDAV address answers with this crate's own, over sizes around every boundary (0, one
`MIN_SEGMENT`, 20 MB, the piece cap, `u64::MAX`, unknown), 0 to 65 connections
and beyond, resumable and not. State transitions have no single Rust function
to compare with (they live in `queue/actions.rs`, `adopt.rs` and `runner.rs`),
so `queue/state_tests.blood` alone covers them.

The rules that read and write text share one export, `edm_text`, numbered by
`Rule` in `crates/edm-core/src/blood.rs`. Each is compared over the same list of
names, titles, replies, digests and times, with letters of two to four bytes and
white space other than a plain space among them. Of HLS and DASH, what is wired is
the kind of an address, the container of a first piece, live and target duration,
protected keys, picture-only codecs, the sound rendition, codec fits, template
filling, byte ranges, durations and the live window. Ported to Blood but not
called yet: sound languages (`speaks` lives in `edm-media`), the DASH period and
plan rules, seams, progress, the plan record, the queue and saved rows (what is
left there holds state or reads JSON and addresses as the `serde_json` and `url`
crates do, which the Blood versions of `shown_url` and `format_of` do not),
quotas, paths, checksum lists and layout.

### Benchmark suite

`bench/compare.mjs` judges a results folder against the frozen reference A
baseline (`bench/reference-a-baseline.json`). It does not compare two EDM
builds against each other.

Once the Blood downloader is wired behind the ABI:

1. Build the app with the Blood core and run the benchmark harness:

```sh
node bench/bench.mjs
```

   The harness writes results under `bench/results/<folder>/` and prints the
   folder it used.

2. Judge the new results against the frozen floors:

```sh
node bench/compare.mjs <results-folder>
```

   Exit status `0` means every judged parameter is better than reference A's
   floor. `1` means a parameter is worse, a file was not whole, or a
   machine-bound scenario has no `ceiling` result. `2` means the baseline was
   changed or there is nothing to judge.

3. For a machine-bound scenario, run the ceiling case on the same computer
   first so time floors scale by the measured ceiling:

```sh
node bench/bench.mjs ceiling
```

4. Compare against the last accepted Blood-core build, not only the frozen
   baseline:

```sh
node bench/against-last.mjs
```

5. Required parity gates before replacing a Rust path:
   - every scenario's files are whole (`whole == dmRuns`);
   - `compare.mjs` reports no `WORSE` row;
   - `bench/against-last.mjs` shows the Blood core within the run spread of
     the Rust core it replaces;
   - memory and CPU stay within the gaps baseline;
   - pause/resume, crash/resume ledgers and proxy/auth scenarios pass their
     existing tests.

Never edit `bench/reference-a-baseline.json`; it is hash-pinned in
`bench/compare.mjs`.

## Phase 3 — capability boundary (Blood 0.0.25)

The C ABI plan/pieces exports are complete (`edm_plan`, `edm_pieces`; header
generated by `blood build --emit-header`). The live downloader is not ported.

Blood 0.0.25 does ship what it needs: an HTTP client with streamed bodies
(`pkg/http`), TLS (`pkg/tls`) and SHA-256 (`std.crypto.Sha256`). An earlier
version of this page said it did not. What stands in the way:

- Blood's README calls its cryptography and TLS unaudited: "Do not use them in
  production". Moving HTTPS there would lower EDM's security.
- The package index shows no HTTP proxy or SOCKS support, which EDM has.
- None of it has been tried with EDM: ranges, redirects, speed and memory are
  unmeasured.

What `edm.core.abi` builds to, tried from an Apple silicon Mac:

| Target | Static library | Dynamic library |
| --- | --- | --- |
| macOS, Apple silicon | yes | yes |
| macOS, Intel | refused by Blood | yes |
| Linux x86_64 | not finished: no `llvm-ar` on this Mac | not finished: no linker on this Mac |
| Windows x86_64 | refused by Blood | not finished: no linker on this Mac |
| Android arm64 | refused by Blood | yes |
| Android x86_64 (the emulator) | target unknown to Blood | target unknown to Blood |

Android armv7 was not tried. The `blood` feature must therefore stay off by
default: it cannot be built for every system EDM ships on.

So sockets, TLS and proxies stay in Rust, which hands bytes to the Blood core,
until the maintainer decides otherwise (question 1 below).

## 5. Open questions for review

1. Should `edm-net` be ported with `edm-core` or kept behind the Rust network
   stack longer, given that Blood's TLS/crypto are marked pre-alpha and
   unaudited?
2. Should the ABI expose only the plan/state functions in Phase 2, or also a
   1-connection download handle to prove the callback and error paths early?
3. Should `edm-connector` move to Blood before or after the ranged downloader
   reaches parity?

- 2026-12-28: added `blood/edm-core/net/ftp.blood` with `is_ftp`, `reply_code`,
  `epsv_port`, `pasv_port`, `number_in` and `ftp_tests.blood`. FTP listing,
  target and session rules stay in Rust until Phase 3.
- 2026-12-28: extended `blood/edm-core/net/ftp.blood` with `Listed`, `parse_mlsd`,
  `parse_list` (pure FTP listing parsers) and a ported test; 188 core tests
  pass, `blood check` and `blood lint` (0 findings) clean.
- 2026-12-28: added `last_path_segment` to `blood/edm-core/net/probe.blood` plus
  `probe_tests.blood`; 189 core tests pass, `blood check`/`lint` clean.
- 2026-12-28: marked Phase 4 items `[~]` in `docs/gaps.md` (pure parts ported,
  runtime blocked on Phase 3 capabilities).
- 2026-12-28: marked Phase 5 items `[~]`/`[x]` in `docs/gaps.md` (switch and
  parity fixtures blocked on Phase 3; "keep" decisions recorded as done).
- 2026-12-28: marked Phase 6 items `[~]` in `docs/gaps.md` (UI wire-up blocked
  on Phase 5; screenshot comparison stays a human-QA gate).
- 2026-12-29, Rust-to-Blood migration (task 10, subtitle rules): added
  `blood/edm-core/stream/timestamp_tests.blood`, `plain_tests.blood` and
  `iso639_2_tests.blood` ported from `crates/edm-media/src/subtitles.rs`, and
  replaced the stub `parse_vtt.blood` with the WebVTT reader plus
  `parse_vtt_tests.blood` (empty text, a lone `-->`, `é-->é`, newlines-only,
  two leading byte-order marks, and two cues with one start keep their order).
  Blood only; no connection to Rust yet. Checked: `cd blood/edm-core && blood
  test` (265 passed), `blood check` (ok), `blood lint` (0 findings). No Rust
  crate, extension file or baseline was changed.

- 2026-12-29, Rust-to-Blood migration (task 21, Options page list and saving).
  **Correction, same day:** nothing is saved yet, because each name is sent with a space before it;
  mended the same day (see `docs/current.md`). What was written then:
  wired settings read/write through the bridge in `blood/edm-ui`: added
  `State.settings_loaded`, `State.options_search`, `PendingOrder.Settings`,
  `State.hear_settings`, `State.settings_text`, and `Msg.OptionsSearchChanged`.
  Added `menu_bar` to `GeneralSettings` and the bridge's read/write format.
  Made "Find a setting" search filter the page list. General settings now
  persist (menu bar, at sign-in, on close, duplicate). Checked: `blood check`
  (ok), `blood lint` (0 new findings), `blood test` (409 passed, 0 failed),
  `cargo build -p edm-window-abi -p edm-shell` (ok). No Rust crate deleted.
