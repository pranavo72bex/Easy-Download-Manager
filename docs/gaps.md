You are migrating the Easy Download Manager (EDM) repository from Rust to the Blood programming language.

GOAL
Keep the exact same UI, user behavior, performance characteristics, and features across Windows, macOS, Linux, and Android, while incrementally migrating the implementation from Rust to Blood.

Ref : https://github.com/anomalyco/bloodshot

CONSTRAINTS & GROUND RULES
1. Read the actual repository files first (Cargo.toml, crates/*, shared/*, docs/*, bench/*, extension/*, packaging/*). Do not guess crate names, file paths, or APIs.
2. Do not rewrite everything in one shot. Use an incremental strangler-fig migration behind a clean C-compatible ABI so the app stays buildable and testable after every step.
3. Keep the Rust GPUI UI shell thin and intact until the Blood core reaches parity, so the desktop table/sidebar layout and Android card layout behave identically.
4. Keep the browser extensions (extension/) untouched and preserve the exact length-prefixed JSON native-messaging protocol.
5. Leverage Blood's strengths cleanly:
   - Model network I/O, disk flushes, retries/backoffs, and progress events as algebraic effects.
   - Manage per-chunk file handles and active socket states with linear/affine types to prevent leaked handles or lost resume checkpoints.

## START HERE: the roadmap, without Rust

Decided by the maintainer on 2026-12-30: **no Rust is installed and none is needed.** We read the
Rust, write the same thing in Blood, and compare with the released app, `/Applications/EDM.app`.
Where the rest of this file says otherwise (`cargo`, `blood-parity.sh`, the bridge), this part wins.

**The idea in one picture**

```text
today:   Blood window -> Lib -> Rust library (cannot be built here)
stage 1: Blood window -> Lib -> made-up answers in Blood      the window opens
stage 2 on:                     real answers, one door at a time
```

`Lib` in `blood/edm-ui/edm/ui/main.blood` lists 22 functions, the **doors**. All the window knows
comes through them. Tried on 2026-12-30: with made-up doors the window builds, opens on a Mac and
passes its 62 tests, all without Rust.

### How to do one step

1. Take the **first box below that is not ticked**. Do only that one.
2. Open every file the step names. Read it before you write.
3. Write the Blood code, then its tests. Copy the inputs of the Rust tests.
4. Run the checks below. All must pass.
5. Tick the box (`[x]`), add one line at the end of `docs/current.md`, commit. Never push.
6. Three failed tries: write under the box what went wrong, leave it open, stop and tell the person.

### The checks

One after the other, from the repository's root:

```sh
export PATH="$HOME/.blood/bin:$PATH"
(cd blood/edm-core && blood check && blood lint && blood test -k edm.core | tail -n 1)
(cd blood/edm-ui && blood check && blood lint && blood test -k edm.ui | tail -n 1)
```

Good is `ok: check`, and `failed=0` **and** `refused=0`. `lint` prints one old advice
(`large_copy_struct`); no other may appear. Until step 1.1 is done, the window's tests are refused
because the Rust library is missing: only then, run the first line alone.

### Rules

1. Never edit or delete a file in `crates/`. It is what we copy from.
2. Never change an old test to make it pass. The Rust source is right; the Blood is wrong.
3. Never use the person's real downloads or settings. Always start the window like this:
   `EDM_HOME="$(mktemp -d)" /tmp/edm-ui`
4. Ask the person before you open `/Applications/EDM.app`: its first start may join it to their
   browsers and start it at sign-in. Use a new `EDM_HOME` for it too. Never point both apps at one folder at once.
5. Never print or log a password, a cookie or a whole link.
6. A door that is not written yet gives its "nothing" answer. It never pretends that something worked.
7. A step that says **ask** needs the person's answer first.

### Words used here

| Word | Means |
| --- | --- |
| door | one function of `Lib`, such as `rows` |
| DOORS | `blood/edm-ui/edm/ui/doors.blood`, made in step 1.1: all 22 doors, each only a line or two |
| ENGINE | files `blood/edm-ui/edm/ui/engine_<name>.blood`: the work behind the doors |
| OLD DOOR | the Rust door, `edm_window_<name>` in `crates/edm-window-abi/src/`. The `///` lines above it say exactly what text goes in and out |
| home | EDM's own folder: `settings.json`, the list of downloads |

How a door hands over text: it writes the bytes into `out` **if they fit**, and always returns how
many bytes it needs. `put` in step 1.1 does this. Fields are parted by a tab, rows by a new line, so
a tab or new line inside a name must first become a space.

### Stage 1. The window opens without Rust

- [x] **1.1 Made-up doors** *(tried)*.
  1. In `main.blood`, change `extern service Lib {` to `pub service Lib {`, and delete the
     ` = "edm_window_..."` at the end of each of the 22 lines in it.
  2. In `main.blood`, change `provide { ui.WindowHost, Lib } {` to
     `provide { ui.WindowHost, std.sys.Host, Lib.Made } {`.
  3. In `blood/edm-ui/package.blood`, delete the line that starts with `macos: Link`.
  4. Make DOORS. The four licence lines of `main.blood` first, then:

```blood
namespace edm.ui

/// Writes `text` where it fits; the bytes it needs either way.
priv fn put(mut out: [u8], text: str) -> i64 {
    let bytes = std.bytes.of_str(text)
    if bytes.len() <= out.len() { for i in 0..bytes.len() { out[i] = bytes[i] } }
    bytes.len().to_i64()
}

/// Doors with made-up answers. 1 from a door that acts means "refused".
pub layer Lib.Made: Lib {
    fn open() -> i32 { 0 }
    fn close() { }
    fn rows(mut out: [u8]) -> i64 { put(mut out, "1\t3\tfirst.zip\t2 MB\tComplete\t\t1000\t4\t\tMain queue\t\t0\n") }
    fn status(mut out: [u8]) -> i64 { put(mut out, "Nothing downloading\t5 GB\t32\tsystem\t1\t208\t0\t0\t0\topen\t\t0\t1\ten") }
    fn places(mut out: [u8]) -> i64 { 0 }
    fn frame_read(mut out: [f32]) -> i32 { 0 }
    fn frame_stands(x: f32, y: f32, w: f32, h: f32) { }
    fn clipboard_link(mut out: [u8]) -> i64 { 0 }
    fn queue_run(name: [u8], start: u32) -> i32 { 1 }
    fn add(text: [u8]) -> i32 { 1 }
    fn act(id: u64, what: u32) -> i32 { 1 }
    fn run(what: u32, value: u32) -> i32 { 1 }
    fn properties(id: u64, against: [u8], mut out: [u8]) -> i64 { 0 }
    fn keep_properties(id: u64, text: [u8]) -> i32 { 1 }
    fn settings_read(mut out: [u8]) -> i64 { 0 }
    fn settings_write(text: [u8]) -> i32 { 1 }
    fn hours_read(mut out: [u8]) -> i64 { 0 }
    fn hours_write(text: [u8], mut out: [u8]) -> i64 { put(mut out, "EDM could not save this.") }
    fn row_menu(ids: [u8], mut out: [u8]) -> i64 { 0 }
    fn row_run(id: u64, text: [u8]) -> i32 { 1 }
    fn row_answer(mut out: [u8]) -> i64 { 0 }
    fn words(mut out: [u8]) -> i64 { 0 }
}
```

  - Done when: the checks pass with `refused=0`, and this opens a window that shows `first.zip`:

```sh
(cd blood/edm-ui && blood build edm.ui.main -o /tmp/edm-ui) && EDM_HOME="$(mktemp -d)" /tmp/edm-ui
```

- [x] **1.2 Doors that remember.** A layer keeps things in a `Mutex`. This pattern was tried:

```blood
pub service Memory { fn set(speed: u64); fn speed() -> u64; }

pub struct Kept { speed: u64 = 0u64 }

pub layer Memory.Live(move home: str): Memory needs { std.sys.Fs } {
    let kept: std.sync.Mutex<Kept> = std.sync.Mutex.new(Kept {})
    fn set(speed: u64) { kept.with { mut k => k.speed = speed } }
    fn speed() -> u64 { kept.with { mut k => k.speed } }
}
```

  Rename `Lib.Made` to `Lib.Live(move home: str)`, with `needs { std.sys.Fs }` and one
  `Kept` like the one above. In `main`, read `EDM_HOME` with `std.sys.Env.var` and give it to the layer.
  With no `EDM_HOME`, print "Set EDM_HOME to a new empty folder" and return 2: this keeps the
  person's own files safe until stage 7. Keep the made-up row for now.
  - Done when: a test in `doors_tests.blood` writes something through one door and another door gives it
    back, with `provide { std.sys.MemFs, edm.ui.Lib.Live("/home") }`.

### Stage 2. Settings that are kept

- [x] **2.1 Read and change `settings.json`.** ENGINE `engine_settings.blood`. Rust to read:
  `crates/edm-shell/src/settings/file.rs`, `lenient.rs`, and the names in `settings/pages.rs`.
  This function was tried; it keeps every key it does not know:

```blood
pub fn with_member(text: str, name: str, value: std.json.Value) -> str fails { std.json.Bad } {
    let old = std.json.Value.parse(text)?
    let made = std.json.object()
    let found = false
    match old {
        .Object { keys, values } => {
            for i in 0..keys.len() {
                if keys[i] == name { made.push(name, value.clone()); found = true } else { made.push(keys[i], values[i].clone()) }
            }
        }
        _ => {}
    }
    if !found { made.push(name, value) }
    made.finish().encode()
}
```

  Save with `std.sys.Fs.write_atomic(path, bytes)`, never `write`: a crash must not leave half a file.
  Before the first save, look in `file.rs` at what it does with a file it cannot read: it is put
  aside, never written over. Do the same.
  - Done when tests show: no file gives the defaults; an unknown key stays; a broken file is kept aside.
- [x] **2.2 `settings_read` and `settings_write`.** Copy the names and the order of the lines from the
  OLD DOORs. - Done when: the theme changed in Options is still so after closing and opening.
- [x] **2.3 `status`**: theme, side panel, its width, connections, speed limit, sorting, language, from the
  settings. The first word stays "Nothing downloading".
- [x] **2.4 `run`**: only the numbers that change a setting. The others return 1.
- [x] **2.5 `hours_read` and `hours_write`.** OLD DOOR: `hours.rs`. Blood already has
  `edm.core.schedule`.
- [x] **2.6 `frame_read` and `frame_stands`.** OLD DOOR: `frame.rs`; the file is `window.json`.
- [ ] **2.7 `words`.** OLD DOOR: `words.rs`. The catalogs are in `assets/i18n/`. Look first at how
  Blood puts a file inside a program (`blood guide std`, `blood guide language`); if you find no way, write that here and **ask**.
  - Done when: German chosen in Options changes the window at once.
  - Found on 2026-12-30: Blood 0.0.25 has no way to put a file inside a program. **Waiting for the
    maintainer's answer:** (a) read `i18n/<code>.json` from a folder beside the program (the app's
    `Contents/Resources` on a Mac), or (b) make a Blood file of constants from `assets/i18n/` with a
    script (1.4 MB). Advice: (a). Until then the window is in English. Go on with stage 3.

### Stage 3. The list of downloads, read only

- [x] **3.1 Read the list.** ENGINE `engine_list.blood`. Rust to read: `Entry` in
  `crates/edm-core/src/queue.rs`, `restore` in `queue/persist.rs`, and the comment at the top of
  `queue/journal.rs`. Two files: the list, and the journal of changes since. Write **nothing** yet.
  - Done when: tests read a list with one row of each state, a journal with a change and a removal, and a
    journal whose last line is cut in half.
- [x] **3.2 `rows`** from that list. Remove the made-up row. OLD DOOR: `edm_window_rows`; its words
  come from `crates/edm-desktop-base/src/view/`. One commit for each: name, size, status, time, kind.
- [x] **3.3 `places`**: own categories, then own queues.
- [x] **3.4 `properties`.** OLD DOOR: `properties.rs`.
- [x] **3.5 `row_menu`.** OLD DOOR: `rowmenu.rs`.

### Stage 4. Changing the list, still without downloading

- [x] **4.1 Save the list.** Same two files, same form as Rust. A key you do not know must stay.
  - Done when: what 3.1 reads, saved and read again, is the same, for every sample of 3.1.
- [x] **4.2 `add`**: a link becomes a waiting row. Ids never come back: see `next_id` in `persist.rs`.
  Refuse what `edm.core.queue` says is no link. Two links make two rows.
- [x] **4.3 `act`** (4, start now, refuses until 5.1 can start a download), one number a commit: 1 pause, 5 remove, 2 resume, 3 retry, 4 start now. Ask
  `edm.core.state` whether the change is allowed; do not write that rule again.
- [x] **4.4 `keep_properties`**, **`queue_run`**, **`row_run`** and **`row_answer`**, one a commit. Deleting a
  file: read `queue/forget.rs` first, and delete only a file that this row wrote.
- [x] **4.5 The Mac's own things**: `act` 6 and 8 (open the file, show it in Finder) with `/usr/bin/open` through
  `std.sys.Process`, the path as an argument of its own, never through a shell. Then
  `clipboard_link` with `/usr/bin/pbpaste`: only a text that starts with a link leaves the door.

### Stage 5. Downloading

- [x] **5.1 The package and one range** *(tried)*. Do 42.1 below: its files are written out there in full.
  Skip its "Waits for". Test with `http.Client.Stub` only.
- [x] **5.2 One whole file from this computer.** ENGINE `engine_run.blood`. Serve a folder with
  `python3 -m http.server --bind 127.0.0.1`. Write to an unfinished file; give it its name only at the end.
  - Done when: `shasum -a 256` of the original and of the download are the same.
- [x] **5.3 In the background.** The download runs in a task and never holds the `Mutex` while it waits for
  the network; the window reads how far it is through the doors. Read `blood guide concurrency`.
  - Done when: the window still answers clicks during a download, and closing it ends the program.
- [x] **5.4 Pause, resume, and resume after a crash.** Do 43.2, 43.3, 43.5 and 43.6 below, one a commit. Leave out
  what they say about Rust tests to run, `EDM_BLOOD_NET` and handing over to Rust.
  - Done when: the program killed with `kill -9` in the middle goes on afterwards, and the checksum is right.
- [x] **5.5 Many connections.** Do 43.7, 43.8 and 43.11 below, the same way. A server without ranges gets one connection.
- [x] **5.6 Waiting, retrying, limits**: look in `blood/edm-core/queue/` and
  `transfer/` for the rule before you write one. One a commit: retrying, how many at once, hours, speed limit.
- [ ] **5.7 The internet. Ask first.** Blood's TLS has not been checked for safety by anyone outside. Say
  this and wait for a yes before any `https://` link is downloaded. Passwords, cookies and proxies need a yes of their own.

- [x] **5.8 Move/Rename** (row menu). Rust to read: `rename` and `move_to` in `queue/queues.rs`, `relocate` and
  `place_unfinished` in `queue/actions.rs`, `MoveRename` in `edm-desktop-base/src/view/row_edits.rs`. It needs the
  free name that 5.2 claims for a finished file. Never over another file.

### Stage 6. The rest of the window

- [ ] **6.1** Part 5 below, box by box. Where it says BRIDGE, use DOORS and ENGINE; where it says
  `cargo` or BRIDGE TEST, use the checks above and `doors_tests.blood`.
- [ ] **6.2 The rules still in Rust**: tasks 37, 38, 39 and 40 below, one row a commit. You may do these
  whenever a step above is stuck. Skip the DOOR, CALLER and CHECK parts of the recipes: only RULE and RULE TEST.

### Stage 7. Compare, then real files

- [ ] **7.1 Side by side.** Ask before opening the app (rule 4). Copy one folder of samples twice, open each
  app with its own copy, take pictures of both, and write each difference here as a new box.
- [ ] **7.2 The files go both ways.** The released app opens a copy of what Blood saved, and Blood a copy
  of what the app saved. Nothing is lost.
- [ ] **7.3 The person's own folder. Ask first.** Only after 7.2. Take the same lock file as the
  app (`crates/edm-shell/src/instance.rs`), so that both never run at once, and make a copy of the folder before the first start.

### Stage 8. Later, each only after asking

- [ ] **8.1** Windows, Linux and Android: tasks 41, 48 and 49.
- [ ] **8.2** Video, JavaScript and torrents: task 45. The browser extension stays as it is.
- [ ] **8.3** Deleting Rust: tasks 47 and 50. Last of all.

### When something fails

| You see | Do this |
| --- | --- |
| `library 'edm_window_abi' not found` | Step 1.1 is not done, or `macos: Link` is still in `package.blood` |
| `moved_read_param` | Write `move` before that parameter, or `.clone()` after the name |
| `untyped_literal` | Write the type: `0u64`, not `0` |
| `convention_mismatch` | Write `mut` before the argument, as in `put(mut out, text)` |
| `a layer's let needs a type` | `let kept: std.sync.Mutex<Kept> = ...` |
| `service_wiring` or `missing_provider` | Add the service to `needs { }`, or to `provide { }` in `main` or the test |
| a name you do not know | `blood show <full name>`, or `blood map --sig 'std.sys.Fs.*'`. Never guess a name |

### Paste this to start any model

```text
Read AGENTS.md, then only the part "START HERE: the roadmap, without Rust" in docs/gaps.md.
Do the first box that is not ticked, and only that one. Do not install or run Rust.
Follow "How to do one step" and "Rules". Read each file before you edit it.
Where the box says "ask", stop and ask me. Show me the last line of each check.
Then tick the box, commit, and stop.
```

## Step-by-step guide: how to do the migration

**Read "START HERE" above first.** It says the order of work. What follows is the detail its steps
point to, written when Rust could be built.

Follow this guide from top to bottom. It is written so that any person or any
LLM can do it. You do not need to know the whole project.

**What we are doing.** EDM is written in Rust. We copy one small rule at a time
into Blood, let Rust call the Blood copy, and check that both give the same
answer. The old Rust code stays, so nothing can break.

### 1. Seven rules you must not break

1. Do **one task** from the task list, then stop and commit. Never two at once.
2. Never delete the Rust version of a rule. Rename it to `<name>_in_rust`.
3. Never change a test to make it pass. If Blood and Rust differ, Blood is wrong.
4. Never port code that uses the network, files, passwords, the clock or threads, unless a step of
   "START HERE" says so.
5. Never port code that calls `url::Url::parse`. Blood cannot read addresses the
   same way (see section 6).
6. Never change `extension/`, `edm-catcher`, `edm-safari` or `edm-protocol`. Reading is fine.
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

Tasks 1 and 2, used as examples in recipes A and B, are finished: their code is in the
files, so do not add it again. For a new rule the next free number is **39**.

**Step 1. Make sure the rule is in Blood.** For task 1 it already is:
`blood/edm-core/files/category.blood`. If not, do recipe C first.

**Step 2. DOOR.** Every text rule has a number. `one_folder` got 33, and
each later rule gets the next number. Just above the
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

This is already in place. For later rules, add one line to `saved_answer`:

| The rule answers | Write |
| --- | --- |
| yes or no | `39u32 => yes(edm.core.x.f(a))` |
| a text | `39u32 => Option.Some(edm.core.x.f(a))` |
| a text or nothing | `39u32 => edm.core.x.f(a)` |
| a number | `39u32 => Option.Some("${edm.core.x.f(a)}")` |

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

It now ends at 38; add your number after it. If your rule reads a special kind of
text (JSON, a number, an address), also add 5 to 10 such texts to the `LINES`
list, good and broken ones.

**Step 6.** Run the checks in section 7.

The code shown in steps 2 to 5 is how task 1 looked when it was added. Later rules have
changed those places since, so open the file and add to what is there now.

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
  Ask first: `if !s.is_char_boundary(n) { return Option.None }`. Rust's `s.get(..n)?`
  needs this line in Blood.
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

### 7. Checks (after every task)

Tasks 38, 39 and 40 need only the first line, and Part 5 has its own checks, written there.
For any other change to `edm-core`, run all of them. Every one must pass before you commit.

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
| `the Blood core refused a text rule` | The rule was given bytes that are not text. See how rule 35 (`is_object`) is done. |
| `function ... is private` | Put `pub(crate)` on that Rust function or `mod`. |
| `moved_read_param` in Blood | Write `.clone()` after the name it complains about. |
| `is not bound` in Blood | Wrong name. Check the `namespace` line of the file you call. |
| `is never used` | The `cfg_attr` line of recipe A step 4 is missing. |
| `no space left on device` | Run `cargo clean`, then start the check again. |
| `the_queue_takes_a_magnet...` fails | Run `cargo build -p edm-core --example own_program` once. |

### 8. Finish the task

1. Read "Done when" again. If every line is true, delete the task from the list below, and its
   line in the roadmap if it has one. If not, leave it and write what is left.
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

Open work only. A finished task is deleted, so numbers are missing. Checked against the code
on 2026-12-29, at commit `8dfee241`.

**How to pick.** "START HERE" says which box is next. One box is
one loop and one commit. Do not skip a box because it looks hard; skip it only after three
failed tries (section 1).

**When a box is done.** Only when **every** line of its "Done when" is true. "It compiles" and
"a file with that name exists" are not done. If only a part is done, leave the box open and
write under it what is left. Tasks 20, 21, 28, 34, 37, 38, 39 and 40 were once ticked
too early this way, so check before you delete.

The order: Part 5 (the window), Part 7 (rules, then blocked work).

**Part 5. Finish the Blood window**

The maintainer's rule: it must look **and work** exactly like the GPUI window. A button that is
drawn but does nothing is not done. A page with only its heading is not done.

Short names used in this part:

| Short name | File |
| --- | --- |
| MAIN | `blood/edm-ui/edm/ui/main.blood`: `State`, `Msg`, `on`, `draw`, the loop in `main` |
| SHEETS | `blood/edm-ui/edm/ui/sheets.blood`: Options, Scheduler, Limiter, About, the pop-up choices |
| PROPS | `blood/edm-ui/edm/ui/properties.blood`: Properties, the best example to copy |
| UI TEST | `blood/edm-ui/edm/ui/main_tests.blood`: add tests at the end, never change an old one |
| BRIDGE | `crates/edm-window-abi/src/lib.rs`: the Rust functions the window calls |
| BRIDGE TEST | `crates/edm-window-abi/tests/bridge.rs` |
| GPUI | `crates/edm-gpui/src/`: the window to copy |

How a click reaches the engine:

```text
draw: v.on_click(Msg.X)  ->  on: s.pending.push(PendingOrder....)  ->  loop in main: Lib....  ->  BRIDGE  ->  Backend
```

`on` cannot call Rust; it only pushes a `PendingOrder`. Text crosses as lines of
`name<TAB>value`. In BRIDGE reuse `edm-shell` and `edm-desktop-base`; do not write a rule twice.
Never call `register::ensure_and_say` or `login_item.follow`: they change the person's browsers
and login items. Wrap the body of every exported function in `std::panic::catch_unwind`.

**Recipe D: one switch of an Options page.** Copy how `sign_in_everywhere` is done. Search for
these names and add yours beside each:

| Step | File | What to add |
| --- | --- | --- |
| 1 | MAIN, `State` | `browser_sign_in_everywhere: bool` -> your field, with GPUI's default |
| 2 | SHEETS, `enum Switch` | `SignInEverywhere` -> your name |
| 3 | SHEETS, `State.flip` | one arm that turns your field round. **Without it nothing compiles** |
| 4 | MAIN, `.Flip` in `on` | your name in the long `if which is ...`, so that it saves |
| 5 | MAIN, `State.settings_text` | your line, `name<TAB>1` or `0` |
| 6 | MAIN, `State.hear_settings` | the same name, read back |
| 7 | SHEETS, the page | `switch(mut v, key, words, on, p, .YourName)`, with GPUI's exact words |
| 8 | BRIDGE, `edm_window_settings_read` | write the line |
| 9 | BRIDGE, `edm_window_settings_write` | read the line into `wanted` |
| 10 | UI TEST and BRIDGE TEST | flip it; the text has the new value; the bridge keeps it |

The name must be the same, letter for letter, in steps 5, 6, 8 and 9. For a text or number field,
copy `address` in MAIN (`v.field`) for the box, and the fields in PROPS for editing and saving.

**Checks for Part 5**, from the repository's root. Never run two `blood` commands at once:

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

Forget the `cp` and the window runs the old Rust code. The last script writes `gpui.png` and
`blood.png`: look at both. `file.properties 6` after it opens GPUI's Properties of the failed
download first. To picture a Blood state, build a copy that starts in it, then put the source
back. Never test with your own downloads: set `EDM_HOME` to a new empty folder.

`blood lint` prints one advice, `large_copy_struct` in `split_model_tests.blood`. It was there
before; no other line may appear.

Blood facts that cost time: `match` has no ranges, and needs an arm for every name; there is no
`panic`, so in a test write `else { assert false; return }`; a parameter that is kept needs
`move`; `Cmds.items` is private, use `cmds.pop()`; the loop reaches an open window with
`Runner.with_window(id, |mut w| ...)`; a key binding must be inside the overlay it belongs to;
`"$text name"` puts a **space** before `name`, write `"${text}name"`;
`blood show <full name>` prints any library definition, `ui.app.*` too.

- [ ] **21.4 The rest of General.** GPUI: `options/pages/general.rs`. Compare it with the page
  `s.options_page == 0u64` in SHEETS, line by line. Add what is missing, one control a commit
  (Recipe D). The accent is remembered but never written: find what GPUI saves for it.
  - Written: the accent is kept, all the switches, and what a double click does.
  - Left: a sound file for each event with Choose and Play, the Settings file card, and the text size's
    stops (drawn, but they change nothing).
  - Done when: every control of GPUI's page is there and survives closing and opening the window.

- [x] **23.2 Folders: the rest.** GPUI: `options/pages/folders.rs`. Today the page has two
  headings only. Add the download folder (`folders.download_dir`), the folder for unfinished
  downloads (`folders.parts_dir`), then "Folders by category" with add and delete
  (`folders.category_folders`).
  - Done when: each is shown, can be changed, and is read back from the bridge.

- [ ] **20. The right-click menu: what is left.** Its items, greying and questions come from
  `crates/edm-window-abi/src/rowmenu.rs`; it is drawn by `blood/edm-ui/edm/ui/rowmenu.blood`.
  One line below is one commit:
  - "Open with…" is missing: it needs the system's app panel.
  - Removing a finished row has no Undo. GPUI offers it for 15 seconds:
    `edm_shell::app::backend::Undo`.
  - "Update download link" has no "Get it from the browser" button. GPUI: `dialogs/rowdialogs.rs`.
  - "Move/Rename" has no Browse… button for the folder.
  - The key of a command is not shown beside its item.

- [ ] **28.1 Scheduler: the rest.** Saving works (`edm_window_hours_read`, `edm_window_hours_write` in
  `crates/edm-window-abi/src/hours.rs`; `hear_hours` and `Hours.lines` in SHEETS). Missing against
  `dialogs/scheduler.rs`:
  1. The queue list on the left is two fixed names. Draw the real queues, let one be chosen, and
     show that queue's own hours (`settings.queue_schedules`). Until then they are kept as they are.
     Start now and Stop always act on the main queue.
  2. Checked: the Blood window closes when the app exits (sh.on_close sends Msg.CloseMain which calls
     cmds.quit()). Verified by code inspection; no display available to test by hand.

- [ ] **28.3 A way to Scheduler and About.** *Ask.* Nothing opens them: GPUI has them in the macOS
  menu bar (`window/menus.rs`), and no menu-bar call was found in Blood 0.0.25. Ask the maintainer
  where they go. `Pick.Menu` in SHEETS already lists Options, Scheduler and About, but no button
  opens it.

- [ ] **22. Options › Browser: the rest.** GPUI: `options/pages/browser.rs`. Five switches are
  drawn: Click'n'Load, from phone, catch, video panel, sign-in everywhere. One a commit:
  1. "Add EDM to your browser": each browser with Connected or Add, and "Check now".
  2. The four items of the browser's right-click menu, each with its switch.
  3. "File types", "Never take downloads from these sites", "Sites whose links work only once",
     and the smallest size (`browser.catch`, `browser.catch.min_size_kb`).
  4. The phone's key, shown when "from phone" is on. Never print it in a test or a log. Written: the
     key is read from `phone_key` in the settings and shown with the hint about what it does.
  5. Compare the words of the five switches with GPUI's; names such as "Video panel" are ours.
  - Done when: every `t("...")` of GPUI's page that a Mac shows is on the page and works.
- [ ] **24. Options › Downloads.** GPUI: `options/pages/downloads.rs`, `network_allowance.rs`.
  Today a heading only. One group a commit: how many at once and connections; the watch folder;
  what happens when all is done (`on_complete`); metered and battery (`on_metered`,
  `battery_below`); re-check and forget (`recheck_hours`, `forget_after_days`); "Queues with their
  own limit"; "Queues that start at a set time"; the network allowance.
  - Written: connections, files at once, each queue's own limit, the Main queue at launch, re-check
    and forget (the recheck hours are kept only; the window does not run the recheck queue yet),
    the connection presets, "More connections while each is slow", the watched folder,
    `on_complete`, metered and battery (the folder, the command, metered and battery are kept
    only; nothing acts on them yet), queues that start at a set time (kept only; the queue name
    is typed, not chosen from a list, and no queue starts at its time yet).
  - Left: the network allowance is on Advanced (task 25). Choosing a queue from a list (GPUI's
    pop-up) is still missing; queue names are typed.
  - Written: Add and Delete for queue limits (each entry shows the queue name and files at once,
    with a Delete button and an "Add a queue limit" button).
  - Done when: as task 22.
- [ ] **25. Options › Advanced.** GPUI: `options/pages/advanced.rs`, `trusted_root.rs`. Today a
  heading only. One section a commit: Proxy; Network; "Sites with their own connection limit";
  "Sites with their own folder, speed and headers"; "Your computer"; the trusted root; BitTorrent.
  Never print the proxy's password.
  - Written: Network (the speed limit, "Only while I’m at the computer", attempts, wait between
    attempts, read timeout); Proxy (the switch, the type, host, port, user name, password shown
    as `*`, the sites not through it, a proxy of its own for HTTP and for HTTPS, the configuration
    script). Kept only: the read timeout, "Only while I’m at the computer" and the proxy are not
    used by a download yet (task 5.7).
  - Written: "Sites with their own connection limit" (site, connections 1 to 32, add and delete;
    kept only, the engine does not read them yet).
  - Written: "Sites with their own folder, speed and headers" (site, folder, speed, User-Agent,
    request headers; add and delete; kept only, no Browse… button yet).
  - Written: the cookies file and "Also trust this certificate" (typed path and Clear; kept
    only, no Choose… button and no check that the file can be read).
  - Written: identity ("Identify as EDM only", with the agent EDM gives servers; kept only, the
    engine does not read it yet).
  - Written: the networks beside the system's (Only through, second, third and fourth network,
    each with its name, speed limit and data allowance; typed names, not a list of adapters;
    kept only).
  - Left: the remaining differences from GPUI (typed network names, not a list).
    "Your computer" and BitTorrent are on phones only, so a Mac does not show them.
  - Done when: as task 22.
- [ ] **26. Options › Connectors.** GPUI: `options/pages/connectors.rs`, the folder `connectors/`,
  `video.rs`, `torrents.rs`. Today a heading only. One a commit: the list; the form that adds and
  tries a connector; video; torrents.
  - Written: the list of connectors read from `connectors.json` and EDM's own (`edm.video`,
    `edm.torrent`): each shows its name, version, where it came from, what links it takes, and a
    switch that toggles its enabled state; the switch changes in memory and is saved with the rest
    of Options (the engine does not read the new state yet).
  - Left: the form that adds and tries a connector; video; torrents; move up/down; show log;
    remove; add from a folder; the trust question for a person's own.
  - Done when: as task 22.
- [x] **27. Options › Sign-ins.** GPUI: `options/pages/sign_ins.rs`. Today a heading only. A list of
  Host, User and Password with "Add a sign-in" and Delete (`site_logins`). Never write a password
  to a log or a test's output.
  - Written: the list of Host, User and Password with "Add a sign-in" and Delete (`site_logins`),
    kept in the settings file and read back; the password box shows `*`. Kept only: the engine
    does not use a sign-in for a download yet.
  - Done when: as task 22.

- [ ] **29. The list.** One a commit. Read GPUI's `window/` first.
  - [ ] 29.5 Grabber projects in the side panel (`window/sidebar/follows.rs`).
  - [ ] 29.6 "+1 message" beside the notice; the empty list's "Drop a link…" (written); the address field's ring.
  - Done when, for each: a UI TEST does it with clicks or keys, and the pictures agree.
- [ ] **30. The window itself.** One a commit.
  - [ ] 30.5 Wrap the sentences still in English. The words, counts, right-to-left side and the
    Language row in Options work already (`words.blood`); do one file a commit, in this order:
    the rest of `main.blood` (toolbar, search, empty list, header, limiter pill, Add dialog),
    `sheets.blood`, `properties.blood` (`LABELS` and buttons), `rowmenu.blood`.
    - Where a sentence is shown, write `s.t("Add URL")`. With a value: `s.tf("Connections: {}", [n])`.
      With a count: `s.tn("{} download||{} downloads", n, ["$n"])`.
    - Use the exact English of the GPUI window. A sentence the catalogs lack fails
      `cargo test -p edm-window-abi`, which names it: look for GPUI's words in `assets/i18n/`.
    - Leave widget names (the first text of `v.text("title", …)`, `tab-$name`) and texts that are
      compared with `==` in English. Never translate a file, queue or category a person named.
    - A helper that has no `s` is handed the translated words by its caller.
    - Where a width is measured from a word, measure the translated word.
    - Done when the window in German (`{"language":"de"}` in `settings.json` of a new, empty
      `EDM_HOME`) shows no English, and in Arabic (`"ar"`) nothing overlaps.
    - Build the window again before looking: `blood build` and the copied library go together.
  - Asking again for an open sheet cannot bring its window to the front: Blood 0.0.25 has no call
    for it. Leave that.
- [ ] **31. The other dialogs, then the last checks.**
  - [ ] 31.1 Not drawn at all, one a commit, each from the file of that name in GPUI's `dialogs/`:
    `details`, `complete`, `links`, `cliplinks`, `listfile`, `playlist`, `series`, `grabber`,
    `statistics`, `activity`, `connections`, `backup`.
  - [ ] 31.2 Light theme and phone width beside GPUI, Properties' line spacing too. A person clicks
    and types. `scripts/human-qa.py`. Memory and speed beside GPUI. None has been run on this window.

**Part 7. Every crate, to the end**

Lines and tests were counted by text search on 2026-12-29, tests included in the lines.

| Crate | Lines | Tests | Where it goes | Task |
| --- | --- | --- | --- | --- |
| `edm-core` | 92,000 | 1,099 | `blood/edm-core` | 37, 41 to 45 |
| `edm-gpui` | 68,500 | 544 | `blood/edm-ui` | 20 to 31, 48 |
| `edm-shell` | 38,800 | 504 | `blood/edm-core` for rules, a new `blood/edm-shell` for the rest | 40, 46 |
| `edm-desktop-base` | 25,800 | 343 | `blood/edm-shell` | 40, 46 |
| `edm-catcher` | 18,900 | 213 | **stays**: the browser extension is not to be touched | none |
| `edm-js` | 16,100 | 52 | a new `blood/edm-js` | 45 |
| `edm-net` | 10,900 | 143 | `blood/edm-core/net` | 42 |
| `edm-media` | 10,500 | 64 | `blood/edm-core/stream` | 45 |
| `xtask` | 8,200 | 121 | **stays** until the last Rust crate is gone | 50 |
| `edm-connector-video` | 7,700 | 81 | a program of its own in Blood | 45 |
| `edm-android` | 5,800 | 35 | `blood/edm-ui`, with Blood's `ui.android` | 49 |
| `edm-protocol` | 4,800 | 84 | `blood/edm-core/net`; the Rust stays for `edm-catcher` | 38 |
| `edm-connector` | 2,900 | 21 | `blood/edm-core/files` and `net` | 39 |
| `edm-torrent` | 1,200 | 17 | `blood/edm-core/net` | 45 |
| `edm-window-abi` | 1,200 | 1 | deleted when the window calls Blood directly | 48 |
| `edm-connector-torrent` | 900 | 5 | a program of its own in Blood | 45 |
| `edm-test-support` | 600 | 5 | goes with the tests that use it | 47 |
| `edm-safari` | 600 | 6 | **stays**: part of the browser extension | none |
| `edm-assets` | 400 | 3 | the pictures and texts stay files; only the loader changes | 48 |

The gates:

- **G1**: Blood builds our library for Windows, Linux, Android and Intel Macs, as well as
  for Apple silicon. Step 41.1 is the test.
- **G2**: Blood's TLS has been checked for security and goes through a proxy. Blood's own guide
  says of its TLS: "Don't use them in production".
- **G3**: the maintainer lets torrents, YouTube, video joining and JavaScript begin.

*Can start now, after Part 5*

These rules live in crates that cannot call Blood yet, except 37's. For 38, 39 and 40 do recipe C
only, and **do not** connect them; only the first line of section 7's checks is needed.
Rule 6 of section 1 still holds: read `edm-protocol`, never change it.

- [ ] **37. Finish the core's pure rules.** One row a commit. Rust files are in
  `crates/edm-core/src/`, Blood files in `blood/edm-core/`.

  | Rust | Blood file | On 2026-12-29 |
  | --- | --- | --- |
  | `clicknload.rs`: `form_fields` | `net/clicknload.blood` | the file is there, this function is not |
  | `prefer_h264.rs` | `stream/prefer_h264.blood` | no file |
  | `engine_config.rs` | `files/engine_config.blood` | no file |
  | `network_allowance.rs` | `queue/network_allowance.blood` | look first |
  | `queue/waits.rs`, `queue/slots.rs` | `queue/queue_waits.blood` | no file |
  | `folders.rs`, `folders/phone.rs`, `folders/publish.rs` | `files/folders.blood` | no file |
  | `finish_trace.rs`, `heavy.rs` | `transfer/finish_trace.blood` | no file |
  | `platform/programs.rs` | `files/platform.blood` | no file |
  | `pagemedia.rs` | `net/pagemedia.blood` | no file |
  | `secretstore/credentials.rs`, `secretstore/passphrase.rs` | `files/secretstore.blood` | no file |
  | `ftp/target.rs`, `ftp/session.rs` | `net/ftp.blood` | the file is there; look for what is missing |

  For each row:
  1. Open the Rust file. Write down each function that uses **no** file, clock, network, process,
     environment, `static`, lock, address reader (`Url`) or JSON reader (`serde_json`).
  2. None? Write "nothing can move: <reason>" in the row, commit, stop.
  3. Else recipe C for each, with its Rust tests, and a property test:
     copy `net/webdav_prop_tests.blood` as `<name>_prop_tests.blood`, keep "any text at all is
     handled", and write the promise of each Kani proof the Rust file has.
  4. Connect each with recipe A or B, and run all of section 7.
  - Done when: no such function is left in the row.
- [ ] **38. `edm-protocol`: what is left.** Rust: `crates/edm-protocol/src/`; Blood:
  `blood/edm-core/net/`. `text.rs` is finished. One row a commit:

  | Rust file | Not in Blood yet |
  | --- | --- |
  | `media.rs` | `split`, `names` |
  | `popup.rs` | `is_known` |
  | `error.rs` | `as_str` |
  | `rules.rs` | `tidied`, `tidy`, `answers_for`, `finders_for`, `title_for`, `private_fetches_for`, `profiles_for` |
  | `catching.rs` | `unversioned`, `listed`, `bring_up_to_date`, `works_once`, `shows_menu`, `takes_from`, `takes_magnets`, `catches` |
  | `reply.rs` | `rules_or_none` |
  | `lib.rs` | `candidate`, `judged_by`, `served_menus`, `needs` |

  Leave these in Rust, they need its JSON reader: `envelope`, `open`, `open_within`, `to_frame`,
  `from_frame`. `fmt` and `from` are Rust's own and have no Blood copy. The list was made by
  comparing names: if a function is there under another name, take it off.
  - Done when: each name is in Blood with its tests from `tests.rs`, or its row says why it cannot be.
- [ ] **39. `edm-connector`: what is left.** Rust: `crates/edm-connector/src/`; Blood:
  `blood/edm-core/files/`. `queue_item.rs` and `session.rs` have their rules in Blood.

  | Rust file | Not in Blood yet |
  | --- | --- |
  | `manifest.rs` | `wants_cookies`, `wants_finished` |
  | `settings.rs` | `log_line` |
  | `wire.rs` | the reader (`next`, `fields`, `whole`, `uint`, `int`, `flag`, `bytes`, `all_bytes`, `text`, `message`) and the writer (`key`, `uint`, `int`, `flag`, `fixed64`, `fixed32`, `bytes`, `text`, `message`, `finish`) |
  | `session.rs` | a model check, `files/session_model_tests.blood`: copy `queue/state_model_tests.blood` |

  Leave in Rust: `route_url` (address reader); `validate_manifest`, `matchers_of`, `fields_of` and
  `validate_settings` (JSON reader); `read_short`, `write_short`, `read_line`, `write_line` and
  `call` in `rpc.rs` (they read and write a stream).
  - Done when: as task 38.
- [ ] **40. The shell's pure rules.** None is in Blood yet. One row a commit, recipe C. The files
  were found by a text search for files, clock, network and locks; **read each function first**, and
  leave out what does use them.

  | Rust file | Functions to look at first |
  | --- | --- |
  | `edm-desktop-base/src/view/columns.rs` | `next_sort`, `keep_sort`, `kept_sort`, `compare`, `group_of` |
  | `edm-desktop-base/src/view/selection.rs` | `stepped` |
  | `edm-desktop-base/src/view/find.rs` | `next_match`, `step` |
  | `edm-desktop-base/src/view/progress.rs` | `percent_of` |
  | `edm-desktop-base/src/view/format/form.rs` | `span_in`, `when_in` |
  | `edm-desktop-base/src/view/format/reasons.rs` | `retry_cause`, `short_reason`, `reason`, `next_step` |
  | `edm-desktop-base/src/view/statistics.rs` | `size_of`, `largest_first`, `kind_name`, `day_words` |
  | `edm-desktop-base/src/view/file_info.rs` | `kind_key`, `delete_after_times`, `clash`, `name_hint`, `clock` |
  | `edm-desktop-base/src/view/held.rs` | `opens_after`, `opens_next`, `held_because` |
  | `edm-desktop-base/src/view/details.rs` | `status_code`, `looks_like_path` |
  | `edm-shell/src/app/commands/verbs.rs` | `is_verb`, `verb`, `remembered_limit`, `limited` |
  | `edm-shell/src/app/links.rs` | `sentence_trimmed`, `looks_like_page`, `is_picture`, `of_wanted_type` |
  | `edm-shell/src/app/update.rs` | `newer`, `digest_in`, `signature_at`, `due` |
  | `edm-shell/src/lists.rs` | `series`, `to_list`, `from_list`, `is_tracking` |
  | `edm-shell/src/shell/args.rs` | `is_link`, `local_torrent`, `one_link_launch` |

  All are in `crates/`. Put the Blood files in `blood/edm-core/view/` and `blood/edm-core/shell/`.
  When the table is empty, look through the two crates for functions it missed.
  - Done when: each function is in Blood with its Rust tests, or its row says why it cannot be.

*Blocked. Every step of these is for when the gate opens*

**How to do tasks 41 to 50.** They are cut into steps: 41.1, 41.2 and so on. One step is one
loop and one commit.

1. Do the first step not ticked. If its task waits for a gate that is shut, stop and say so.
2. Read every file the step names before you write. Where a step has a table, one row is one loop.
3. Every step ends the same way: section 7 passes, the step's own check passes, tick the step
   here, commit (section 8). "Done when" says what the step's own check is.
4. New Blood code runs only behind a switch that is off, until a step says to turn it on. To go
   back is then to turn the switch off. Nothing in Rust is deleted before task 47.
5. Files on the user's disk keep their names and their form. Rust must be able to go on with
   what Blood began, and the other way round. A step that breaks this is wrong, even if its tests pass.
6. Never print or log a password, a cookie or a whole link. Rust's rule is `Entry::redacted` and
   `shown_url` in `crates/edm-core/src/queue.rs`.
7. **"Ask"** in a step means: stop, ask the maintainer, and wait for the answer.
8. Steps marked *(tried)* were run on a Mac with Blood 0.0.25. The others are a plan nobody has
   run: if one turns out wrong, correct it here in the same commit.

- [ ] **Task 41. Turn the `blood` feature on.** Waits for **G1**.
  - [ ] **41.1 See whether G1 is open** *(tried)*. In `blood/edm-core`, run this for each target:

    ```sh
    blood build edm.core.abi --release --emit staticlib --target TARGET -o /tmp/libedm_blood.a
    ```

    | Target | Blood 0.0.25, on a Mac |
    |---|---|
    | `aarch64-apple-darwin` | `ok: built` |
    | `x86_64-apple-darwin` | refused: arm64 Apple only |
    | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | needs `llvm-ar` (`brew install llvm`, or set `BLOOD_LLVM_BIN`); try again on Linux |
    | `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` | the first is refused, the second not tried |
    | `aarch64-linux-android`, `x86_64-linux-android` | the first is refused, the second not tried |

    Done when every line says `ok: built`. If not, correct the table and stop: G1 is shut.
  - [ ] **41.2 `crates/edm-core/build.rs`.** It looks for Blood under `$HOME`, which Windows does
    not set: use `USERPROFILE` there. Windows links `edm_blood.lib`, not `libedm_blood.a`.
    Done when `cargo build -p edm-core --features blood` passes on Windows, Linux and macOS.
  - [ ] **41.3 Parity on Windows.** `scripts/blood-parity.sh` is for macOS and Linux. Write down in
    section 7 the same two commands for Windows, with a `.dll`. Done when
    `blood_answers_as_rust_does` passes there.
  - [ ] **41.4 CI.** In `.github/workflows/ci.yml`, add a job that installs the Blood version
    section 2 names, then runs section 7. No workflow uses Blood today. Then do the same, one
    commit each, for `windows-tests.yml` and `android.yml`. Done when the jobs are green; that
    needs a push, so **ask**.
  - [ ] **41.5 Speed.** Build once with the feature and once without, and compare them with
    `bench/compare.mjs`. Done when no row says WORSE. If one does, find the rule that is slow and
    stop there.
  - [ ] **41.6 On by default.** In `crates/edm-core/Cargo.toml`, add `default = ["blood"]`. Every
    build now needs Blood: put it into `release.yml`, `desktop.yml` and the files in `packaging/`.
    Done when each package builds from a clean checkout. To go back, remove that line.
  - [ ] **41.7 One release** with it on. **Ask**: releases are the maintainer's. Task 47 waits for it.

- [ ] **Task 42. The network** (`crates/edm-net/src/`). Waits for **G1** and **G2**. New package
  `blood/edm-net`.

  What Blood's `http` package does and does not do, so that you need not find out again:

  - `http.Client.Host` and `http.Client.Live` refuse `http://` links (`RequestError.Insecure`)
    and addresses at home. EDM allows both: use `http.ClientFetch` as below *(tried)*.
  - `std.sys.Host` may be provided only in `main` and in tests. A function with `@export` names
    each layer instead *(tried: it builds)*. Such a function has no `needs`, so it cannot also
    call back into Rust.
  - It has redirects, cookies, gzip, zstd and deflate. Brotli is a package of its own.
  - It has no proxy, no NTLM and no SOCKS that we could find: we write those.
  - Tests use `http.Client.Stub`, which answers from memory.

  - [x] **42.1 The package** *(tried)*. Two files. The `grants` go only in the workspace file;
    in the package file Blood refuses them.

    `blood/workspace.blood`:

    ```blood
    Workspace {
        members: ["edm-core", "edm-ui", "edm-net"]
        grants: [
            Grant { via: ["http", "schedule"], caps: [.Clock] }
            Grant { via: ["http", "tls"], caps: [.Fs] }
            Grant { via: ["http", "tls.io"], caps: [.Fs, .Net] }
        ]
    }
    ```

    Keep whatever else that file says today. `blood/edm-net/package.blood`:

    ```blood
    Package {
        name: "edm_net"
        version: "0.1.0"
        deps: [
            Dep { name: "http", source: .Blood, caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler] }
            Dep { name: "edm_core", source: .Path { path: "../edm-core" } }
        ]
        ffi: Ffi { symbols: ["edm_net_*"] }
    }
    ```

    Done when 42.2 passes.
  - [x] **42.2 One range of a file** *(tried: 20 MB in two ranges, the same bytes)*.
    `blood/edm-net/edm/net/range.blood`:

    ```blood
    // One range of a file, put on the disk piece by piece, in the layout the Rust
    // engine uses with EDM_STAGE_BY_RANGE=1: `range-0000` and its ledger `done-0000`.
    namespace edm.net.range

    pub struct Refused { status: u16 }
    pub struct Short { wanted: u64, got: u64 }

    pub fn range_header(start: u64, end: u64) -> str {
        "bytes=${start}-${end - 1}"
    }

    pub fn range_path(parts_dir: str, index: u64) -> str {
        std.path.join(parts_dir, "range-${edm.core.ledger.index_text(index)}")
    }

    // Fetches `start..end` and adds it to the end of the range's file; `done` bytes of it
    // are there already. A server that answers 200 is sending the whole file, which would
    // spoil this one, so anything but 206 is refused.
    pub fn save_range(url: str, parts_dir: str, index: u64, start: u64, end: u64, done: u64) -> u64
        needs { http.Client, std.sys.Fs }
        fails { http.ClientError, http.InvalidHeader, std.sys.IoError, Refused, Short }
    {
        let req = http.ClientRequest.get(url)
            .with_header("Range", range_header(start + done, end))?
            .with_header("Accept-Encoding", "identity")?
            .with_timeout(http.ClientTimeout.streaming())
            .with_max_response_bytes(end - start - done)
        let opened = http.Client.open(req)?
        let (status, _headers, body) = opened.into_parts()
        defer http.Client.close_body_quiet(body)
        if status != 206 { fail Refused { status: status } }

        let fd = std.sys.Fs.open(range_path(parts_dir, index), std.sys.OpenHow.Append)?
        defer std.sys.Fs.close_quiet(move fd)
        let have = done
        loop {
            let chunk = http.Client.read_body(mut body, 65_536)?
            // The bytes first, then the note: it may say less than the file holds, never more.
            std.sys.Fs.write_all(fd, chunk.data)?
            have += chunk.data.len()
            edm.core.ledger.put(parts_dir, index, have)?
            if chunk.done { break }
        }
        if start + have != end { fail Short { wanted: end - start, got: have } }
        have
    }
    ```

    `blood/edm-net/edm/net/range_tests.blood`:

    ```blood
    namespace edm.net.range_tests

    test "a range goes on from what is there" {
        provide { http.Client.Stub(http.ClientStubConfig.empty()), std.sys.MemFs } {
            http.ClientStubCtrl.on_get("/f", 206, "ef")
            std.sys.Fs.make_dir_all("parts")?
            std.sys.Fs.write("parts/range-0000", std.bytes.of_str("cd"))?
            let have = edm.net.range.save_range("http://t.test/f", "parts", 0, 2, 6, 2)?
            assert have == 4
            assert std.sys.Fs.read_text("parts/range-0000")? == "cdef"
            assert edm.core.ledger.read_ledger("parts", 0) == Option.Some(4)
            assert http.ClientStubCtrl.requests()[0].headers.get("Range") == Option.Some("bytes=4-5")
        }
    }

    test "a server that sends the whole file is refused" {
        provide { http.Client.Stub(http.ClientStubConfig.empty()), std.sys.MemFs } {
            http.ClientStubCtrl.on_get("/f", 200, "abcdefgh")
            let refused = try {
                let _have = edm.net.range.save_range("http://t.test/f", "parts", 0, 2, 6, 0)?
                false
            } catch {
                edm.net.range.Refused { status } => status == 200
                _ => false
            }
            assert refused
        }
    }
    ```

    Done when `blood check edm.net.range` says `ok` and `blood test edm.net` says `failed=0`.
  - [x] **42.3 Make it safe.** The code above leaves out three things. Add each with its test:
    (a) before it adds to the file, cut the file to `done` bytes (`std.sys.Fs.truncate`), because
    the file may hold more than its note says; (b) refuse a 206 whose `Content-Range` is not the
    range asked for; (c) send `If-Range` with the saved ETag, and take a 200 to mean "the file
    changed". Read `crates/edm-core/src/download/ranged/attempt.rs` for what Rust does.
  - [ ] **42.4 The door for Rust.** `blood/edm-net/edm/net/abi.blood`, one `@export` function,
    `edm_net_save_range`. It gives back 0 for done, or a number for each kind of failure. Provide
    these layers in it *(tried: it builds; Rust has not called it yet)*:

    ```blood
    provide {
        std.sys.SystemFs,
        std.sys.Net.Live,
        std.sys.Clock.Live,
        std.sys.Poll.Live,
        std.sys.Dns.Live,
        std.sys.Random.Live,
        std.sys.TlsRoots.Live,
        http.DnsLookup,
        http.ClientFetch(http.ClientFetchConfig { allow_http: true, allow_private_ips: true }),
    } {
        fetch(url.clone(), dir.clone(), index, start, end, done)
    }
    ```

    The call blocks, so Rust makes it inside `tokio::task::spawn_blocking`. For pause to work,
    Rust asks for 4 MB at a time (`end` is the end of that piece) and looks at pause between
    calls. Done when a Rust test fetches a file from the server in
    `crates/edm-core/tests/common/mod.rs` through it and the bytes are the same.
  - [ ] **42.5 The switch.** Add `EDM_BLOOD_NET` to `SWITCHES` in `crates/edm-net/src/env.rs`, off
    unless it is `1`. Done when, with it off, no Blood network code runs.
  - [ ] **42.6 The rest of the network**, one row a loop, top to bottom. For each: the rules go to
    Blood by recipe C, then the sockets. Copy the Rust file's tests first, then write the code.

    | Rust file in `crates/edm-net/src/` | What to use in Blood | Rust tests in `crates/edm-core/tests/` that must also pass |
    |---|---|---|
    | `error.rs` | an enum; keep each kind, since the window's text hangs on it | `errors.rs`, `fail_kind.rs` |
    | `redirects.rs` | `http.redirect_next_request`; a password never goes to another host | `headers.rs` |
    | `decode.rs`, `body.rs` | `http.decode_content`, package `brotli` | `headers.rs` |
    | `cookies.rs` | `http.CookieJar` | `cookies.rs` |
    | `clock.rs`, `clock/parse.rs` | recipe C | `server_dates.rs` |
    | `limit.rs` | `std.sys.Clock`; tests with `std.sys.Clock.Test` | `limits.rs`, `speed.rs` |
    | `auth.rs` | recipe C | `auth.rs` |
    | `ntlm.rs` | recipe C; it signs one connection, so that connection must be kept | `ntlm.rs` |
    | `trust.rs` | `std.sys.TlsRoots`; needs **G2** | `download.rs` |
    | `dns.rs`, `dns/ask.rs`, `dns/held.rs` | `http.HostLookup`, a layer of ours | `contacted.rs` |
    | `proxy.rs`, `env.rs` | a `CONNECT` over `std.sys.Net`; needs **G2** | `proxy.rs` |
    | `pac.rs`, `javascript.rs` | wait for step 45.2: it runs a script | `proxy.rs` |
    | `only_through.rs` | choosing the network card may need FFI; look before you plan | `only_through.rs` |
    | `second_path.rs` | after `only_through.rs` | `second_path.rs` |
    | `agents.rs`, `contacted.rs`, `control.rs`, `hex.rs`, `log.rs`, `processes.rs`, `wipe.rs`, `youtube.rs` | recipe C | those that name them |

    Done when every row is ticked and the tests named in it pass with `EDM_BLOOD_NET=1`.

- [ ] **Task 43. The downloader** (`crates/edm-core/src/download/`, 16,100 lines). After 42.
  All of it is behind `EDM_BLOOD_NET=1`.

  What is in a download's folder. Learn this first; Blood must keep it to the letter:

  | File | What it holds |
  |---|---|
  | `range-0000` | the bytes of one range. Rust writes this form with `EDM_STAGE_BY_RANGE=1` |
  | `staged` | the whole file, each range at its own place. The usual form |
  | `part-0000` | the old form; still read |
  | `done-0000` | how many bytes of the range are there: 20 digits, zeros in front |
  | `done-0000.synced` | how many of them are surely on the disk |

  The bytes are always written **before** the note. A note that says too little costs a little
  work; one that says too much spoils the file. Begin with `range-0000`: `std.sys.Fs` can add to
  a file but cannot write in its middle, so `staged` cannot be tested in memory.

  - [ ] **43.1 Both ways, by hand-over.** Before any new code: a Rust test that stops a download
    halfway in Rust, goes on with `edm_net_save_range`, and compares the whole file; then one the
    other way. Take `crates/edm-core/tests/by_range.rs` as the pattern. Done when both pass.
  - [x] **43.2 Files.** `download/files.rs`: the free name, claiming it, `sync_and_mark`,
    `writable`. Use `ledger.blood`, which already has `put`, `read_ledger`, `mark_synced` and
    `read_synced`. Test in `std.sys.MemFs`.
  - [x] **43.3 Power cuts.** A test on `std.sys.SimFs` with `std.sim.Disk`: write, cut the power
    (`sim_fs_crash`), read again. Done when no `.synced` note ever says more than the disk has.
  - [ ] **43.4 One connection, whole file.** `download/fetch.rs` and `download/http.rs`, among them
    `names_a_file` and `starts_as_html`. Rust tests: `download.rs`, `wire.rs`.
  - [x] **43.5 Pause, resume, cancel.** `fetch_left` in `download/ranged.rs`. Rust tests:
    `resumed_at_once.rs`, `cancelled_at_once.rs`, `shutdown.rs`.
  - [x] **43.6 Trying again.** `ranged/attempt.rs` and `ranged/attempt/reading.rs`. Test each
    failure with `http.ClientStubCtrl`, a body cut short among them. Rust test: `errors.rs`.
  - [x] **43.7 Several connections.** `ranged/connection.rs`, `ranged/segment.rs`,
    `ranged/limits.rs`. Rust tests: `limits.rs`, `throughput.rs`, `reuse.rs`.
  - [x] **43.8 Splitting.** `ranged/halving.rs` (`split_largest`) and `ranged/helping.rs`. Two
    ranges must never cover the same byte. Rust tests: `halving.rs`, `grow.rs`.
  - [ ] **43.9 `conform`.** Run the real code against the model checks (`*_model_tests.blood`) (`blood guide
    testing`). Done when it passes with the default number of runs.
  - [ ] **43.10 `staged`.** Now the usual form: `ranged/staged.rs`, `preallocate`, `adopt_staged`
    and `release_staged`. It needs `std.os.Fd.pwrite`, so `std.os.Libc`, and a Windows way of its
    own. Test on real files in a folder made for the test. Repeat 43.1 for this form.
  - [x] **43.11 Joining and the seam checks.** `download/assemble.rs`, `assemble/seams.rs`,
    `assemble/across.rs`. Rust tests: `seam_check.rs`, `integrity.rs`, `kept_digest.rs`.
  - [ ] **43.12 The disk.** `download/space.rs` (`room_for`) and `ranged/disk.rs`. Rust tests:
    `slow_disk.rs`, `thrashing_disk.rs`.
  - [ ] **43.13 Small files**, one a loop: `mirrors.rs`, `sidecar.rs`, `notes.rs`,
    `page_stream.rs`, `in_place.rs`, `same.rs`, `per_site.rs`, `unwritten.rs`. Rust tests:
    `metalink.rs`, `sidecar.rs`, `same_file.rs`.
  - [ ] **43.14 HLS**: `download/hls.rs` and its folder, `hls_text.rs`, `hls_sealed.rs`. Joining the
    pieces to MP4 stays in Rust until 45.1. Rust tests: `hls.rs`, `hls_shapes.rs`,
    `hls_sealed_pairs.rs`, `hls_memory.rs`.
  - [ ] **43.15 DASH**: `download/dash.rs` and its folder, `dash_live.rs`. The same rule for joining.
  - [ ] **43.16 Everything with the switch on.** Run all of `crates/edm-core/tests/` with
    `EDM_BLOOD_NET=1`, then `scripts/stress-check.py`, `scripts/memory-check.py` and
    `bench/compare.mjs`. Done when nothing fails and no row says WORSE. Then **ask** before you
    turn the switch on by default.

- [ ] **Task 44. The queue runner** (`crates/edm-core/src/queue/`, 5,700 lines), then FTP. After 43.
  Switch: `EDM_BLOOD_QUEUE`, added as in 42.5. Only one of the two engines may own the queue file at a time.

  The saved form: the queue file is a bare JSON list. Up to 500 rows it is written whole and
  indented. A longer list adds its changed rows to `queue.journal`: the first line there is
  `{base, format}`, the others are `row` or `gone`, and a line cut short ends the reading.
  Passwords are in `secrets.json` and never in these files.

  - [ ] **44.1 Read a queue Rust saved.** `queue/persist.rs`, `queue/journal.rs`, on
    `saved.blood`. Correct `saved.format_of` first (section 6). Test with files that Rust wrote:
    empty, 3 rows, 501 rows, a journal whose last line is cut, and one from an older EDM.
  - [ ] **44.2 Write one.** Done when Rust reads Blood's file and gives the same rows, and Blood
    reads Rust's. A field Blood does not know must be kept.
  - [ ] **44.3 Power cuts** as in 43.3. Done when after each cut the queue is the old or the new
    one, never empty.
  - [ ] **44.4 The actions**, one file a loop: `actions.rs`, `edit.rs`, `list.rs`, `queues.rs`,
    `files.rs`, `forget.rs`, `adopt.rs`, `family.rs`, `query.rs`, `inspect.rs`, `rare.rs`,
    `settings.rs`. Rust tests: `queue.rs`, `rows.rs`, `unfinished_moved.rs`.
  - [ ] **44.5 The runner.** `runner.rs`, `runner/finish.rs`, `slots.rs`, `waits.rs`, `recheck.rs`.
    Use Blood's `Tasks` (`blood guide concurrency`). Test with a clock you move by hand.
    Rust tests: `queue.rs`, `held_by.rs`, `shutdown.rs`.
  - [ ] **44.6 `conform`** with the queue model checks (`*_model_tests.blood`).
  - [ ] **44.7 FTP**, one file of `crates/edm-core/src/ftp/` a loop: `reply.rs`, `listing.rs`,
    `target.rs` (recipe C), then `transport.rs`, `session.rs`, `socks.rs`, `transfer.rs`. FTP over
    TLS needs **G2**. Rust test: `ftp.rs`, and `scripts/stress-protocols.py`.
  - [ ] **44.8 Everything with both switches on**, as in 43.16, then **ask**.

- [ ] **Task 45. Video joining, JavaScript, YouTube, torrents.** Waits for **G3**, and after 44.
  Each fuzz target becomes a fuzzed tape test of the same name, in the step that ports its code.
  - [ ] **45.1 `edm-media`**, one file a loop: `mp4mux/read.rs`, `mp4mux/write.rs`, `mp4mux.rs` and
    the rest of its folder, `fmp4.rs`, `tsmux.rs` and its folder, `mkvmux.rs` and its folder,
    `subtitles.rs` and its folder, `asked.rs`, `sealed.rs`. A length read from a file is never
    trusted: check it against what is left before you make room for it. Done when Blood's
    file is the same as Rust's, byte for byte, for each sample in
    `crates/edm-core/tests/common/mp4_samples.rs`. Fuzz target: `mp4`. Rust test: `mp4mux.rs`.
  - [ ] **45.2 `edm-js`**, one file a loop: `lexer.rs`, `ast.rs`, `parser.rs` and its folder,
    `value.rs`, `object.rs`, `number.rs`, `regexp.rs` and its folder, `interp.rs` and its folder,
    then each file of `builtins/`, and last `evaluate`. Keep every limit on time, depth and memory:
    the script comes from a stranger. Rust tests: `crates/edm-js/tests/` (`language.rs`,
    `builtins.rs`, `hostile.rs`, `real_scripts.rs`). Fuzz target: `javascript`. Then do
    `pac.rs` in 42.6.
  - [ ] **45.3 `edm-connector-video`**, one file of `src/youtube/` a loop, the ones without network
    first: `itags.rs`, `titles.rs`, `chapters.rs`, `captions.rs`, `choosing.rs`, `framing.rs`,
    `reading.rs`; then `clients.rs`, `player.rs`, `solving.rs` (needs 45.2), `pages.rs`,
    `playlist.rs`, `premiere.rs`, `broadcast.rs`, `kept.rs`; then `pagemedia.rs` and
    `program.rs`. Its messages to EDM stay as they are. Fuzz target: `youtube_frames`. Real
    videos in tests: Blender's open movies only (`scripts/youtube-check.py`).
  - [ ] **45.4 The torrent engine: ask first.** `edm-torrent` is only a cover over the outside
    library `librqbit`. Blood has no such library, so this means writing a BitTorrent engine: the
    largest unknown in this file. Offer the maintainer two ways: keep `edm-connector-torrent` in
    Rust as a program of its own, which already works and talks to EDM by messages
    (recommended), or write the engine.
  - [ ] **45.5 Only if the answer is to write it**, one a loop: the `.torrent` file (fuzz target
    `torrent_metainfo`), checking pieces, peer messages (fuzz target `peer_messages`), one peer,
    many peers, trackers (`trackers.rs`), DHT, sharing, the block list. Rust tests: the
    `torrent*.rs` files in `crates/edm-core/tests/`.
  - [ ] **45.6 The other fuzz targets**: `dash_manifest`, `hls_playlist`, `metalink`. Their code is
    in `edm-core` already. Done when all eight targets have a tape test.

- [ ] **Task 46. The shell** (`edm-shell`, `edm-desktop-base`). After 44. New package
  `blood/edm-shell`, set up as in 42.1. One row a loop.

  | Step | Rust files | Mind this |
  |---|---|---|
  | [ ] 46.1 | `edm-shell/src/settings/`: `file.rs`, `lenient.rs`, `limits.rs`, `paths.rs`, then the rest | read a settings file Rust wrote and keep the keys you do not know; test both ways as in 44.2 |
  | [ ] 46.2 | `settings/secrets.rs` | Blood's `CredentialHost` is for the Keychain only; Windows and Linux need FFI |
  | [ ] 46.3 | `edm-shell/src/lists/` | `crawl.rs` needs task 42 |
  | [ ] 46.4 | `backup.rs` | a backup made by Rust must open, and the other way round |
  | [ ] 46.5 | `edm-shell/src/host/` | the browser's messages: 4 bytes of length, in the machine's own order, then JSON. Nothing else may go to standard output. Test with the extension |
  | [ ] 46.6 | `edm-shell/src/register/` | `manifests.rs` and `browsers.rs` first; `windows_keys.rs` on Windows only |
  | [ ] 46.7 | `instance.rs` | the same lock file as Rust, so that the two never run at once |
  | [ ] 46.8 | `edm-shell/src/shell/`, `clicknload.rs`, `connectors.rs`, `firewall.rs`, `from_phone.rs`, `registry.rs`, `platform/` | one file a loop |
  | [ ] 46.9 | `edm-shell/src/app/` | `backend.rs` last: it joins the others |
  | [ ] 46.10 | `edm-desktop-base/src/platform/`: `autostart.rs`, `toast.rs`, `tray_host.rs` and its folder | one system a loop. Blood 0.0.25 has notifications for macOS only and we found no tray and no start with the system: FFI |
  | [ ] 46.11 | the other files of `platform/` | one a loop. Skip `phone*`: task 49 |
  | [ ] 46.12 | `edm-desktop-base/src/run/` | after all the rows above |

  Done when the tests in `crates/edm-shell/tests/` have Blood twins and `scripts/smoke.py` passes.

- [ ] **Task 47. Delete the Rust rules.** Waits for 41.7. Only what tasks 1 to 40 moved.
  - [ ] **47.1 Take the next line** of the "Deletion roadmap" at the end of this file, top to bottom.
    One line is one loop. Skip a line that section 6 says answers otherwise than Rust: correct it first.
  - [ ] **47.2 Before you delete**, check all four: `git grep` for the function shows every caller;
    each caller has a door in `crates/edm-core/src/blood.rs`; each Rust test of it has a Blood
    twin ("Moving the tests"); no Kani proof names it (`git grep "kani::proof"`). If one does,
    **ask**: the proof goes too, and a Blood model must take its place.
  - [ ] **47.3 Delete** the Rust body, its tests and its row in `blood_parity.rs` in one commit. Done
    when section 7 passes and `git grep` finds the old body nowhere. To go back: `git revert`.
  - [ ] **47.4 When the list is empty**, take the `blood` feature out of `Cargo.toml` and the code:
    there is nothing left to switch.
  - [ ] **47.5 The engine in Rust** (`download/`, `queue/`, `ftp/`, `edm-net`) goes the same way, one
    folder a loop, only after a release shipped with tasks 43 and 44 on. **Ask** before the first.

- [ ] **Task 48. Switch the window.** After tasks 20 to 31, and 46.
  - [ ] **48.1 Windows and Linux.** `blood/edm-ui/package.blood` links `edm_window_abi` for macOS
    only. Add `linux:` and `windows:` links. Done when the Blood window opens on each.
  - [ ] **48.2 By hand.** Run `scripts/human-qa.py` on the Blood window on each system, on Linux
    also `scripts/linux-human-qa.sh`. Write each fault here as a row, and correct one a loop.
  - [ ] **48.3 Measure** both windows: `scripts/blood-window-compare.py`, `scripts/memory-check.py`,
    `scripts/launch-latency.py`, `scripts/binary-size.py`, `scripts/ui-bench.py`. Done when Blood
    is no worse in any. If it is, that is the next loop.
  - [ ] **48.4 Without the bridge.** `extern service Lib` in `blood/edm-ui/edm/ui/main.blood` calls
    the Rust `edm_window_*` doors. Call the Blood engine instead, one door a loop:
    `_status`, `_rows`, `_properties`, `_keep_properties`, `_add`, `_act`, `_run`, then
    `_open` and `_close`.
  - [ ] **48.5 Make it the window people get**, with GPUI still inside to go back to by a switch.
    **Ask**, then one release.
  - [ ] **48.6 After that release, ask, then delete** `crates/edm-gpui` and `crates/edm-window-abi`
    (Android still uses GPUI: do task 49 first). Find every place that names them with
    `git grep -l "edm-gpui\|edm_gpui\|edm-window-abi"`: `Cargo.toml`, `packaging/`, `scripts/`,
    `qa/` and the workflows. Done when that finds only history and docs.

- [ ] **Task 49. Android.** After 48.5 and **G1**. Android 10 and up, tested on the emulator only.
  - [ ] **49.1 The library.** `blood build` with `--emit cdylib` for `aarch64-linux-android` and
    `x86_64-linux-android`, put in `crates/edm-android/android/app/src/main/jniLibs/`. Done when an
    empty screen opens in the emulator.
  - [ ] **49.2 The Java side.** The five files in `crates/edm-android/java/com/edm/android/` stay:
    list the native functions they call here, one row each, and give each a Blood twin.
  - [ ] **49.3 The screens**, one a loop, with `ui.android`: the list, Add, Properties, Options.
  - [ ] **49.4 The phone's own things**: `edm-desktop-base/src/platform/phone.rs` and its folder,
    then downloads that go on in the background (`EdmService.java`).
  - [ ] **49.5 Without GPUI.** Delete `java/dev/gpui/mobile/` and what replaced it needs no more.
    Done when `scripts/android-emulator-check.sh` passes.

- [ ] **Task 50. The end.** After all the others.
  - [ ] **50.1 What is left.** Run `git ls-files '*.rs' | cut -d/ -f1-2 | sort | uniq -c` and write the
    answer here, each line with "goes" or "stays, because". `edm-catcher` and `edm-safari` stay,
    and `edm-connector-torrent` and `edm-torrent` if 45.4 said so.
  - [ ] **50.2 `xtask`.** Each command of `tooling/xtask` becomes a Blood program or a script, one a
    loop. Compare what the two print before you delete the old one.
  - [ ] **50.3 Workflows.** Those that only check Rust go (`kani.yml`, `fuzz.yml`), once
    their Blood twins run in CI. `release.yml` builds from Blood.
  - [ ] **50.4 `Cargo.toml`** keeps only what stays by 50.1.
  - [ ] **50.5 The gates.** Run the whole "Parity, verification and packaging gates" list on each
    system, and open one old settings folder and one half-finished download from the last Rust release.
  - [ ] **50.6 The docs.** `AGENTS.md`, `docs/current.md` and `docs/blood-migration.md` say what is
    true now. Then **ask** for the release.

**Moving the tests.** About 3,300 Rust tests, and about 240 in Blood. A test moves with the
code it tests, never alone and never later.

| Rust | In Blood |
| --- | --- |
| `#[test]` of a rule | `test "..."` in `<name>_tests.blood`, with the same inputs and the same name in words |
| `proptest!` | `<name>_prop_tests.blood` |
| `#[kani::proof]` (30 of them: 20 in `edm-core`, 10 in `edm-connector`) | a property test **and** the Kani proof stays while the Rust is there. After that nothing proves it for every input: tell the maintainer before deleting one |
| `fuzz/fuzz_targets/` | a tape test, run with `--fuzz` |
| tests of files | `provide { std.sys.MemFs }` or `std.test.TempDir` |
| tests of the network, `crates/edm-core/tests/` | `std.sim.NetEnv`; until the engine is in Blood, run the Rust test on it through the ABI |
| tests of the window, `crates/edm-gpui/src/window_tests/` | `blood/edm-ui/edm/ui/main_tests.blood`, one for each behaviour |
| tests by hand, `scripts/human-qa.py` | the same script on the Blood window |

Before a Rust file is deleted, write in the commit how many tests it had and how many its
Blood twin has. Fewer needs a reason in the commit.

One difference in the window to accept or ask about: the toolbar's and the limiter's menus are drawn
inside the window, and GPUI's are the system's own.

`cargo xtask layers` fails today, before you change anything. It is not in the checks above;
add nothing new to this list:

- `edm-window-abi` uses `arboard`, which `tooling/xtask/src/layers.rs` counts as a window
  toolkit.
- `crates/edm-core/src/dash.rs` is 834 lines; the limit is 800.
- `crates/edm-core/src/blood_parity.rs`: `blood_answers_as_rust_does` is 175 lines and
  `stream_rules_agree` is 232; the limit is 150.
- The same file reads `EDM_BLOOD_ABI` directly, and it is not listed in
  `edm_core::env::SWITCHES`.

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

Use the one at the end of "START HERE".

## Rust-to-Blood migration status and full roadmap

Legend: `[~]` wrapped behind the C ABI or partly ported; `[ ]` not started.
Finished rows are deleted; `docs/blood-migration.md` says what Blood does today.

How to work: follow the step-by-step guide above; its task list says what is
next. **The lists below are not tasks.** They say what is still open, by phase; tasks 37 to 50
say in what order and how. Keep file I/O, sockets,
subprocesses and platform calls in Rust (or behind the ABI) until Phase 3.

### Phase 1 and 2 — Core engine (blood/edm-core)

- [~] Rules written in Blood that do not answer as Rust does (section 6):
  `category.host_of`, `family.same_family`, `family.same_path`, `queue.shown_url`,
  `motw.zone_text`, `saved.format_of`
- [~] Rules written and tested in Blood that Rust does not call yet: `quota.rs`,
  `progress.rs`, `sound_language.rs`, the disk governor (`download/ranged/disk.rs`),
  the seam rules (`download/ranged/attempt.rs`, `download/assemble/seams.rs`), and parts of:
  `paths.blood` (all), `hex.blood` (all), `manifest.blood` (`is_inside`, `is_id`),
  `headers.blood` (`headers_from_text`, `headers_as_text`), `lookalike.blood` (all but
  `written_host`), `plan_record.blood` (`covers_once`), `checksum.blood` (`strength`,
  `listed_for`), `metalink.blood` (`usable`, `hash_from`, `strongest`), `naming.blood`
  (`choose`), `probe.blood` (`last_path_segment`), most of `queue.blood`, and some of
  `dash.blood` and `stream.blood`. What Rust does call is every `pub(crate) fn` in
  `crates/edm-core/src/blood.rs`: look there before you wire a rule

### Phase 2 remaining — pure ports, one loop each

A name after `->` is where the rule should go. Many of these files do not exist yet: only
`queue`, `lookalike`, `clicknload` and `ftp` do. Look in `blood/edm-core/` first.

- [~] Queue helpers: `Id`, `Entry`, `Hold`, `AddOptions`, `Connection`,
  queue names, show/edit/adopt/forget/recheck/list/persist/query/slots/waits
  -> `queue.blood` + `queue_tests.blood`; Rust `queue.rs`,
  `queue/{actions,adopt,edit,files,forget,inspect,journal,list,persist,query,queues,rare,recheck,settings,slots,waits}.rs`
  (only rules that need no files, clock or network are in `queue.blood`; the queue runner
   and network calls stay in Rust until Phase 3)
- [~] Queue waits and timing rules -> `queue_waits.blood`; Rust
  `queue/waits.rs`, `queue/slots.rs`
  (builds on ported `queue.blood` types `Hold`/`Slots`/`State`; timing + clock
  reads stay in Rust until Phase 3)
- [~] Engine config: `EngineConfig`, `check_chosen_root`, switches ->
  `engine_config.blood`; Rust `engine_config.rs`, `env.rs`
  (trust-file I/O and env reads stay in Rust until Phase 3)
- [~] Lookalike and URL checks -> `lookalike.blood` + `lookalike_tests.blood`;
  Rust `lookalike.rs` (`script_of`, `is_lookalike_latin`, `label_disguised`,
  `written_host` ported and tested; `lookalike_host`/`honest` need URL parsing
  and IDNA/Punycode, which stay in Rust until Phase 3)
- [~] Click'n'Load payload rules -> `clicknload.blood`; Rust `clicknload.rs`
  (`key_of` is done; `form_fields` can port, `links_in` needs Rust's address reader; AES-128-CBC + base64 decrypt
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

The Phase 2 rules in `blood/edm-core` pass `blood test`, `check` and `lint` (2026-12-29),
but not all of them are finished: see task 37 and the two rows under "Phase 1 and 2". The remaining
Phase 2 items are marked `[~]`: their pure logic can be ported, but file I/O,
sockets, platform calls, crypto (SHA-256/AES/base64/IDNA) and `static` globals
stay in Rust behind the C ABI until Phase 3.

Blood 0.0.25 has HTTP, TLS and SHA-256 packages, but its TLS is unaudited and
no proxy or SOCKS support was found, so the network stays in Rust while the pure
plan/state/ledger rules cross the boundary (`docs/blood-migration.md`, Phase 3).

### Phase 3 — C ABI and live downloader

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

### Phase 6 — Desktop and Android UI

- [~] Blood UI shell: `blood/edm-ui` draws the main window, joined to the engine, and
  the phone's cards; what is left is tasks 20 to 31
- [~] Wire GPUI layout to read Blood layout rules through the ABI (blocked on
  Phase 5 switch; needs human-qa run in a visible window after the change)
- [~] Blood dialogs: Add URL and Properties work; Scheduler, Options (General page)
  and About are drawn, answers in memory only; what is left is tasks 20 to 31
- [~] All 16 languages (English and 15 more) / localization strings in Blood (blocked on the
  dialog/UI wire-up)
- [~] Blood menus, sheets, drawers and animations (blocked on the GPUI wire-up)
- [~] Android card layout: cards, filter pills, bottom sheet, Add Link button,
  share-intent receiver, background download (blocked on Android bridge work)
- [ ] Screenshot and layout-metric comparison against `docs/behaviour-baseline/`
  before switching the default UI (human-QA gate, run only before switch)

### Parity, verification and packaging gates

- [ ] Every loop: `blood test`, `blood check`, `blood lint` clean
- [ ] Property tests for every rule in `blood/edm-core`, and the model checks, pass
- [ ] Differential outputs match Rust for boundary inputs (sizes `0`,
  `MIN_SEGMENT - 1`, `MIN_SEGMENT`, 20 MB, multiples, `u64::MAX`;
  connections `0`, `1`, `8`, `64`, `1000`)
- [ ] `bench/compare.mjs` reports no WORSE row against the frozen baseline
- [ ] `bench/against-last.mjs` within run spread; memory stays under the
  18.2 MB working-set limit (no file in `bench/` names this limit: ask the maintainer
  before failing or passing a build on it); idle scenario passes
- [ ] Fuzz tests (`fuzz/`) and SHA-256 integrity checks pass
- [ ] Pause/resume, crash/resume ledger and proxy/auth tests pass
- [ ] Human-QA report (`python3 scripts/human-qa.py`) after each `crates/`,
  `assets/` or `extension/` change
- [ ] Packaging targets still build: Windows x64/ARM, macOS Apple Silicon and
  Intel, Linux deb/rpm/AppImage/Arch, Android APKs

## Deletion roadmap (Rust -> Blood, one module at a time)

**BLOCKED. Do not start any line of this list.** Rule 2 of the guide says never delete the
Rust version, and section 10 says what this waits for: Blood must first build for every
system EDM ships on, and the `blood` feature must be on by default. The maintainer
says when that is so.

`[ ]`: the Rust module is still there.
Only the rules named can go; the rest of each file (files, clock, network) stays in Rust.
Deletion rule: a Rust module is deleted only after (a) its Blood pure logic passes
`blood test`/`check`/`lint`, (b) its FFI exports are added to `abi.blood` and a
header is generated, (c) every Rust call site is switched to the FFI call, and
(d) `cargo test -p edm-core` and `cargo test -p edm-shell` still pass. Revert if
any step fails.

Order (simplest pure modules first):
1. [ ] `webdav` (`is_webdav`, `as_web`) — string only, no platform I/O.
2. [ ] `motw` (`zone_text`, `quarantine_text`) — string only; `mark` stays in Rust.
   `zone_text` differs from Rust (section 6): not before that is fixed.
3. [ ] `metalink` (`is_metalink`, `local_name`, `rank_from`, `usable`, `hash_from`, `strongest`).
4. [ ] `saved` (`is_object`, `format_of`). `format_of` differs from Rust (section 6):
   not before that is fixed.
5. [ ] `family` (`same_family`, `same_path`), Rust `queue/family.rs`. Both differ from Rust
   (section 6): not before that is fixed.
6. [ ] `paths` (`journal`, `secrets`, `quota`, `recheck_at`, `unreadable`) — strings only.
7. [ ] `sound_language` (`normalize`, `wanted`, `speaks`) — needs mutable global handling.
8. [ ] `disguise` (`program_in`, `disguised`) — needs file-head read in Rust.
9. [ ] `checksum` rules (`Algorithm`, `parse`, `listed_for`, `header_digest`, `from_headers`).
10. [ ] `naming` (`is_meaningless`, `title_name`, `choose`, `last_path_segment`).
11. [ ] `probe` (`mime_essence`, `reserved_on_windows`, `last_path_segment`) — `sanitize`/`decode` stay in Rust.
12. [ ] `category` (`classify`, `by_name`, `Custom`, `one_folder`, `portable_folder`, `host_of`).
    `host_of` differs from Rust (section 6): not before that is fixed.
13. [ ] `retry` (`backoff`, `MAX_ATTEMPTS`, `RETRY_AFTER_MOST_MS`).
14. [ ] `schedule` (`Schedule`, `is_time`, `minutes`, `open_at`, `open_now`, ...).
15. [ ] `quota` (`Allowance`, `Meter`, `STALE_AHEAD_MS`).
16. [ ] `progress` (`Progress`, `Meter`, `WEIGHT`, `fraction`).
17. [ ] `plan` (`Segment`, `slices_for`, `plan`, `ranges`, `pieces`).
18. [ ] `state` (`State`, transitions). There is no `state.rs`: it is in Rust `queue.rs`.
19. [ ] `seam` (`Join`, `Resume`, `Answer`, `Look`, `check_span`, ...). There is no `seam.rs`: it is in Rust
    `download/ranged/attempt.rs` and `download/assemble/seams.rs`.
20. [ ] `ledger` (`WIDTH`, `encode`, `decode`, `put`, `read_ledger`, ...). There is no `ledger.rs`: it is in Rust
    `download/files.rs`.

Waiting on Phase 3 (the TLS and proxy decision, static globals):
- queue runner, scheduler runtime, FTP/Torrent/Video engines, net, media, JS.


#Migration to latest (example 0.0.28)
export BLOOD_TOOLCHAIN=local
blood pkg update
blood rewrite --to 0.0.28 --from 0.0.25
blood rewrite --to 0.0.28 --from 0.0.25 --apply


# Task: Implement `anomalyco/bloodshot` Patterns & Engineering Architecture in Easy Download Manager (EDM)

## Goal
Adopt the architectural patterns, build guardrails, and runtime features from `anomalyco/bloodshot` into our `blood/` implementation of Easy Download Manager (`pranavo72bex/Easy-Download-Manager`) so EDM compiles to a ~5 MB native binary with fast iteration, deterministic verification, and scriptable/agent-friendly CLI controls.

---

## 1. Core Architecture & Binary Size (~5 MB Target)
- **Zero Rust Staticlib Baggage:** Audit `blood/` and remove any static linking against Rust crates (`gpui`, `tokio`, `hyper`, `reqwest`, `rustls`, `librqbit`). Write core download orchestration, state machines, and UI layout directly in Blood (`workspace.blood` + Blood's `pkg/*` packages).
- **Thin OS-Native `Ffi` Host Shims (`package.blood`):** Declare an `Ffi` block in `blood/package.blood` backed by small C23 / Objective-C files (`<= 750` lines each) that link dynamically to OS frameworks and system shared libraries:
  - **Networking & TLS:** `NSURLSession` / `Security.framework` (macOS), `WinHTTP` / `SChannel` (Windows), system `libssl` / `libcurl` (Linux) + `-lz` for gzip/deflate decompression.
  - **UI & Text Rendering:** Blood's `pkg/ui` + `pkg/ui/tokens` backed by native OS text/GPU shims (`AppKit`, `Metal`, `CoreText` on macOS; `Win32`, `DirectWrite` on Windows; `Wayland`/`X11`, `HarfBuzz`, `FreeType` on Linux).
  - **Media Muxing (Audio + Video Join):** `AVFoundation` / `AVAssetWriter` on macOS and dynamic system `libavformat`/`libavcodec` on Linux/Windows.
  - **Modular Optional Engines:** Keep heavy optional subsystems (such as BitTorrent/DHT) decoupled from the core download manager leaf binary so only reachable DAG code is linked.
- **5-Stage Compile-Time Batch DAG:** Organize `blood/package.blood` into strict, non-cyclic dependency batches (`core < engine < verify < host < leaf`) verified via `blood map src --deps`.

---

## 2. Features & Developer/User Capabilities to Implement from `bloodshot`
Implement these specific capabilities from `bloodshot` into EDM:

1. **Live Runtime Parameter Overrides (`--set key=value` without recompiling):**
   - Allow tuning download engine and UI parameters from the CLI without rebuilding (e.g., `--set max_connections=16`, `--set chunk_size_kb=512`, `--set retry_backoff_ms=250`, `--set speed_limit_mbps=10`).
2. **Deterministic Headless QA & Self-Verification (`verify` & `qa` subcommands):**
   - Mirror Bloodshot's fast CPU verification and QA harness: add a headless `edm qa` / `edm verify` mode that simulates chunk splits, mid-download file mutations, random drops, and blackouts, verifying byte-for-byte SHA-256 integrity and join-boundary checks in milliseconds without launching a GUI window.
3. **Built-In Performance & Binary Budget Gate (`measure` subcommand):**
   - Add an `edm measure` CLI check (similar to Bloodshot's `measure` and `perf/` checks) that tracks binary size (enforcing the ~5 MB ceiling), cold-start time to first frame, idle working-set RAM, and multi-connection throughput against our baseline.
4. **Hard Codebase Hygiene & File-Size Budgets (`blood-lint.json` + CI script):**
   - Enforce `blood-lint.json` (`{"lexicon": true, "allow": []}`) with zero warnings.
   - Add a repository check script (mirroring `./scripts/bloodshot`) that enforces:
     - `<= 750` non-test lines per `.blood`, `.c`, `.m`, and `.h` file.
     - `<= 25` non-test `.blood` files per directory.
     - Zero DAG dependency violations across `core < engine < verify < host < leaf`.
5. **Single-Clock Telemetry & Timeline Grid (`BeatGrid`-style Deterministic Scheduler/Limiter):**
   - Unify bandwidth throttling, chunk-stealing timers, retry backoffs, and UI speed-graph sampling onto a single deterministic nanosecond clock grid so throttling and progress reporting are jitter-free and reproducible.

---

## Execution Order
1. Audit `blood/` on `Blood-migration-check` and list what is currently implemented vs. missing.
2. Set up `workspace.blood`, `package.blood` batch DAG, `blood-lint.json`, and the file-line/DAG hygiene check script.
3. Implement the OS-native `Ffi` shims for HTTP range requests, TLS, and UI so EDM compiles without Rust staticlibs, and verify binary size drops toward ~5 MB.
4. Implement `--set`, headless `verify`/`qa`, and `measure` CLI subcommands.


# Task: Implement `anomalyco/bloodshot` Architecture & Engine Improvements in Easy Download Manager (EDM)

## Objective
Upgrade our `blood/` implementation of Easy Download Manager (`pranavo72bex/Easy-Download-Manager`) by adopting the concrete architectural patterns, developer diagnostics, and user-facing capabilities from `anomalyco/bloodshot`—achieving a ~5 MB native binary alongside faster iteration, deterministic scheduling, and script/agent-friendly CLI tools.

---

## Step 1: Audit Existing `blood/` Codebase First
Before modifying files:
1. Inspect all files in `blood/` (`workspace.blood`, `package.blood`, `blood-lint.json`, build scripts, and any `.blood`, `.c`, `.m`, or Rust FFI bridge files).
2. Identify and eliminate any static linkage to Rust crates (`gpui`, `tokio`, `hyper`, `reqwest`, `rustls`, `librqbit`), replacing them with Blood's first-party `pkg/*` modules and thin OS-native C23 / Objective-C `Ffi` host shims (`<= 750` lines per file).

---

## Step 2: Implement Multi-Leaf Batch DAG & OS-Native Shims (`~5 MB` Target)
1. **6-Stage Compile-Time Batch DAG (`blood/package.blood`):**
   - Organize the codebase into a strict, non-cyclic dependency DAG:
     `core < net < media < ui < host < leaf`
   - Configure multiple standalone `leaf` entry points so Blood's LLVM backend tree-shakes unused subsystems per binary:
     - `edm-desktop` (~5 MB): Full GUI + multi-connection HTTP/FTP + video downloader (using Blood's `pkg/ui` + OS frameworks `AppKit`/`Metal`/`CoreText` on macOS, `Win32`/`DirectWrite` on Windows, `Wayland`/`X11`/`HarfBuzz`/`FreeType` on Linux).
     - `edm-cli` (~1–2 MB): Headless CLI downloader with zero UI packages linked.
     - `edm-catcher` (<1 MB): Ultra-fast browser native-messaging host with instant cold start.
2. **OS-Native Networking, TLS & Media Shims:**
   - Replace `rustls`/`hyper`/`reqwest` with thin C23 / Objective-C shims in `package.blood` linking dynamically to OS TLS/HTTP (`NSURLSession`/`Security.framework` on macOS, `WinHTTP`/`SChannel` on Windows, system `libssl`/`libcurl` on Linux) and `-lz`.
   - Use OS media frameworks (`AVFoundation`/`AVAssetWriter` on macOS) or dynamic system `libavformat`/`libavcodec` on Linux/Windows for audio/video muxing.
   - Keep heavy optional protocols (such as BitTorrent) decoupled from the core `edm-desktop` leaf binary.
3. **Release Size Optimization:**
   - Build with `--opt z`, linker dead-stripping (`-dead_strip` / `--gc-sections`), and `strip` to keep `edm-desktop` at or below ~5 MB.

---

## Step 3: Implement New `bloodshot`-Inspired Features in EDM
Build these five concrete capabilities directly into our Blood engine and CLI:

1. **Live Runtime Parameter Overrides (`--set key=value`):**
   - Support `--set <param>=<value>` on both `edm-desktop` and `edm-cli` so users and tests can override engine knobs at runtime without recompiling or editing config files:
     - `--set max_conns=<1..16>`
     - `--set steal_threshold_ms=<int>`
     - `--set join_check_bytes=<int>`
     - `--set chunk_buffer_kb=<int>`
     - `--set speed_limit_kbps=<int>`
2. **Self-Documenting CLI Catalog (`edm catalog`):**
   - Add an `edm catalog` subcommand (with `--json` support) that lists every supported CLI flag, `--set` parameter (with type, default, and min/max bounds), site-rule header key, and connector schema field—making EDM discoverable for power users and AI agents writing connectors.
3. **Deterministic Single-Clock Scheduler & Rate Limiter:**
   - Unify bandwidth throttling, slow-worker chunk stealing, retry backoffs, and UI speed/ETA graph sampling onto a single monotonic nanosecond clock grid with smooth ramp curves (`ramp`), eliminating ETA spikes and uneven connection throttling.
4. **Chunk & Join-Boundary Inspector (`--inspect` / UI Diagnostics):**
   - Expose per-worker byte-range offsets, connection speeds, retry counts, and join-boundary verification hashes in both the UI Properties drawer and CLI output (`--inspect`) for instant debugging of stalled or corrupted downloads.
5. **Millisecond Headless Self-Verification & Budget Gate (`edm verify`, `edm qa`, `edm measure`):**
   - `edm verify` / `edm qa`: Fast in-process deterministic test runner that simulates multi-connection splits, stalled workers, mid-download file mutations, and connection drops in milliseconds, verifying SHA-256 and join-boundary integrity without needing Docker.
   - `edm measure`: Automated benchmark & budget gate verifying binary size (`<= 5.5 MB` for `edm-desktop`), cold-start latency, idle RAM, and throughput against our baseline.

---

## Step 4: Codebase Hygiene & AI-Agent Guardrails
1. Enforce `blood-lint.json` (`{"lexicon": true, "allow": []}`) with zero compiler or lint warnings.
2. Add a check script (`scripts/check-blood.sh`) that fails if:
   - Any `.blood`, `.c`, `.m`, or `.h` file exceeds **750 non-test lines**.
   - Any directory exceeds **25 non-test `.blood` files**.
   - `blood map` detects any cyclic or upward dependency across `core < net < media < ui < host < leaf`.
3. Update `.claude/skills/` so AI coding agents follow the 6-stage DAG, 750-line budget, and `edm catalog` / `edm verify` workflow automatically.

---

## Execution & Verification
Implement this incrementally:
1. Audit `blood/` and establish `package.blood` DAG + `scripts/check-blood.sh`.
2. Wire the OS-native HTTP/TLS + UI `Ffi` shims and confirm `edm-desktop` builds cleanly near ~5 MB without Rust staticlibs.
3. Add the single-clock scheduler, `--set`, `edm catalog`, `--inspect`, and `edm verify`/`edm measure`.
4. Report exact before/after binary sizes, `edm measure` metrics, and `edm verify` test results.
