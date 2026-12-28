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
## Step-by-step guide: how to do the migration

Follow this guide from top to bottom. It is written so that any person or any
LLM can do it. You do not need to know the whole project.

**What we are doing.** EDM is written in Rust. We copy one small rule at a time
into Blood, let Rust call the Blood copy, and check that both give the same
answer. The old Rust code stays, so nothing can break.

### 1. Seven rules you must not break

1. Do **one task** from the task list, then stop and commit. Never two at once.
2. Never delete the Rust version of a rule. Rename it to `<name>_in_rust`.
3. Never change a test to make it pass. If Blood and Rust differ, Blood is wrong.
4. Never port code that uses the network, files, passwords, the clock or threads.
5. Never port code that calls `url::Url::parse`. Blood cannot read addresses the
   same way (see section 6).
6. Never touch `extension/`, `edm-catcher`, `edm-safari` or `edm-protocol`.
7. Never `git push`. Do not add "Co-Authored-By" or "Generated with" lines.

If you are stuck after three tries: undo your own edits to the files you
changed, write what went wrong under the task, and go to the next task.

### 2. Set up (once)

Run everything from the repository's top folder.

```sh
export PATH="$HOME/.blood/bin:$PATH"
export CARGO_TARGET_DIR="$HOME/.cache/cargo-target"
git status --short        # must print nothing
df -h .                   # needs about 5 GB free
(cd blood/edm-core && blood test | tail -n 2)   # must say failed=0
./scripts/blood-parity.sh | tail -n 3           # must say "test result: ok"
```

If one of these fails before you changed anything, stop and report it.

### 3. The files you will edit

| Short name | File | What it holds |
| --- | --- | --- |
| RULE | `blood/edm-core/<folder>/<name>.blood` | the rule in Blood |
| RULE TEST | `blood/edm-core/<folder>/<name>_tests.blood` | its Blood tests |
| DOOR | `blood/edm-core/abi/abi.blood` | what Rust can call |
| CALLER | `crates/edm-core/src/blood.rs` | Rust code that calls the DOOR |
| OLD | `crates/edm-core/src/<name>.rs` | the old Rust rule |
| CHECK | `crates/edm-core/src/blood_parity.rs` | compares Blood with Rust |

The way a call goes: OLD → CALLER → DOOR → RULE. CHECK compares RULE with OLD.

### 4. Recipe A: a rule that takes text

Use this when the rule takes one or two texts and answers yes/no, a text or a
number. The example is task 1, `one_folder`. These exact edits were tried on
2026-12-28 and passed every check.

**Step 1. Make sure the rule is in Blood.** For task 1 it already is:
`blood/edm-core/files/category.blood`. If not, do recipe C first.

**Step 2. DOOR.** Every text rule has a number. 1 to 32 are used, so
`one_folder` gets 33, and each later rule gets the next number. Just above the
comment `/// An ISO 8601 duration in seconds`, add:

```blood
/// The rules on saved names, 33 and up.
fn saved_answer(rule: u32, a: str, _b: str) -> Option<str> {
    match rule {
        33u32 => yes(edm.core.category.one_folder(a))
        _ => Option.None
    }
}
```

In the function `text_rule`, change the last `else` from this:

```blood
        } else {
            stream_answer(rule, first, second)
        }
```

to this:

```blood
        } else if rule <= 32 {
            stream_answer(rule, first, second)
        } else {
            saved_answer(rule, first, second)
        }
```

You do this only once. For later rules, add one line to `saved_answer`:

| The rule answers | Write |
| --- | --- |
| yes or no | `34u32 => yes(edm.core.x.f(a))` |
| a text | `34u32 => Option.Some(edm.core.x.f(a))` |
| a text or nothing | `34u32 => edm.core.x.f(a)` |
| a number | `34u32 => Option.Some("${edm.core.x.f(a)}")` |

**Step 3. CALLER.** Add the name at the **end** of `enum Rule`. The place in the
list is the number, so never add it in the middle:

```rust
    LedgerDone,
    OneFolder,
}
```

Above `pub(crate) fn is_ftp`, add:

```rust
pub(crate) fn one_folder(name: &str) -> bool {
    // Windows also refuses names it cannot make; the Blood rule does not know the system.
    yes(Rule::OneFolder, name, "")
        && (!cfg!(windows) || crate::category::portable_folder(name).is_ok())
}
```

For later rules use the helper that fits:

| The rule answers | Write |
| --- | --- |
| yes or no | `yes(Rule::X, a, b)` |
| a text | `text(Rule::X, a, b).unwrap_or_default()` |
| a text or nothing | `text(Rule::X, a, b)` |
| a number or nothing | `number(Rule::X, a)` |

If the old Rust rule has `cfg!(windows)` or `cfg!(target_os = ...)` in it, keep
that part in the CALLER, as above. The check runs on a Mac and cannot see a
mistake there.

**Step 4. OLD.** In `crates/edm-core/src/category.rs`, put a small new function
in front of the old one. The old body does not change:

```rust
pub fn one_folder(name: &str) -> bool {
    #[cfg(feature = "blood")]
    return crate::blood::one_folder(name);
    #[cfg(not(feature = "blood"))]
    one_folder_in_rust(name)
}

#[cfg_attr(feature = "blood", allow(dead_code))]
pub(crate) fn one_folder_in_rust(name: &str) -> bool {
    // ... the old body, unchanged ...
}
```

**Step 5. CHECK.** In `text_rules_agree`, add the rule above the line that
starts with `_ =>`:

```rust
            33 => yes(category::one_folder_in_rust(a)),
```

and add its number to the loop near the end of the same function:

```rust
        for rule in (1..=19).chain([33]) {
```

The next rule makes it `.chain([33, 34])`. If your rule reads a special kind of
text (JSON, a number, an address), also add 5 to 10 such texts to the `LINES`
list, good and broken ones.

**Step 6.** Run the checks in section 7.

### 5. Recipe B: a rule that takes only numbers

The example is task 2, `left_unwritten`. Also tried and passing.

**DOOR**, at the end of the file:

```blood
/// The bytes an attempt read and did not write.
@export("edm_left_unwritten")
pub fn left_unwritten(received: u64, written: u64, handed_on: u64) -> u64 {
    edm.core.unwritten.left_unwritten(received, written, handed_on)
}
```

**CALLER**, one line inside `extern "C" { ... }`, and one function at the end:

```rust
    fn edm_left_unwritten(received: u64, written: u64, handed_on: u64) -> u64;
```

```rust
pub(crate) fn left_unwritten(received: u64, written: u64, handed_on: u64) -> u64 {
    // SAFETY: takes and returns plain numbers.
    unsafe { edm_left_unwritten(received, written, handed_on) }
}
```

**OLD**, `crates/edm-core/src/download/unwritten.rs`: the same as recipe A
step 4, keeping `pub(super)` on the first function. The CHECK must be able to
see the file, so in `crates/edm-core/src/download.rs` change `mod unwritten;`
to `pub(crate) mod unwritten;`.

**CHECK**, one line above `type Asks`:

```rust
type LeftUnwritten = unsafe extern "C" fn(u64, u64, u64) -> u64;
```

and, just above the line `text_rules_agree(rule);`:

```rust
    // SAFETY: as above.
    let left_unwritten = unsafe {
        std::mem::transmute::<*mut c_void, LeftUnwritten>(symbol(library, "edm_left_unwritten"))
    };
    let some = [0, 1, 4096, 1 << 20, u64::MAX - 1, u64::MAX];
    for a in some {
        for b in some {
            for c in some {
                // SAFETY: takes and returns plain numbers.
                let blood = unsafe { left_unwritten(a, b, c) };
                let rust = download::unwritten::left_unwritten_in_rust(a, b, c);
                assert_eq!(blood, rust, "left_unwritten: {a}, {b}, {c}");
            }
        }
    }
```

Always test `0`, `1` and `u64::MAX`.

### 6. Recipe C: write a new rule in Blood

1. Open `blood/edm-core/net/webdav.blood` and `webdav_tests.blood`. They are
   small and complete. Copy their shape.
2. Make `blood/edm-core/<folder>/<name>.blood`. Start with the same four
   licence lines, then `namespace edm.core.<name>`.
3. Translate the Rust function line by line. Do not improve it.
4. Make `<name>_tests.blood` with `namespace edm.core.<name>_tests`. Copy
   **every** Rust test of that function:

   ```blood
   test "a short sentence saying what is true" {
       assert edm.core.webdav.is_webdav("dav://nas.local/a.zip")
   }
   ```

5. Run `(cd blood/edm-core && blood test | tail -n 5)` until it says `failed=0`.

Rust to Blood, the parts that go wrong most:

| Rust | Blood |
| --- | --- |
| `x as u64` | `x.to_u64()` |
| `let mut x = 1u64;` | `let x = 1u64` (can be changed; no `;`) |
| `Some(x)` / `None` | `Option.Some(x)` / `Option.None` |
| `let v = f()?;` | `let v = f() ?? return Option.None` |
| `let Some(v) = f() else { continue };` | `let v = f() ?? continue` |
| `format!("{x} b")` | `"${x} b"` |
| `s.to_string()` | `s.clone()` |
| `s.trim()` | `edm.core.space.trim(s)` (Blood's own `.trim()` knows only ASCII) |
| `s.as_bytes()` | `std.bytes.of_str(s)` |
| `String::from_utf8_lossy(b)` | `std.text.from_utf8_lossy(b)` |
| `text.parse::<u64>().ok()` | `std.num.parse_u64(text)`; test `"+5"`, `""` and `" 5"` |
| `'a'` | its number, `97` |
| `fn f` used in one file only | `priv fn f` |
| ignore an answer | `let _ = f()` |
| `static` that changes | not possible: leave that rule in Rust |

- Never cut a text in the middle of a letter such as `é`; Blood stops the program.
- `if` / `else` that gives an `Option` needs its type written:
  `let x: Option<str> = if ... { ... } else { Option.None }`.
- To learn more: `blood guide <topic>`, and the files in
  `~/.blood/toolchains/v0.0.25/share/skill/references/`.

**These rules are in Blood but do NOT answer as Rust does. Do not wire them:**

| Rule | Where it differs |
| --- | --- |
| `category.host_of` | `ftp:/h`, `127.1`, hosts such as `münchen.de` |
| `family.same_family`, `family.same_path` | addresses with a space in front |
| `queue.shown_url` | `EXAMPLE.com` is not made lower-case |
| `motw.zone_text` | `..` in a path, spaces, `127.1` |
| `saved.format_of` | broken JSON (`{"format":1,`), `1.0`, the same key twice |

The first four need Rust's address reader and the last needs its JSON reader.
In this document `[x]` beside them means "written in Blood", not "same as Rust".

### 7. Checks (after every task)

Run all of them. Every one must pass before you commit.

```sh
(cd blood/edm-core && blood check | tail -n 2 && blood lint | tail -n 2 && blood test | tail -n 2)
./scripts/blood-parity.sh | tail -n 20
cargo test --quiet -p edm-core --lib | tail -n 5
cargo test --quiet -p edm-core --lib --features blood | tail -n 5
cargo clippy --quiet -p edm-core --all-targets -- -D warnings
cargo clippy --quiet -p edm-core --all-targets --features blood -- -D warnings
cargo fmt --all
```

Good results look like this: `ok: check`, `ok: 0 lint findings`, `failed=0`,
`test result: ok`, and nothing at all from `clippy`. If you changed `crates/`,
also run `python3 scripts/human-qa.py` where a window can open; if it cannot,
write "human-QA not run" in the commit message.

| What you see | What to do |
| --- | --- |
| `rule 33, "x", "": Blood ..., Rust ...` | The Blood rule is wrong for the text `x`. Fix RULE and add that text to RULE TEST. |
| Every text of one rule is wrong | The number differs between DOOR, CALLER and CHECK. |
| `edm_... is not exported` | The `@export("edm_...")` line is missing or misspelled in DOOR. |
| `the Blood core refused a text rule` | The rule was given bytes that are not text. See task 4. |
| `function ... is private` | Put `pub(crate)` on that Rust function or `mod`. |
| `moved_read_param` in Blood | Write `.clone()` after the name it complains about. |
| `is not bound` in Blood | Wrong name. Check the `namespace` line of the file you call. |
| `is never used` | The `cfg_attr` line of recipe A step 4 is missing. |
| `no space left on device` | Run `cargo clean`, then start the check again. |
| `the_queue_takes_a_magnet...` fails | Run `cargo build -p edm-core --example own_program` once. |

### 8. Finish the task

1. Tick the task below: `[ ]` becomes `[x]`.
2. Add the rule to the list at the top of `docs/blood-migration.md`.
3. Add one dated line at the end of `docs/current.md`.
4. Commit only your files, on this computer only:

   ```sh
   git fetch --quiet && git rebase --autostash origin/main
   git add blood crates docs
   git commit -m "feat(core): run <rule> in Blood"
   ```

   If the rebase reports a conflict, run `git rebase --abort` and tell the
   maintainer.

### 9. Task list

Do them in this order.

**Part 1. Connect rules that are already in Blood**

All six were tried on 2026-12-28 with the edits written here, and Blood and Rust
agreed. Use the rule numbers in order: 33, 34, 35, 36, 37.

- [x] **Task 1.** `one_folder`: recipe A, copy it exactly.
- [x] **Task 2.** `left_unwritten`: recipe B, copy it exactly.
- [x] **Task 3.** `quarantine_text` in `motw.rs`: recipe A. It takes a number, so
  send it as text. DOOR:

  ```blood
          34u32 => {
              let seconds = std.num.parse_u64(a) ?? return Option.None
              Option.Some(edm.core.motw.quarantine_text(seconds))
          }
  ```

  CALLER: `text(Rule::QuarantineText, &seconds.to_string(), "").unwrap_or_default()`.
  CHECK: `34 => a.parse().ok().map(crate::motw::quarantine_text_in_rust),` and add
  `"0"`, `"1700000000"` and `"18446744073709551615"` to `LINES`.
- [x] **Task 4.** `is_object` in `saved.rs`: recipe A, but it takes bytes that may
  not be text. In DOOR do not use `saved_answer`. Change `if rule == 21u32 {` to
  `if rule == 21u32 || rule == 35u32 {`, and begin `bytes_answer` with
  `if rule == 35u32 { return yes(edm.core.saved.is_object(a)) }`.
  CALLER: `answer(Rule::IsObject, json, "").is_some()`.
  CHECK: `35 => yes(crate::saved::is_object_in_rust(a.as_bytes())),`.
- [x] **Task 5.** `written_host` in `lookalike.rs`: recipe A, number 36, "a text or nothing".
  The new front function returns `Option<String>`, since Blood makes a new text;
  the `_in_rust` one keeps `Option<&str>` and the front adds `.map(str::to_string)`.
  Then fix the one place that uses it, `lookalike_host`, in the same file.
- [x] **Task 6.** `rank_of` in `metalink.rs`. Do these in order:
  1. In `blood/edm-core/net/metalink.blood`, change `-9223372036854774800` to
     `-9223372036854774807`. The old number is a small mistake: it gives a wrong
     answer for the six numbers from `-9223372036854774801` to `-9223372036854774806`.
  2. Split the Rust function. `rank_of(tag)` keeps reading the two attributes,
     each with `.unwrap_or_default()`, so a missing one becomes `""`. The rest
     moves to `rank_from_in_rust(priority: &str, preference: &str) -> i64`.
     `rank_of` then switches between Blood and Rust as in recipe A step 4.
     Make `UNRANKED` `pub(crate)`.
  3. DOOR (rename `_b` to `b` in `saved_answer`):
     `37u32 => Option.Some("${edm.core.metalink.rank_of(Option.Some(a.clone()), Option.Some(b.clone()))}")`
  4. CALLER:
     `text(Rule::RankFrom, priority, preference).and_then(|r| r.parse().ok()).unwrap_or(crate::metalink::UNRANKED)`
  5. CHECK: `37 => Some(metalink::rank_from_in_rust(a, b).to_string()),`. Change
     `18 => LINES.iter()` to `18 | 37 => LINES.iter()`, so that both texts vary, and
     add `"+5"`, `"-3"`, `"-9223372036854774801"` and `"-9223372036854775808"` to
     `LINES`.

**Part 2. Write new rules in Blood, then connect them**

- [x] **Task 7.** `key_of` in `clicknload.rs`: recipe C as `net/clicknload.blood`,
  then recipe A. Answer the key as 32 lower-case hex letters. Keep the three
  error messages word for word: answer `"!"` and the message for an error. Rust
  accepts `+1` as a pair of hex letters, so Blood must too.

**Part 3. Write new rules in Blood only**

These live in crates below `edm-core`, which have no way to call Blood yet. Do
recipe C only, and **do not** connect them. Only the Blood line of section 7 is
needed.

- [x] **Task 8.** `encode` and `decode` in `crates/edm-net/src/hex.rs` →
  `text/hex.blood`.
- [x] **Task 9.** `is_id` and `is_inside` in `crates/edm-connector/src/manifest.rs` →
  `files/manifest.blood`.
- [~] **Task 10.** `timestamp`, then `plain`, then `iso639_2`, then `parse_vtt` in
  `crates/edm-media/src/subtitles.rs` → `stream/subtitles.blood`. One commit each.
  (Not done: `parse_vtt` is a stub returning an empty list, and none of the four has
  a `_tests.blood`.)
- [x] **Task 11.** `headers_from_text` and `headers_as_text` in
  `crates/edm-net/src/cookies.rs` → `net/headers.blood`.

**Part 4. Join the Blood window to the real engine**

`blood/edm-ui` draws the window but shows made-up rows. These tasks are harder;
use a stronger model or a person if tasks 1 to 7 were difficult. The plan below
has been designed but not built; only the Blood loop of task 16 was tried.
Never test with your own downloads: set `EDM_HOME` to a new empty folder.

- [x] **Task 12.** Make an empty crate `crates/edm-window-abi`. Copy the
  `[package]` shape of `crates/edm-gpui/Cargo.toml` (same version and licence,
  `publish = false`), with `crate-type = ["cdylib", "lib"]`. It may use only
  `edm-core`, `edm-shell` and `edm-desktop-base`. Tell the layer check in
  `tooling/xtask/src/layers.rs`, beside `"edm-gpui"`:

  ```rust
            "edm-window-abi" => (&["edm-core", "edm-desktop-base", "edm-shell"], true, false),
  ```

  Done when `cargo build -p edm-window-abi` and `cargo xtask layers` pass.
- [~] **Task 13.** Add `edm_window_open() -> i32` and `edm_window_close()`. Follow
  `run_app` and `boot_and_run` in `crates/edm-gpui/src/lib.rs`, in this order:
  `shell::orders`, `boot::claim`, `wakes::pair`, `boot::start`, `i18n::set`,
  `signals::on_session_end`. Then run `headless::run(backend.clone(), None, &woken)`
  on its own thread. Keep the lock from `boot::claim` until close. For the
  clipboard and notifications, copy `crates/edm-gpui/src/platform/services.rs`.
  Close sets `signals::SIGNALLED` to true, sends `Wake::Now` and waits for the
  thread. Do **not** call `register::ensure_and_say` or `login_item.follow`:
  they change the person's browsers and login items.
  Return 0 for started, 1 for "another EDM runs", 2 for failed. Wrap the body of
  every exported function in `std::panic::catch_unwind`: a Rust panic must never
  reach Blood. Done when a test opens and closes it twice in an empty home.
  (Not done: the clipboard and notifications in `src/services.rs` do nothing.)
- [x] **Task 14.** Add `edm_window_rows(out, room) -> i64`. It writes one line for
  each download, with a tab between the parts:
  `id, state (0-5), name, size, going, time left, done (0-1000), kind, ranges`. The state
  numbers are those of `kind` in `crates/edm-core/src/blood.rs`. Read
  `backend.snapshot()`, call the same `rows::set_*` functions as
  `crates/edm-gpui/src/window/list/refresh.rs`, and take the words from
  `rows::status_of` and `rows::size_of`. Replace tabs, line breaks and other
  control characters in a name with a space. Return the length needed; write
  nothing if `room` is too small. Done when a test reads back a name with a tab
  in it, and a too-small buffer.
- [x] **Task 15.** Add `edm_window_add(text, len) -> i32` (`backend.add`) and
  `edm_window_act(id, what) -> i32`: 1 pause, 2 resume, 3 retry,
  4 `start_outside_schedule`, 5 `remove`, 6 open the file (`shell::open_file`).
  Return 0 for done and 1 for refused, also for an unknown id or number.
- [x] **Task 16.** Join the Blood side, in `blood/edm-ui/edm/ui/main.blood`. In
  `package.blood` name the library under `ffi`. Replace `sample_downloads()` in
  `main` with rows read from the library, four times a second. This loop was
  tried and works:

  ```blood
  extern service Lib {
      fn rows(mut out: [u8]) -> i64 = "edm_window_rows"
      fn add(text: [u8]) -> i32 = "edm_window_add"
  }

  @derive(Copy, Eq) pub enum Win { Main }

  pub fn main() -> u8 {
      provide { ui.WindowHost, Lib } {
          let s = State {}
          let r = ui.app.Runner.open<Win, Msg>()
          defer r.close()
          while r.next(mut s, { _s, mut sh =>
              sh.window(.Main, "EDM", 900.0, 600.0)
              sh.every("tick", std.time.millis(250i64), Msg.Tick)
          }, draw, on) {
              // read the rows here, and send what the person clicked
          }
          if r.open_error_count() > 0u64 { 2u8 } else { 0u8 }
      }
  }
  ```

  Here `draw` takes `(WinId, State, mut ui.View<Msg>)`, and `Msg` also needs
  `Clone` and `Storable` in its `@derive`. The function `on` cannot call the
  library, so it saves each order in a list in `State`, and the loop sends the
  list and empties it. Keep every test in `main_tests.blood` as it is. Build with
  `MACOSX_DEPLOYMENT_TARGET=15.0`.
  Done when, in an empty home, a link added in the Blood window downloads,
  pauses, resumes and can be removed.
- [~] **Task 17.** Make the Blood window look and work as the GPUI one. Done so far:
  the main window, the toolbar's and the limiter's menus, the side panel, and
  Properties (drawn inside the main window). The rest is tasks 18 to 31.

**Part 5. Finish the Blood window** (written down 2026-12-28)

One task, one commit, in this order. The maintainer's rule: it must look **and work**
exactly like the GPUI window. A button that is drawn but does nothing is not done.

How to do any of them:

1. Read the GPUI file named in the task, then `docs/current.md` on the same subject.
   Copy its words, order, sizes and rules; do not invent any.
2. The Blood window is `blood/edm-ui/edm/ui/`: `main.blood` (state `State`, messages
   `Msg`, `on`, `draw`, the loop in `main`), `sheets.blood` (Options, Scheduler, About,
   pop-up choices), `properties.blood` (the best example to copy: it is told values,
   edits them, saves only what changed), `palette.blood`, `icon.blood`.
3. `on` cannot call Rust. It pushes a `PendingOrder`, and the loop in `main` sends it.
4. The Rust side is `crates/edm-window-abi/src/` (`lib.rs`, `services.rs`,
   `properties.rs`). Reuse `edm-shell` and `edm-desktop-base`; do not write a rule
   twice. Text crosses as lines of `name<TAB>value`. Test it in `tests/bridge.rs`.
   Never call `register::ensure_and_say` or `login_item.follow` from it.
5. Add tests at the end of `main_tests.blood`; never change one already there.
   If Blood and Rust differ, Blood is wrong.

Checks for this part, from the repository's root. Never run two `blood` commands at once:

```sh
export PATH="$HOME/.blood/bin:$PATH" CARGO_TARGET_DIR="$HOME/.cache/cargo-target" MACOSX_DEPLOYMENT_TARGET=15.0
cargo test --quiet -p edm-window-abi && cargo clippy --quiet -p edm-window-abi --all-targets -- -D warnings
cargo build --quiet -p edm-window-abi -p edm-gpui
mkdir -p blood/edm-ui/cargo-debug /tmp/edm-compare   # cargo-debug is not in git
cp ~/.cache/cargo-target/debug/libedm_window_abi.dylib blood/edm-ui/cargo-debug/
(cd blood/edm-ui && blood check && blood lint && blood test | tail -n 2)
(cd blood/edm-ui && blood build edm.ui.main -o /tmp/edm-compare/edm-ui)
python3 scripts/blood-window-compare.py /tmp/edm-compare/edm-ui /tmp/edm-compare
cargo fmt --all
```

Forget the `cp` and the window runs the old Rust code. The last script writes `gpui.png`
and `blood.png`: look at both. `file.properties 6` after it opens GPUI's Properties of
the failed download first. To picture a Blood state, build a copy that starts in it, then
put the source back.

Blood facts that cost time: `match` has no ranges; there is no `panic`, so in a test
write `else { assert false; return }`; a parameter that is kept needs `move`;
`Cmds.items` is private, use `cmds.pop()`; a key binding must be inside the overlay it
belongs to; `blood show <full name>` prints any library definition, `ui.app.*` too.

- [ ] **Task 18. Properties, Options, Scheduler and About as windows of their own.** GPUI
  opens each as a separate system window; Blood draws them inside the main one, where a
  finished download's Properties has to be scrolled. Blood can open more windows: this was
  read in its library, not tried yet. Plan:
  - Add `Sheet { which }` to `Win`, and in `main` declare one `sh.window_with(...)` for
    each open sheet, with `sh.on_close(...)` straight after it. `draw` in the loop already
    gets the window's id.
  - Several can be open at once, so replace `State.sheet` in that mode by a list, and make
    Close, Cancel and Escape name the window they shut. Pop-up choices (`Pick`) must be
    drawn in the window they were pressed in.
  - Keep today's drawing inside the main window as the default (`State.apart = false`):
    the tests and the phone layout use it. `main` sets `apart` to true.
  - Sizes: Properties 560 wide and as tall as its content (`widgets/fit.rs`), Options
    `WIDTH` by `HEIGHT` of `options.rs` and never under 360 by 420, Scheduler 720 by 520.
    A standard Blood window cannot be resized by us later, but raising its `min` makes it
    grow on macOS and Windows; use that when the SHA-256 lines arrive.
  - Check: which window a `cmds.focus` sent from the timer goes to (Properties must
    open with the keyboard in its field), closing the main window with another open, and
    asking for a window already open (GPUI brings it to the front).
- [ ] **Task 19. Small differences in Properties** (`dialogs/properties.rs`): the eye button
  that shows the password; the box borders are brighter than GPUI's; the focused field has
  no ring; lines are closer together (GPUI steps 29 points a line, Blood about 23.5).
  GPUI can also have Properties open for several downloads, each 24 points further
  down and across; Blood holds one, and opening another loses what was typed. The SHA-256
  text cannot be selected, and the password field has no Undo.
- [ ] **Task 20. Right-click menu of a row.** Groups and order: `ROW` in
  `window/reach.rs`; words: `window/rowmenu.rs`; what applies:
  `edm_shell::app::commands::applies`. An item that does not apply is greyed, a group with
  nothing to offer is left out, and "Delete file after" is added when there is a file.
  Properties is its last item. First check that a right press reaches Blood (`.Down
  { button, .. }`, `button is .Right`). It opens at the pointer and stays on screen.
- [ ] **Task 21. Options: the page list and saving.** GPUI's pages, in order: General,
  Browser, Folders, Downloads, Advanced, Connectors, Sign-ins (`TABS` in
  `edm-desktop-base/src/view/options.rs`). Draw the list, the switching and the "Find a
  setting" search (`options/pagelist.rs`), and give the bridge a read and a write of the
  settings through `Backend::settings` and `Backend::set_settings_from`. Each change is in
  force as it is made (`options/instant.rs`). Then make General really save: today Show
  menu bar, Open at sign-in, On close and Address already added are only remembered.
- [ ] **Task 22. Options › Browser**: `options/pages/browser.rs`.
- [ ] **Task 23. Options › Folders**: `options/pages/folders.rs`.
- [ ] **Task 24. Options › Downloads**: `options/pages/downloads.rs`, with
  `network_allowance.rs`.
- [ ] **Task 25. Options › Advanced**: `options/pages/advanced.rs`, with
  `trusted_root.rs`. The longest page: two commits are fine.
- [ ] **Task 26. Options › Connectors**: `options/pages/connectors.rs`, with `video.rs`,
  `torrents.rs` and the form that adds and tries a connector. Two commits are fine.
- [ ] **Task 27. Options › Sign-ins**: `options/pages/sign_ins.rs`. Never write a password
  to a log or a test's output.
- [ ] **Task 28. Scheduler, About and the speed limiter's settings.** Save the Scheduler's
  answers (`dialogs/scheduler.rs`); today they are only remembered. Draw the limiter's
  settings window (`dialogs/limiter.rs`); its menu item is greyed today. Nothing opens
  Scheduler or About: GPUI keeps them in the macOS menu bar (`window/menus.rs`), which
  Blood does not have. Find out whether Blood can make a menu bar; if not, ask the
  maintainer where they should go.
- [ ] **Task 29. The list.** Sorting by a header; choosing several rows (Shift, Command,
  select all) and acting on them; a person's own categories and queues in the side
  panel; Torrents and Grabber projects; "+1 message" beside the notice; the empty list's
  "Drop a link…" line; the address field's focus ring.
- [ ] **Task 30. The window itself.** Remember its place and size (`window.json`); follow
  the system's light or dark (it draws dark today); the 13 languages besides English;
  clipboard and notifications (task 13).
- [ ] **Task 31. Last checks before any switch.** Light theme and phone width beside GPUI,
  real clicks and typing by a person, `scripts/human-qa.py`, memory and speed beside GPUI.
  None of these has been run on the Blood window. The other dialogs of GPUI's
  `crates/edm-gpui/src/dialogs/` (download details, complete, batch links, grabber,
  statistics, backup and more) are not drawn either: list them as tasks here first.

One difference to accept or ask about: the toolbar's and the limiter's menus are drawn
inside the window, and GPUI's are the system's own.

`cargo xtask layers` fails on `crates/edm-core/src/dash.rs` (834 lines, limit 800)
and `crates/edm-core/src/blood_parity.rs` (two functions over 150 lines, and
`EDM_BLOOD_ABI` read directly and not listed in `edm_core::env::SWITCHES`).

### 10. Do not start these: they are blocked

| Work | Waits for |
| --- | --- |
| Downloading over the network in Blood | Blood's TLS has not been security-checked, and it has no proxy support |
| Turning the `blood` feature on by default | Blood cannot build our library for Windows and Linux yet |
| Deleting any Rust module (the "Deletion roadmap") | the row above |
| Torrents, YouTube, video joining, JavaScript | the maintainer's rule: they stay in Rust until the core is done |
| Click'n'Load `links_in`, connector `plain_host`, `lookalike_host` | Rust's address reader |

When Blood gets a new version, run section 2 again before anything else.

### 11. Prompt to paste into an LLM

```text
Read AGENTS.md, then "Step-by-step guide" in docs/gaps.md.
Do the first task in section 9 that is not ticked, and only that one.
Obey the seven rules in section 1. Open each file before you edit it.
Run every check in section 7 and show me the last lines of each.
If a check fails, use the table in section 7. Do not edit Rust tests.
When all pass, do section 8 and stop.
```

## Rust-to-Blood migration status and full roadmap

Legend: `[x]` ported to Blood and tested against the Rust tests; `[~]` wrapped
behind the C ABI or partly ported; `[ ]` not started.

How to work: follow the step-by-step guide above; its task list says what is
next. The lists below are the record of what is done. Keep file I/O, sockets,
subprocesses and platform calls in Rust (or behind the ABI) until Phase 3.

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
(`blood test`/`check`/`lint` clean). The remaining
Phase 2 items are marked `[~]`: their pure logic can be ported, but file I/O,
sockets, platform calls, crypto (SHA-256/AES/base64/IDNA) and `static` globals
stay in Rust behind the C ABI until Phase 3.

Blood 0.0.25 has HTTP, TLS and SHA-256 packages, but its TLS is unaudited and
no proxy or SOCKS support was found, so the network stays in Rust while the pure
plan/state/ledger rules cross the boundary (`docs/blood-migration.md`, Phase 3).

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
- [~] SHA-256 verification in the Blood path (manual and auto). Blood 0.0.25
  has `std.crypto.Sha256`, unaudited; hashing stays in Rust with the downloader.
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

- [~] Switch `edm-core` calls to Blood behind the ABI, crate by crate:
  the rules listed at the top of `docs/blood-migration.md` done behind the
  off-by-default `blood` feature; it stays off because Blood cannot build for every system EDM ships on
- [~] Differential parity fixtures shared by Rust and Blood tests for each
  ported module: `scripts/blood-parity.sh` covers
  every rule Rust calls in Blood
- [x] Keep `edm-connector`, `edm-media`, `edm-js`, `edm-torrent`,
  `edm-connector-torrent`, `edm-connector-video` behind FFI until each has a
  Blood replacement that passes parity
- [x] Keep `edm-catcher`, `edm-safari`, `edm-protocol` (extension bytes)
  untouched; same length-prefixed JSON native-messaging protocol

### Phase 6 — Desktop and Android UI

- [~] Blood UI shell: `blood/edm-ui` draws the main window and the phone's cards
  after the reference pictures, on sample rows; not joined to the engine
- [~] Wire GPUI layout to read Blood layout rules through the ABI (blocked on
  Phase 5 switch; needs human-qa run in a visible window after the change)
- [~] Blood dialogs: Add URL modal, Scheduler, Options (General page) and About
  drawn, answers in memory only; Properties works; what is left is tasks 18 to 31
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

Waiting on Phase 3 (the TLS and proxy decision, static globals):
- queue runner, scheduler runtime, FTP/Torrent/Video engines, net, media, JS.
