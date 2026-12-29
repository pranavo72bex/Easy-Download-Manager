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

Task 10 needs only the first line, and Part 5 has its own checks, written there. For any
other change to `edm-core`, run all of them. Every one must pass before you commit.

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

1. Delete the task from the list below, and its line in the roadmap if it has one. This
   file holds open work only.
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

Open tasks only, in order; finished ones are deleted, so numbers are missing.
`[ ]` is not started, `[~]` is partly done and still has work in it. The order to work in:

1. Task 10, its five steps.
2. Tasks 32 to 36 (Part 6): Blood's own property tests and model checks.
3. Tasks 19 to 31 (Part 5), in number order.
4. Tasks 37 to 40 (Part 7): the rules that need no network.
5. Tasks 41 to 50 (Part 7) are **blocked**: each says what it waits for. Do not start one
   until the maintainer says its gate is open.

Tasks 13 and 17 are not worked on by themselves: what is left of 13 is done in task 30,
and 17 is the sum of tasks 19 to 31. They stay for what they explain.

**Part 3. Write new rules in Blood only**

These live in crates below `edm-core`, which have no way to call Blood yet. Do
recipe C only, and **do not** connect them. Only the Blood line of section 7 is
needed.

- [~] **Task 10.** Subtitle rules. The Rust is `crates/edm-media/src/subtitles.rs`; the
  Blood is four files in `blood/edm-core/stream/`: `timestamp.blood`, `plain.blood`,
  `iso639_2.blood`, `parse_vtt.blood`. None has a test file. Do these steps in order, one
  commit each, and delete a step when it is done:

  1. **`timestamp.blood` has two bugs. Fix them.** Both were seen to fail on 2026-12-29.
     - It looks for `.` first and `,` second. Rust cuts at whichever comes **first in the
       text**. `"00:01,500.7"` must give `1500`; Blood gives nothing.
     - `"00:01.12é"` must give nothing; Blood stops the program.

     This fix was tried in a copy and passed. Replace `find_char` with:

     ```blood
     priv fn first_mark(s: str) -> Option<u64> {
         for i in 0..s.len() {
             if s.byte(i) == 46 || s.byte(i) == 44 {
                 return Option.Some(i)
             }
         }
         Option.None
     }
     ```

     In `timestamp`, replace everything from `let dot =` to the end of `let sep = ...`
     with `let sep = first_mark(trimmed) ?? return Option.None`, and just above
     `let millis = match` add:

     ```blood
         if !millis_str.is_char_boundary(millis_len) {
             return Option.None
         }
     ```

  2. **Write `timestamp_tests.blood`.** Copy the Rust test
     `a_time_too_big_to_count_is_not_a_time`, and add:

     | Text | Answer |
     | --- | --- |
     | `01:02:03.004` | `3723004` |
     | `00:01,500.7` | `1500` |
     | `00:01,5.7` | nothing |
     | `00:01.12é` | nothing |
     | `00:+1.5` | `1005` |
     | `18446744073709551615:00.000` | nothing |

  3. **Write `plain_tests.blood`.** The rule reads the same as Rust. Test at least
     `Hello <i>there</i> &amp;lt; é`, which gives `Hello there &lt; é` (`&amp;` is
     changed last, so `&lt;` stays), a lone `>`, and a `<` that is never closed.
  4. **Write `iso639_2_tests.blood`.** Its 48 codes are the same as Rust's. Copy the Rust test
     `languages_are_named_as_containers_name_them`.
  5. **Write `parse_vtt.blood`** (today it always returns an empty list) and
     `parse_vtt_tests.blood`. Do what Rust does, in this order:
     1. Take every U+FEFF off the front, then change `\r\n` to `\n`.
     2. Cut the text at each empty line (`\n\n`). For each block:
     3. Pass over blank lines at its start. No line left: next block.
     4. If the first line has no `-->`, take the next line instead. If that one has no
        `-->` either, or there is none: next block.
     5. Cut the line at the first `-->`. The start is the left side. The end is the
        first word of the right side (settings may follow it).
     6. Read both with `edm.core.timestamp.timestamp`. If one gives nothing: next block.
     7. The text is the rest of the lines joined with `\n`, tags kept. If the end is not after
        the start, or the text is blank: next block.
     8. At the end, sort by start with `sort_by_key`. Two cues with the same start must keep
        their order: test it.

     Copy the Rust test `a_webvtt_file_is_read_into_cues`. Then test that an empty text,
     `-->`, `é-->é`, a text of only `\n`, and a text that starts with two U+FEFF never stop the program.

**Part 4. Join the Blood window to the real engine**

`blood/edm-ui` now shows and controls real downloads through `crates/edm-window-abi`.
Never test with your own downloads: set `EDM_HOME` to a new empty folder.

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
  (Open and close are done and tested. Not done, in `crates/edm-window-abi/src/services.rs`:
  reading the clipboard (`clipboard()` always answers `None`) and notifications (`say()` is
  empty). Copying **to** the clipboard works. GPUI's `say` is at the end of
  `platform/services.rs` and uses `platform/notify.rs`.)

- [~] **Task 17.** Make the Blood window look and work as the GPUI one. Done so far:
  the main window, the toolbar's and the limiter's menus, the side panel, and
  Properties, Options, Scheduler and About in windows of their own (task 18), with
  Properties inside the main window kept for tests and the phone layout. Asking again for
  an open sheet leaves it as it is, but cannot bring its window to the front: Blood has no
  call to activate a window. The rest is tasks 19 to 31: do those, and delete this one with
  the last of them.

**Part 5. Finish the Blood window** (written down 2026-12-28)

One task, one commit, in this order. The maintainer's rule: it must look **and work**
exactly like the GPUI window. A button that is drawn but does nothing is not done.

Short paths in the tasks: `window/`, `dialogs/` and `options/` are in
`crates/edm-gpui/src/`, and `edm-desktop-base/` is in `crates/`.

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
`Cmds.items` is private, use `cmds.pop()`; the loop reaches an open window with
`Runner.with_window(id, |mut w| ...)`; a key binding must be inside the overlay it
belongs to; `blood show <full name>` prints any library definition, `ui.app.*` too.

- [ ] **Task 19. Small differences in Properties** (`dialogs/properties.rs`): the eye button
  that shows the password; the box borders are brighter than GPUI's; the focused field has
  no ring; lines are closer together (GPUI steps 29 points a line, Blood about 23.5).
  GPUI can also have Properties open for several downloads, each 24 points further
  down and across; Blood holds one, and opening another loses what was typed. The SHA-256
  text cannot be selected, and the password field has no Undo.
- [ ] **Task 20. Right-click menu of a row.** Groups and order: `ROW` in
  `window/reach.rs`; words: `window/rowmenu.rs`; what applies:
  `edm_shell::app::commands::applies`. The groups, with a line between them:
  1. Open file, Open with, Preview, Open folder, Move/Rename, Redownload
  2. Download now, Stop download, Update link, Copy link, Copy magnet, Announce again,
     Add trackers, Copy details, Remove, Delete file
  3. Move to queue, Remove from queue, Move up, Move down
  4. Properties
  5. "Delete file after", a menu of its own, only when a chosen download has its file; its
     times are `delete_after_times()` in `edm-desktop-base/src/view/file_info.rs`

  These names say which command it is: take the exact words from `rowmenu.rs`. An item that does
  not apply is greyed; a group in which no item applies is left out. First check that a right press reaches Blood (`.Down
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
  Blood does not have. No menu-bar call was found in Blood 0.0.25's `ui`
  library, so ask the maintainer where they should go before drawing a way in. The choices
  are already written: `Pick.Menu` in `sheets.blood` lists Options, Scheduler and About, but no
  button opens it.
- [ ] **Task 29. The list.** Sorting by a header; choosing several rows (Shift, Command,
  select all) and acting on them; a person's own categories and queues in the side
  panel; Torrents and Grabber projects; "+1 message" beside the notice; the empty list's
  "Drop a link…" line; the address field's focus ring.
- [ ] **Task 30. The window itself.** Remember its place and size (`window.json`); follow
  the system's light or dark (it draws dark today); the 15 languages besides English
  (`assets/i18n/`, read by
  `edm-desktop-base/src/view/i18n.rs`); reading the clipboard, and notifications
  (task 13). Blood calls to use, all of `ui.Window`: `panel_origin` and `set_panel_origin`
  for the place (they answer nothing or `false` where the system cannot do it; not tried on
  this window yet) and `set_theme` for light and dark. `ui.app.WindowSpec` has no field
  for the place.
- [ ] **Task 31. Last checks before any switch.** Light theme and phone width beside GPUI,
  real clicks and typing by a person, `scripts/human-qa.py`, memory and speed beside GPUI.
  None of these has been run on the Blood window. The other dialogs of GPUI's
  `crates/edm-gpui/src/dialogs/` (download details, complete, batch links, grabber,
  statistics, backup and more) are not drawn either: list them as tasks here first.

**Part 6. Property tests and model checks in Blood** (written down 2026-12-29)

Blood's own package `verify` does both. `blood guide testing` explains it.

| Kind | What it does | Use it for |
| --- | --- | --- |
| Property test | makes up hundreds of inputs, and cuts a failing one down to a small one | a rule: text or numbers in, an answer out |
| Fuzzing | the same for as long as you say, looking for new paths | rules that read text from a server |
| Model check | tries **every** order in which things can happen, up to a size you choose | steps that can mix: write, sync, pause, power cut |

A property test tries many inputs, not all of them. Kani proves the Rust rule for every
input it allows. So a Blood property test does **not** replace a Kani proof: keep both.

- [ ] **Task 32. Add `verify`.** Tried in a copy: the library and the window still build.
  1. In `blood/edm-core/package.blood`, add this line after the `ffi:` line:

     ```blood
     test_deps: [Dep { name: "verify", source: .Blood }]
     ```

  2. `(cd blood/edm-core && blood pkg lock)`. It needs the internet once.
     `blood/package.lock` changes: commit it too.
  3. Run section 7, then `(cd blood/edm-ui && blood check)`.

- [ ] **Task 33. The first property tests.** After task 10 step 1 and task 32. Make the two
  files below; both passed in a copy.

  `blood/edm-core/stream/timestamp_prop_tests.blood`:

  ```blood
  namespace edm.core.timestamp_prop_tests

  test "a time written down is read back" {
      verify.property(seed: 1, trials: 200) { mut t =>
          let hours = t.pick(100)
          let minutes = t.pick(60)
          let seconds = t.pick(60)
          let millis = t.pick(1000)
          let text = "${hours}:${minutes}:${seconds}.${millis / 100}${millis / 10 % 10}${millis % 10}"
          let want = ((hours * 60 + minutes) * 60 + seconds) * 1000 + millis
          edm.core.timestamp.timestamp(text) == Option.Some(want)
      }
  }

  test "any text at all is read or refused" (seed: u64, mut t: std.Tape) {
      let letters = ["0", "9", ":", ".", ",", " ", "+", "é", "x"]
      let text = ""
      for _ in 0..t.pick(24) { text.push(letters[t.pick(letters.len())]) }
      let answer = edm.core.timestamp.timestamp(text)
      assert answer is .None || answer is .Some(_)
  }
  ```

  `blood/edm-core/transfer/plan_prop_tests.blood`:

  ```blood
  namespace edm.core.plan_prop_tests

  test "a plan covers every byte once" {
      verify.property(seed: 2, trials: 200) { mut t =>
          let size = Option.Some(t.uint_span(0, 5_000_000_000))
          let planned = edm.core.plan.plan(size, t.uint_span(1, 32), t.pick(2) == 0)
          let ranges: Vec<(u64, u64)> = []
          for s in planned { ranges.push((s.start, s.end)) }
          edm.core.plan_record.covers_once(ranges, size)
      }
  }
  ```

  The two ways of writing one:
  - `verify.property(seed:, trials:)` answers `true` or `false`. Use it for "written and
    read back is the same".
  - `(seed: u64, mut t: std.Tape)` after the test's name. **Only this kind can be
    fuzzed**: `blood test -k "any text at all" --fuzz 30s`. This one found the `é` bug of
    task 10 by itself, in 94 tries.

  When one fails, it prints a token. Run it again with
  `blood test --replay 'TOKEN'`: copy the whole token, spaces too, inside single quotes.
  Fix the rule, never the test, and add the small input as a plain test.

  **Prove each test can fail.** Break the rule on purpose (change a `60` to `61`), see the
  test fail, and put it back. A test that cannot fail is worth nothing.

- [ ] **Task 34. Property tests for the other rules**, one row a commit. The file goes
  beside the rule and is named `<name>_prop_tests.blood`. Every rule that reads text also
  gets the "any text at all" test, with the letters that rule cares about, and `é`.

  | Blood rule | What must always be true | Rust test to copy the idea from |
  | --- | --- | --- |
  | `transfer/retry.blood` | the wait is never longer than the longest one allowed | `a_retry_after_of_anything_is_read_or_ignored_and_never_waits_long` in `crates/edm-core/tests/fuzz.rs` |
  | `files/checksum.blood` | any text is a digest or refused | `a_digest_of_anything_is_read_or_refused`, same file |
  | `net/metalink.blood` | any text is read or refused; a local name never has a folder in it | `a_metalink_of_anything_is_read_or_refused`, same file |
  | `stream/stream.blood` | any playlist line is read or refused | `a_playlist_of_anything_is_read_or_refused`, same file |
  | `queue/schedule.blood` | any schedule answers | `a_schedule_of_anything_answers`, same file |
  | `text/hex.blood` | `decode(encode(bytes))` is `bytes` | none: write it |
  | `files/manifest.blood` | a path with `..` in it is never inside | `verify_is_inside` in `crates/edm-connector/src/manifest.rs` |
  | `queue/quota.blood` | `used` never goes down inside one period | `verify_meter_roll` in `crates/edm-core/src/quota.rs` |
  | `stream/parse_vtt.blood` | every cue ends after it starts | the `proptest!` in `crates/edm-media/src/subtitles.rs` |
  | every other rule in `blood/edm-core` | the "any text at all" test | none: write it |

  Then the same against Rust: in `blood_parity.rs`, compare the rule on the inputs that
  once failed, not only on tidy ones.

- [ ] **Task 35. The first model check.** After task 32. Make
  `blood/edm-core/transfer/synced_note_model_tests.blood`; it passed in a copy:

  ```blood
  // `done-0003.synced` says how much of a range is on the disk itself. The next run
  // goes on from it without asking the server, so it must never say more than the
  // disk holds, even when the power goes at any moment.
  namespace edm.core.synced_note_model_tests

  @derive(Copy, Eq, Hash, Show)
  struct Disk { written: u64, on_disk: u64, note: u64 }

  @derive(Copy, Eq, Hash, Show)
  enum Act { Write, Sync, Note, PowerCut }

  @derive(Copy)
  struct Notes { sync_first: bool, blocks: u64 }

  impl verify.Model<Disk, Act> for Notes {
      fn init(_m: Notes, mut out: Vec<Disk>) {
          out.push(Disk { written: 0, on_disk: 0, note: 0 })
      }

      fn actions(m: Notes, s: Disk, mut out: Vec<Act>) {
          if s.written < m.blocks { out.push(Act.Write) }
          if s.on_disk < s.written { out.push(Act.Sync) }
          out.push(Act.Note)
          out.push(Act.PowerCut)
      }

      fn step(m: Notes, s: Disk, a: Act) -> Option<Disk> {
          let noted = if m.sync_first { s.on_disk } else { s.written }
          Option.Some(match a {
              .Write => Disk { written: s.written + 1, on_disk: s.on_disk, note: s.note },
              .Sync => Disk { written: s.written, on_disk: s.written, note: s.note },
              .Note => Disk { written: s.written, on_disk: s.on_disk, note: noted },
              .PowerCut => Disk { written: s.on_disk, on_disk: s.on_disk, note: s.note },
          })
      }

      fn check(_m: Notes, s: Disk, mut broken: Vec<verify.FailureId>) {
          if s.note > s.on_disk {
              broken.push(verify.FailureId.invariant("note", .Custom("says more than the disk holds")))
          }
      }
  }

  test "the synced note never says more than the disk holds" {
      let model = verify.spec<Notes, Disk, Act>(Notes { sync_first: true, blocks: 4 })
      let space = model.explore(.{ name: "synced-note" })
      assert space.states_len() > 10
  }

  test "a note written before the sync is caught" {
      let model = verify.spec<Notes, Disk, Act>(Notes { sync_first: false, blocks: 4 })
      let found = model.try_explore(.{ name: "synced-note-planted-bug" })
      found.verdict.assert_violated()
  }
  ```

  How to read it. `init` is how things begin. `actions` lists what can happen now. `step`
  says what each one changes. `check` says what must never be true. The second test plants
  a bug and must catch it: **every model needs one like it**. Keep the numbers small (4
  blocks, 2 or 3 downloads), or the check never ends. `explore` passes only when every
  state was seen; a `Bounded` answer means it stopped early and proves nothing.

  A model checks the design, not the program. Where a Blood rule exists for a step, call
  that rule inside `step`; do not write it a second time.

- [ ] **Task 36. The other models**, one row a commit, each with a planted bug. Read the
  Rust file first: if it does not do what the row says, the Rust is right; correct the row.

  | Model, file to make | What can happen | What must never be true | Rust to read |
  | --- | --- | --- | --- |
  | A row's life, `queue/state_model_tests.blood` | start, pause, resume, fail, finish, cancel, delete | a finished or cancelled row runs without being asked to | `State` in `queue.rs`, `queue/runner.rs` |
  | Slots, `queue/slots_model_tests.blood` | add, start, finish, change the limit | more rows start than the limit allows; a waiting row is passed over for ever | `queue/slots.rs`, `queue/waits.rs`, `queue/runner.rs` |
  | Splitting a range, `transfer/split_model_tests.blood` | write a block, split the largest range, a connection dies | a byte belongs to two ranges, or to none | `download/ranged/halving.rs`, `download/ranged/helping.rs` |
  | Going on after a crash, `transfer/resume_model_tests.blood` | write, note, crash, start again, the server's file changes | the file is called complete with a hole in it, or with bytes of two files | `download/ranged/attempt.rs`, `download/assemble/seams.rs`, `download/files.rs` |
  | Stop and delete, `transfer/stop_model_tests.blood` | sync begins, stop, delete, sync ends | a note is written after the folder was deleted | `Stopping` in `download/files.rs` |
  | Download limit, `queue/quota_model_tests.blood` | spend, a new day, the clock goes back | more is spent than the limit without a wait | `quota.rs` |

  The paths are in `crates/edm-core/src/`. For "is never passed over for ever", use
  `liveness` (`blood guide testing`); for the rest `explore` is enough.
  `conform` runs a model against the real code. It is for tasks 43 and 44, when the runner
  itself is in Blood. `liveness` and `conform` have not been tried here.

**Part 7. Every crate, to the end** (written down 2026-12-29)

Lines and tests were counted by text search on that day, tests included in the lines.

| Crate | Lines | Tests | Where it goes | Task |
| --- | --- | --- | --- | --- |
| `edm-core` | 92,000 | 1,099 | `blood/edm-core` | 10, 37, 41 to 45 |
| `edm-gpui` | 68,500 | 544 | `blood/edm-ui` | 19 to 31, 48 |
| `edm-shell` | 38,800 | 504 | `blood/edm-core` for rules, a new `blood/edm-shell` for the rest | 40, 46 |
| `edm-desktop-base` | 25,800 | 343 | `blood/edm-shell` | 40, 46 |
| `edm-catcher` | 18,900 | 213 | **stays**: the browser extension is not to be touched | none |
| `edm-js` | 16,100 | 52 | a new `blood/edm-js` | 45 |
| `edm-net` | 10,900 | 143 | `blood/edm-core/net` | 42 |
| `edm-media` | 10,500 | 64 | `blood/edm-core/stream` | 10, 45 |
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

*Can start now, after Parts 3, 5 and 6*

- [ ] **Task 37. Finish the core's pure rules.** Take the rows of "Phase 2 remaining" below from
  top to bottom. For each: (1) list the functions in the Rust files that use no file, clock,
  network or process; (2) recipe C for each, with its Rust tests; (3) its property test (task
  34); (4) recipe A or B to connect it. A row is done when no such function is left. Put
  what cannot move in the row, with the reason.
- [ ] **Task 38. `edm-protocol`.** None of its files uses files or the network. Recipe C only, one
  Rust file a commit, small ones first: `text.rs`, `reply.rs`, `media.rs`, `rules.rs`,
  `catching.rs`, `lib.rs`. The messages must stay the same, byte for byte: use the
  messages in its `tests.rs` as they are.
- [ ] **Task 39. `edm-connector`.** Recipe C only: `queue_item.rs`, `reading.rs`, `router.rs`,
  `session.rs`, `settings.rs`, `wire.rs`, then `rpc.rs`. `manifest.rs` is partly done
  (`files/manifest.blood`). Its 10 Kani proofs become property tests, and the Rust proofs
  stay. `session.rs` is a list of steps: give it a model check.
- [ ] **Task 40. The shell's pure rules.** In `edm-shell` and `edm-desktop-base`, only functions
  that use no file, clock, network or process: reading settings, lists and backups from
  text, `view/`. First write the list of them here, one row each; then recipe C.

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

  - [ ] **42.1 The package** *(tried)*. Two files. The `grants` go only in the workspace file;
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
  - [ ] **42.2 One range of a file** *(tried: 20 MB in two ranges, the same bytes)*.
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
  - [ ] **42.3 Make it safe.** The code above leaves out three things. Add each with its test:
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
  - [ ] **43.2 Files.** `download/files.rs`: the free name, claiming it, `sync_and_mark`,
    `writable`. Use `ledger.blood`, which already has `put`, `read_ledger`, `mark_synced` and
    `read_synced`. Test in `std.sys.MemFs`.
  - [ ] **43.3 Power cuts.** A test on `std.sys.SimFs` with `std.sim.Disk`: write, cut the power
    (`sim_fs_crash`), read again. Done when no `.synced` note ever says more than the disk has.
  - [ ] **43.4 One connection, whole file.** `download/fetch.rs` and `download/http.rs`, among them
    `names_a_file` and `starts_as_html`. Rust tests: `download.rs`, `wire.rs`.
  - [ ] **43.5 Pause, resume, cancel.** `fetch_left` in `download/ranged.rs`. Rust tests:
    `resumed_at_once.rs`, `cancelled_at_once.rs`, `shutdown.rs`.
  - [ ] **43.6 Trying again.** `ranged/attempt.rs` and `ranged/attempt/reading.rs`. Test each
    failure with `http.ClientStubCtrl`, a body cut short among them. Rust test: `errors.rs`.
  - [ ] **43.7 Several connections.** `ranged/connection.rs`, `ranged/segment.rs`,
    `ranged/limits.rs`. Rust tests: `limits.rs`, `throughput.rs`, `reuse.rs`.
  - [ ] **43.8 Splitting.** `ranged/halving.rs` (`split_largest`) and `ranged/helping.rs`. Two
    ranges must never cover the same byte. Rust tests: `halving.rs`, `grow.rs`.
  - [ ] **43.9 `conform`.** Run the real code against the models of task 36 (`blood guide
    testing`). Done when it passes with the default number of runs.
  - [ ] **43.10 `staged`.** Now the usual form: `ranged/staged.rs`, `preallocate`, `adopt_staged`
    and `release_staged`. It needs `std.os.Fd.pwrite`, so `std.os.Libc`, and a Windows way of its
    own. Test on real files in a folder made for the test. Repeat 43.1 for this form.
  - [ ] **43.11 Joining and the seam checks.** `download/assemble.rs`, `assemble/seams.rs`,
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
  - [ ] **44.6 `conform`** with the queue models of task 36.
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

- [ ] **Task 48. Switch the window.** After tasks 19 to 31, and 46.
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
| `proptest!` | `<name>_prop_tests.blood` (task 34) |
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

```text
Read AGENTS.md, then "Step-by-step guide" in docs/gaps.md.
Section 9 says the order of work. Do the first task there that is not done, and only that
one. For task 10 and tasks 41 to 50, do only the first step that is left; for a task or step
with a table, only its first row that is left. Where a step says "ask", stop and ask me. Stop when the next task is blocked.
Obey the seven rules in section 1. Open each file before you edit it.
Run the checks for that task (section 7 says which) and show me the last lines of each.
If a check fails, use the table in section 7. Do not edit Rust tests.
When all pass, do section 8 and stop.
```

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
but not all of them are finished: see task 10 and the two rows under "Phase 1 and 2". The remaining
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
  the phone's cards; what is left is tasks 19 to 31
- [~] Wire GPUI layout to read Blood layout rules through the ABI (blocked on
  Phase 5 switch; needs human-qa run in a visible window after the change)
- [~] Blood dialogs: Add URL and Properties work; Scheduler, Options (General page)
  and About are drawn, answers in memory only; what is left is tasks 19 to 31
- [~] All 16 languages (English and 15 more) / localization strings in Blood (blocked on the
  dialog/UI wire-up)
- [~] Blood menus, sheets, drawers and animations (blocked on the GPUI wire-up)
- [~] Android card layout: cards, filter pills, bottom sheet, Add Link button,
  share-intent receiver, background download (blocked on Android bridge work)
- [ ] Screenshot and layout-metric comparison against `docs/behaviour-baseline/`
  before switching the default UI (human-QA gate, run only before switch)

### Parity, verification and packaging gates

- [ ] Every loop: `blood test`, `blood check`, `blood lint` clean
- [ ] Property tests for every rule in `blood/edm-core`, and the models of tasks 35 and 36, pass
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
