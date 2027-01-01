# EDM in Blood: the work list

EDM is being written in the Blood language. **Read the next part, "START HERE", and nothing else**, unless a card
sends you further down. What comes after it is older text about Rust and the old window: do not follow it
on your own.

Three things hold for all work:

1. Read a file before you change it. Never guess a name or a path.
2. Small steps: the program builds and its tests pass after every commit.
3. Leave `extension/` alone, and the files on a person's disk keep their names and form.

## START HERE: the Blood architecture

**Everything you write in this part is Blood, in `blood/`.** Never change or build anything in `crates/`, and install
no Rust. Only the cards C and E to O may **read** there.

Checked on 2026-12-31 with Blood 0.0.28 on a Mac. Cards marked *(tried)* were done in a copy of
`blood/`, and all 465 + 16 + 181 tests still passed. The others are a plan: if one is wrong, correct it here.

### The three promises

Every card keeps all three. If a card and a promise disagree, the promise wins: mark the card `blocked` ("The loop", step 7) and go on with the next.

1. **Nothing breaks.** What worked before a commit works after it. No test is deleted, skipped or made weaker to get a pass.
2. **Same as the GPUI window.** The Blood window looks and works like the one people have today.
3. **Fast and small.** No commit makes it slower, larger or hungrier without the person's yes. No yes? Undo it and mark the card `blocked`.

**What "the same as GPUI" is measured against.** Use the first that answers the question:

| Order | Look at | For |
| --- | --- | --- |
| 1 | `docs/behaviour-contract.md` | what each click does. Never change this file |
| 2 | `docs/behaviour-baseline/gpui/macos/*.png`, `docs/screenshot-dark.png`, `docs/screenshot.png`, `docs/phone.png` | the look. The Mac pictures are twice as large as the window: 1800 by 1200 is 900 by 600 |
| 3 | `docs/behaviour-baseline/layout/macos/*.txt` | the words on each dialog, and their order. Its title bar and toolbar are **not** the Mac's: there the picture wins |
| 4 | `crates/edm-gpui/src/` | what the first three do not say. **Read only**, and only in the cards C and E to O |

If two of them disagree, write both down and ask. "Nearly the same" is not the same, unless the card gives a tolerance.

### Where we are, and where we go

```text
today                                  goal
edm-core   rules                       edm-core    rules, no network, no window
edm-net    ranges over http            edm-net     ranges over http
edm-ui     window AND engine           edm-engine  settings, list, queue, downloads   <- new
                                       edm-ui      the window
                                       edm-cli     the program without a window       <- new
```

A package may use only packages **above** it in the right-hand column. `edm-cli` and `edm-ui` never use
each other.

| Measure | Today | Goal |
| --- | --- | --- |
| Window program, `--release --opt z` | about 4.9 MB, no Rust in it | at most 5.5 MB |
| Program without a window | none | at most 4 MB (3.5 MB when tried) |
| Files over 750 lines | `main` 1935, `sheets` 1436, `engine_places` 1239 | none |
| Circles between our folders | 1: `edm-core/files` and `edm-core/net` | none |

### Checked on 2027-01-01

Checked at commit `6557e0e1`, and at the one before it, `03341b03`. Do these two before any card:

1. **The Blood code does not build.** `blood check` stops at `sheets.blood:588`, a line that `6557e0e1` added. So no test runs.
   `check-blood.sh` fails too: `main_draw.blood` has 752 lines. By rule 7 of "How to do a card", revert that commit.
2. **Five files of `edm-engine` are not in git:** `engine_sites`, `places`, `service`, `instance` and `instance_tests`.
   Line 48 of `.gitignore` (`engine/`) hides them. A fresh clone does not build, and `git status` does not show it.
   Make that line name only the folder it was written for, then add the five files. Until then do not run `git clean -x`.

With those five files put beside it, `03341b03` passes: core 470, net 16, engine 65, ui 137, no failures, no circle, and `check-blood.sh` ends with 0.
`edm-cli` has no tests, so its test line says `refused=1`.

These cards said `done` and are `open` again. The code is there unless the line says otherwise:

- **A8:** The tests of `--set` and the knobs. By hand `connections=99` ends with 2; `connections=1` was not tried
- **A12:** The tests with fixed numbers for `now`
- **A13:** `blood lint` gives 17 advices and 5 warnings
- **D2:** The tests of `rows_turn`, and of no allocation while nothing changes
- **D3:** The test with a list longer than the buffer. The asking is still inside the loop, not in a function of its own
- **D4:** The byte-for-byte test, which "is the card", and the time of one changed row
- **D5:** The test of the kept answer, and the two numbers of allocations
- **D6:** The table has empty places, so the choice of `--opt z` is not proven
- **M1:** Nothing calls `claim`, so two EDMs can run. It makes a file where the released EDM locks one, so neither sees the other, and a crash leaves the file behind

Run again and good: A1, A6, A7, A10, A11, C1. The other `done` cards were only checked by the tests passing. D7 stays `done`, but measure again after D2 to D6.

### The queue

Do the first card that says `open` and whose "Needs" are all `done`. One card is one commit, unless the card says more.
A card that says `waits` is not started, even when its "Needs" are done. The cards E to O are under "After D7".

| Card | What | Needs | State |
| --- | --- | --- | --- |
| C1 | A test that guards the look *(tried)* | nothing | done |
| B1 | A bug: Options › Browser saves under wrong names | nothing | done |
| D3 | A bug: a long list is not shown | nothing | open |
| A1 | Break the circle in `edm-core` *(tried)* | nothing | done |
| A2 | Split `engine_places.blood` *(tried)* | C1 | done |
| A3 | The package `edm-engine` *(tried)* | A2 | done |
| A4 | Split `main.blood` *(tried)* | A3 | done |
| A5 | Split `sheets.blood` *(tried)* | A3 | done |
| A6 | Make `check-blood.sh` pass and guard the layers | A1 to A5 | done |
| A7 | The package `edm-cli`: one download without a window *(tried)* | A6 | done |
| A8 | `catalog` and `--set` *(partly tried)* | A7 | open |
| A9 | `--inspect` | A7 | done |
| A10 | The verify script | A3 | done |
| A11 | The measure script | A8 | done |
| A12 | One clock | A3 | open |
| A13 | No lint warnings | A5 | open |
| D1 | Measure one turn of the loop *(tried)* | A5 | done |
| D2 | Do nothing when nothing changed | D1 | open |
| D4 | Make only the changed rows again | D2 | open |
| D5 | Work out the shown rows once | D2 | open |
| D6 | Which build is best | A7, D1 | open |
| C2 | The look of the other windows, one at a time | A5 | done |
| C3 | What GPUI does and we do not, one at a time | A5 | open |
| C4 | The files go both ways | A3, B1 | open |
| D7 | Beside GPUI's numbers | D2 to D6 | done |
| E1 to E5 | Rules without files or network, one line at a time | nothing | open |
| M1 | One EDM at a time | nothing | open |
| F1 to F6 | The rest of the downloader, in this order | E5 | open |
| G1 | The network's rules | nothing | open |
| H1 | The rest of the queue | E5 | open |
| K1 | Starting a connector and talking to it | E2 | open |
| M2 | Settings, passwords, lists, backup | M1 | open |
| M3 | The browser's messages | E1 | open |
| M4 | The commands | E4, H1 | open |
| M5 | The Mac's own things | M4 | open |
| G2 | `https://` | G1 | open |
| G3 | Names of sites, and lookalikes | G2 | open |
| G4 | Proxies and sign-ins | G2 | waits for Q8 |
| G5 | FTP and WebDAV | E5, G2 | open |
| M6 | A new EDM | E4, G2 | open |
| I1, I2 | Joining video and sound | F6 | waits for Q2 |
| L1, L2 | Torrents | K1 | waits for Q3 |
| J1, J2 | JavaScript, then proxy scripts | J2: G4 | waits for Q6 |
| K2, K3 | Video pages, then YouTube | J1, K1, G2 | waits for Q6 |
| N1, N3 | Windows, Linux, Intel Macs, then Android | M5 | waits for Q4 |
| N2 | Giving it to people | G3, I2, M6 | waits for Q7 |
| O1 | Take the Rust away | see the card: one crate at a time | waits for Q7 |

**Waiting for the maintainer. Never answer these yourself.** When there is an answer, the maintainer writes it in the
last column and changes `waits for ...` to `open` in the queue.

| | Question | Why it matters | Answer |
| --- | --- | --- | --- |
| Q1 | May `https://` links use a Blood TLS package, or must we call the system's (`NSURLSession`, WinHTTP, libcurl)? | Blood's guide says its own TLS is not for production. Our packages already name `tls.awslc`, a cover over AWS-LC that the guide calls "early" | **Yes, a Blood package** (2026-12-31). Use `tls.awslc`, not `http.tls` or `tls` |
| Q2 | Joining video and sound: the system's `AVFoundation`, or Blood code? | The system's needs C or Objective-C files | none yet |
| Q3 | Torrents: keep the Rust program beside EDM, or write an engine in Blood? | Advice: keep it. An engine is the largest unknown here. Neither may be linked into the window | none yet |
| Q4 | Windows, Linux and Android: when, and on which computers? | They cannot be built on this Mac as it is | none yet |
| Q5 | Is the goal no Rust in the app, or none in the repository? | The second means writing the browser extension's code again | **Delete each Rust part once Blood has replaced it** (2026-12-31); how is in card O1. Not said yet: the browser extension's Rust, so leave that |
| Q6 | May JavaScript, video pages and YouTube begin? | Proxy scripts wait for it too | none yet |
| Q7 | Does the Blood app replace the GPUI one on the Mac first, or everywhere at once? | It decides whether two apps are kept side by side | none yet |
| Q8 | May the Blood version use passwords, cookies and proxies? | They are secrets, and step 5.7 asks for a yes of its own | none yet |

### The loop: keep going until nothing is open

**Finishing a card is not the end of your work.** After each push, begin again at step 1 in the same turn.
Do not write a summary, do not ask "shall I go on?", do not wait for an answer: nobody is reading.

1. `git branch --show-current` must print `Blood-migration-check`, the branch of draft PR #418. If not, `git switch` to it.
2. `git status --short` prints something? It is an earlier round's work. Run "The checks": all good, commit it; not good,
   `git stash push -u -m "unfinished round"`. Never drop a stash.
   Then `git pull --rebase`.
3. Is something under "Checked on 2027-01-01" still broken? That is this round's work. Otherwise take the first card of
   the queue that is `open` and whose "Needs" are all `done`. In a card with a list, take its first `[ ]` or `open` line.
4. Do it as "How to do a card" says. One line or one card is one commit.
5. Commit only when "The checks" are good. Never commit a red build to get on.
6. `git push origin Blood-migration-check`. Refused? `git pull --rebase`, run "The checks", push again.
   A push that fails three times: go on with the next card, and push both later.
7. **Stuck?** Three failed tries, a card that says to ask, or a promise that would break: `git restore` your files, then write
   `blocked: <why, in one line>` as the card's state (in a list: `[!]` in place of `[ ]`, and the reason behind it).
   Commit, push, and take the next card. Being stuck on one card never ends the loop.
8. Go to step 1.

**The only end:** no card is left that is `open` with all its "Needs" `done`. Then, and only then, write `LOOP: EMPTY` as your last line.
These are no reason to end: a long turn, a finished card, a `blocked` or `waits` card, a failed test, a full context.
After a full context, read this part again: the queue and `git log` say where you were.

**What the loop may not do, however stuck it is:** push to `main` or any other branch, `--force`, merge the PR or mark it ready,
answer Q1 to Q8, change `docs/behaviour-contract.md`, weaken a test, open `/Applications/EDM.app`, or use the person's own EDM folder.

**A model that stops anyway** is started again from outside. Save this as `/tmp/edm-loop.sh`, run it from the repository's root with
`bash /tmp/edm-loop.sh`, and end it with Ctrl-C. Put your own program in `AGENT`: it must take the prompt as its last argument.
This one lets the model run any shell command without asking, so use it only on a computer where that is all right.

```sh
AGENT=(claude -p --permission-mode acceptEdits --allowedTools "Bash,Read,Edit,Write" --)
prompt=$(sed -n '/^### Paste this to start any model/,/^## /p' docs/gaps.md | sed -n '/^```text/,/^```$/p' | sed '1d;$d')
[ -n "$prompt" ] || { echo "no prompt found"; exit 1; }
while :; do
  before=$(git rev-parse HEAD)
  out=$("${AGENT[@]}" "$prompt" | tee /dev/stderr)
  [ "$(printf '%s\n' "$out" | tail -n 1)" = "LOOP: EMPTY" ] && break
  # No new commit: a limit or an error, so wait longer.
  [ "$before" = "$(git rev-parse HEAD)" ] && sleep 600 || sleep 5
done
```

Inside Claude Code, `/loop` followed by the prompt does the same.

### How to do a card

1. `git status --short` must print nothing. If it prints something, do step 2 of "The loop".
2. Run "The checks". Keep the numbers: this is your **before**.
3. Read each file the card names. Find things by name (`grep -n "fn name"`): line numbers move.
4. Do the steps in order. Run `blood check` after each one.
5. Run "The checks" again, then what the card says under "Done when".
6. Write `done` in the queue and one line at the end of `docs/current.md`. Commit, then push as in "The loop", step 6.
7. Something that worked is broken after the commit? `git revert` it at once, then look for the cause.
8. Three failed tries: put the files back with `git restore`, mark the card `blocked` ("The loop", step 7), take the next card.

**Moving is not changing.** In A1 to A5 no line inside a function changes, except a name the compiler asks
for. No test is deleted, and no test's expected answer changes. If a test fails, the move is wrong, not the test.

### The checks

Run them from the repository's root, one after another, never two `blood` commands at once:

```sh
export PATH="$HOME/.blood/bin:$PATH"
(cd blood && blood --version)      # 0.0.28; outside blood/ it may name an older one
for p in core net engine ui cli; do
  [ -d blood/edm-$p ] || continue
  (cd blood/edm-$p && blood check | tail -n 1; blood test -k edm.$p | tail -n 1)
done
(cd blood && blood map . --deps | grep 'cycle: edm')   # prints nothing when there is no circle
bash scripts/check-blood.sh | grep FAIL                # prints nothing after card A6
python3 -I scripts/gaps-check.py
```

Good: every package says `ok: check`, and every test line has `failed=0` **and** `refused=0`. The `passed`
numbers of all packages **added up** never go down: 662 on 2026-12-31 (465 + 16 + 181).

A test run that says nothing for two minutes is stuck: stop it. In A3 the cause was a missing `macos: Link`.

### When the compiler complains after a move

| You see | Do this |
| --- | --- |
| `no method .x on edm.ui.State` | The function `State.x` is `priv` in another file: write `pub fn` there |
| `x is not bound; did you mean edm.engine.x?` | Write `edm.engine.x` at that place |
| `x is not bound`, with no advice | It is `priv`, or it stayed behind: `grep -rn "fn x" blood --include='*.blood'` |
| `undeclared_dep` | Add the `Dep` it names to that package's `package.blood` |
| `Undefined symbols` | The package needs `macos: Link { frameworks: [...] }` |
| `no matching tests` | `-k` wants the namespace in the test file's first lines, not the file's name |

### A tool for A2, A4 and A5

Save this outside the repository, for example as `/tmp/lift.py`. It moves whole blocks from one file of
`edm.ui` to a new one, comments and licence lines too. Do not commit it.

```python
import re, sys
def lift(src, dst, first, until):
    """Moves everything from `first` up to, not including, `until` (None: to the end)."""
    L = open(src).read().split('\n')
    at = {m[1]: i for i, l in enumerate(L)
          if (m := re.match(r'(?:pub |priv )?(?:fn|struct|enum|const|layer|service) ([\w.]+)', l))}
    def top(i):
        while L[i-1].startswith(('///', '//', '@')): i -= 1
        return i
    a, b = top(at[first]), top(at[until]) if until else len(L)
    open(dst, 'x').write('\n'.join(L[:4] + ['', 'namespace edm.ui', ''] + L[a:b]).rstrip() + '\n')
    open(src, 'w').write('\n'.join(L[:a] + L[b:]).rstrip() + '\n')
src, dst, first, until = sys.argv[1:5]
lift(src, dst, first, None if until == '-' else until)
```

Use: `python3 /tmp/lift.py main.blood main_on.blood Entry.apply State.chrome`, inside `blood/edm-ui/edm/ui`.

### A1. Break the circle in `edm-core`

`metalink.blood` is in `net/` but reads checksums and file names, which are in `files/`; `files/` in turn uses `net/`.

1. `cd blood/edm-core && git mv net/metalink.blood net/metalink_tests.blood net/metalink_prop_tests.blood files/`
2. Change nothing inside them: the namespace is not the folder's name.
3. `git grep -n "net/metalink" -- docs ':!docs/current.md' ':!docs/gaps.md'`, and correct the path there.

**Done when** `blood map . --deps | grep 'cycle: edm'` prints nothing and `edm.core` still passes 465.

### A2. Split `engine_places.blood`

In `blood/edm-ui/edm/ui`:

```sh
python3 /tmp/lift.py engine_places.blood places.blood Places scheme_set
python3 /tmp/lift.py engine_places.blood engine_sites.blood host_limits_of COUNT_KEYS
```

**Done when** `engine_places.blood` has about 640 lines, no file here but `main` and `sheets` is over 750,
and `edm.ui` still passes 181.

### A3. The package `edm-engine`

The biggest card. The engine must not know the window. Do it in one commit, because half of it does not build.

1. Make `blood/edm-engine/edm/engine/`. `git mv` into it, from `blood/edm-ui/edm/ui/`: `doors.blood`,
   `places.blood` and every `engine_*.blood`, their `_tests` too, **except** these three, which use the
   window's `State` or `Hours` and stay: `doors_tests.blood`, `engine_hours_tests.blood`, `engine_settings_tests.blood`.
2. A new `blood/edm-engine/edm/engine/service.blood`: move there `pub service Lib { ... }` from `main.blood`, and
   `GeneralSwitch` and `GENERAL` from `sheets.blood`.
3. In every file of the new folder, `namespace edm.ui` becomes `namespace edm.engine`, and `edm.ui.` becomes `edm.engine.`.
4. Two small helpers stayed in the window and are used here: `two` (in `sheets.blood`) and `one_line` (in
   `rowmenu.blood`). Move each into the engine as `pub fn`, and let the window call `edm.engine.two` and `edm.engine.one_line`.
5. `blood/edm-engine/package.blood`:

    ```blood
    Package {
        name: "edm_engine"
        ffi: Ffi { symbols: ["CGGetActiveDisplayList", "CGDisplayBounds"], macos: Link { frameworks: ["CoreGraphics"] } }
        deps: [
            Dep { name: "abi", source: .Blood }
            Dep { name: "http", source: .Blood, caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler] }
            Dep { name: "tls", source: .Blood, caps: [.Fs] }
            Dep { name: "tls.awslc", source: .Blood, caps: [.Fs, .Random], allow_ffi: true }
            Dep { name: "edm_net", source: .Path { path: "../edm-net" }, caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler] }
            Dep { name: "edm_core", source: .Path { path: "../edm-core" } }
        ]
    }
    ```

6. In `blood/workspace.blood`, add `"edm-engine"` to `members`. In `blood/edm-ui/package.blood`, add:

    ```blood
            Dep { name: "edm_engine", source: .Path { path: "../edm-engine" }, caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler], allow_ffi: true }
    ```

7. Now `blood check` in `blood/edm-ui`, again and again. Nearly every complaint says `did you mean
   edm.engine.x?`: do that at the place it names. It shows a few at a time; many rounds are normal.
   `State`, `Msg`, `Hours`, `Limits` and `parse_rows` are the window's: they stay `edm.ui.`.

**Done when**
- `edm.engine` and `edm.ui` together pass 181 (61 and 120 when tried);
- `grep -rn "edm\.ui" blood/edm-engine --include='*.blood'` finds nothing;
- the window still builds: `(cd blood/edm-ui && blood build edm.ui.main -o /tmp/edm-ui)`.

### A4. Split `main.blood`

In `blood/edm-ui/edm/ui`, in this order:

```sh
python3 /tmp/lift.py main.blood main_hears.blood State.settings_text -
python3 /tmp/lift.py main.blood main_on.blood Entry.apply State.chrome
python3 /tmp/lift.py main.blood main_draw.blood ink State.chrome
python3 /tmp/lift.py main.blood main_places.blood place_name State.any_chosen
```

The compiler then wants `State.places` and `State.holds` to be `pub`.

| File | What belongs in it from now on |
| --- | --- |
| `main.blood` | `Msg`, `State`, the window's loop |
| `main_on.blood` | what each message does |
| `main_draw.blood` | the pictures of the main window |
| `main_places.blood` | the side panel's places and which rows they show |
| `main_hears.blood` | text from the engine into `State`, and back |

**Done when** each is at most 750 lines and `edm.ui` passes as many tests as before.

### A5. Split `sheets.blood`

```sh
python3 /tmp/lift.py sheets.blood sheets_options.blood options_sheet hours_row
python3 /tmp/lift.py sheets.blood sheets_hours.blood hours_row about_sheet
python3 /tmp/lift.py sheets.blood sheets_picks.blood choices -
python3 /tmp/lift.py sheets.blood sheets_pick_names.blood Pick.count State.has_sheet
```

The compiler wants `State.can_choose` to be `pub`. `sheets.blood` is then about 690 lines.

**Done when** no file of `blood/` but a `_tests` one is over 750 lines, and `edm.ui` passes as many tests as before.

### A6. Make `check-blood.sh` pass and guard the layers

`scripts/check-blood.sh` checks sizes and circles already. Today it prints `OK` even after a `FAIL` in the same check.

1. Print each `OK` line only if that check found nothing.
2. Add one check: no file of a package names a package it may not use. Leave comments (`//`) out.

    | In | These may not appear |
    | --- | --- |
    | `blood/edm-core` | `edm.net.`, `edm.engine.`, `edm.ui.`, `edm.cli.` |
    | `blood/edm-net` | `edm.engine.`, `edm.ui.`, `edm.cli.` |
    | `blood/edm-engine` | `edm.ui.`, `edm.cli.`, `ui.app` |
    | `blood/edm-ui` | `edm.cli.` |
    | `blood/edm-cli` | `edm.ui.`, `ui.app` |

3. Add it to "The checks" of `scripts/verify.sh` only if `blood` is installed (`command -v blood`).

**Done when** the script ends with exit code 0; and with a made-up `edm.ui.x` in a file of `edm-engine` it ends with 1. Take that line out again.

### A7. The package `edm-cli`: one download without a window

`blood/edm-cli/package.blood` is `edm-engine`'s with these changes: `name: "edm_cli"`, `entry: "edm.cli.main"`, no `ffi`
line, no `abi`, and one more `Dep`, `edm_engine`, as in A3 step 6. Add `"edm-cli"` to the workspace's `members`.

`blood/edm-cli/edm/cli/main.blood`, after the four licence lines:

```blood
namespace edm.cli.main

/// Fetches one link, without a window: 0 once its file is whole.
pub fn main() -> u8 {
    let home = ""
    let link = ""
    provide { std.sys.Host } {
        home = std.sys.Env.var_non_empty("EDM_HOME") ?? ""
        let words = std.os.args()
        if home.is_empty() || words.len() != 1u64 { std.sys.Stdio.eprintln("usage: EDM_HOME=<folder> edm-cli <link>"); return 2u8 }
        link = words[0].clone()
    }
    let web = http.ClientReactorConfig.default().with_allow_http(true).with_allow_private_ips(true)
    provide { std.sys.Host, std.tasks.PoolTasks, http.DnsLookup, tls.awslc.Sys, tls.awslc.Live, http.Client.Reactor(web), edm.engine.Lib.Live(home.clone(), false) } {
        if edm.engine.Lib.open() != 0 || edm.engine.Lib.add(std.bytes.of_str(link)) != 0 { return 1u8 }
        let code = 1u8
        scope {
            let work = fork { edm.engine.Lib.work() }
            loop {
                std.tasks.sleep(std.time.millis(50i64)) ?? break
                let rows = edm.engine.read_list(home).rows
                if rows.is_empty() { break }
                let state = edm.engine.row_state(rows[rows.len() - 1])
                if state == "completed" { code = 0u8; break }
                if state == "failed" { break }
            }
            edm.engine.Lib.finish()
            std.tasks.Task.cancel(move work)
        }
        edm.engine.Lib.close()
        code
    }
}
```

`EDM_HOME` must be given: without it a test could write into a person's own downloads.

Try it:

```sh
(cd blood/edm-cli && blood build edm.cli.main --release --opt z -o /tmp/edm-cli)
W=$(mktemp -d); mkdir "$W/site" "$W/home"; head -c 5000000 /dev/urandom > "$W/site/a.zip"
python3 -m http.server 18765 --bind 127.0.0.1 --directory "$W/site" & SERVER=$!
sleep 1; EDM_HOME="$W/home" /tmp/edm-cli http://127.0.0.1:18765/a.zip; echo "exit $?"; kill $SERVER
shasum -a 256 "$W/site/a.zip" "$W/home/Downloads/Archives/a.zip"
otool -L /tmp/edm-cli
```

**Done when** it says `exit 0`, the two sums are the same, a link that gives 404 ends with 1, and `otool` shows no `AppKit` and no `Metal`.

### A8. `catalog` and `--set`

Two commits. The names are those of `settings.json`, so that there is one list of words, not two:

| Name | From | To | Usual | Meaning |
| --- | --- | --- | --- | --- |
| `connections` | 1 | 32 | 32 | connections for one file |
| `concurrency` | 1 | 10 | 3 | files at once |
| `attempts` | 1 | 100 | 15 | tries before a download fails |
| `speed_limit` | 0 | 1048576 | 0 | KB a second; 0 is no limit |

1. **`edm-cli catalog`.** A new `blood/edm-cli/edm/cli/knobs.blood`: a `Knob` for each row, and
   `setting("connections=16")`, which gives the name and number or the sentence to print. This was tried:

    ```blood
    pub struct Knob { name: str, least: u64, most: u64, usual: u64, about: str }

    pub fn setting(word: str) -> Result<(str, u64), str> {
        let parts = word.split("=")
        if parts.len() != 2u64 { return .Err("--set wants name=value") }
        for one in KNOBS {
            if one.name != parts[0] { continue }
            let n = std.num.parse_u64(parts[1]) ?? return .Err("${one.name} wants a whole number")
            if n < one.least || n > one.most { return .Err("${one.name} goes from ${one.least} to ${one.most}") }
            return .Ok((one.name.clone(), n))
        }
        .Err("no such setting: ${parts[0]}")
    }
    ```

    `KNOBS` is `pub const KNOBS: [Knob; 4] = [ ... ]`. To print, use
    `std.sys.Stdio.write_out(std.bytes.of_str("...\n")) ?? return 1u8`; there is no `println`.
    `catalog` prints a line for each, with tabs; `catalog --json` the same as a JSON list, made with `std.json`.
2. **`edm-cli --set name=value ... <link>`.** A new door of `Lib`, `fn override(name: [u8], value: u64) -> i32`:
   it changes `k.settings` with `with_member`, **in memory only**. Call it after `open` and before `add`.

**Test:** too small, too large, not a number, no `=`, an unknown name; and that `settings.json` has the same bytes after a run with `--set`.
**Not here:** the size of a piece, the join check and when a slow connection is helped are fixed numbers in
the code. A knob for them is a new feature: ask first.
**Done when** `--set connections=1` makes the server see one connection, and `--set connections=99` ends with 2 and its limits.

### A9. `--inspect`

`edm-cli --inspect <link>` prints, while it downloads, a line for each range: first byte, last byte, bytes there.

1. Read `Share` and `tell` in `engine_lanes.blood`, and `Range` in `blood/edm-net/edm/net/parts.blood`. All the numbers are there.
2. A pure function in a new `engine_inspect.blood` makes the lines from a list of ranges. Test it alone.
3. `tell` keeps those lines in `Kept` for its row. A new door, `fn inspect(id: u64, mut out: [u8]) -> i64`, gives them out: copy how `status` does it.
4. The program prints them once a second, and once at the end.

Never print the link, a password or a cookie. Speed and tries for each range, and the same list in Properties, are later cards: write them here when this one is done.

**Done when** the last list covers the file from 0 to its end, with no gap and no byte twice, in a test with three ranges.

### A10. The verify script

The simulations are Blood tests already, on a made-up disk and a made-up server. So `edm verify` is a script that runs
them, not a second copy of them inside the program people download.

1. `scripts/blood-verify.sh` runs `blood test -k` for `edm.net`, `edm.engine` and the namespaces of `edm-core`'s `*_model_tests.blood`. It ends with 1 if a line lacks `failed=0` or `refused=0`.
2. See which of these has a test, and write the missing ones, one a commit. Copy the closest test in `blood/edm-net/edm/net/`:

    | What goes wrong | Look first in |
    | --- | --- |
    | the power fails while writing | `whole_tests.blood` ("a power cut at any moment") |
    | the file changes on the server halfway | `range_tests.blood`, `whole_tests.blood` |
    | the connection drops in the middle | `whole_tests.blood`, `engine_run_tests.blood` |
    | two ranges meet with wrong bytes | `parts_tests.blood` |
    | a connection stands still and another helps | `parts_tests.blood` |

**Done when** each row has a test whose name is written in this table, and the script takes under a minute.

### A11. The measure script

`scripts/blood-measure.py`, with Python's own library only. It builds both programs with `--release --opt z` into a new temporary folder and prints:

| Line | Limit |
| --- | --- |
| size of the window program | 5,500,000 bytes |
| size of `edm-cli` | 4,000,000 bytes |
| `edm-cli catalog`, the middle of 10 starts | 100 ms, to be corrected after the first run |
| 50 MB from this computer through `edm-cli`: MB a second, and the checksum | the checksum must be right; the speed is only shown |

Memory of the window and the time to its first picture need a screen: leave them out and say so in the output.

**Done when** it ends with 0 today, with 1 when a limit is set to 1 byte, and leaves no program running.

### A12. One clock

We have one clock already: `std.sys.Clock` is a service, so a test can put its own in its place. What is wrong is that one step
asks for the time more than once, so its parts can disagree.

1. `grep -n "Clock.now" blood/edm-engine/edm/engine/*.blood`. Write down each function that asks twice, or calls one that asks again.
2. Ask once at the top of the step, and pass `now: u64` (nanoseconds) down. One function a commit. A wait inside a step ends that step: ask again after it.
3. For each, a test with fixed numbers for `now`: the same numbers give the same speed, wait and limit.

Do not write a new timer, grid or smoothing: `edm.core.progress.Meter` smooths the speed already.

**Done when** no function that decides something (`Pace`, `Throttle`, `Meter`) asks for the time itself.

### A13. No lint warnings

`(cd blood && blood lint)` gave 26 advices and 4 warnings on 2026-12-31. One kind a commit, warnings first. The line says the repair after `fix:`.

- `silent_catch`, `silent_try_discard`: an error is thrown away. Decide what should happen; if nothing should, say why in a comment. Do not only silence it.
- `unmarked_copy`: add `@derive(Copy)`. `unused_local`: remove it.
- Last, see whether `unwired_export` can leave `allow` in `blood/blood-lint.json`. It is there for `edm-core/abi`. If it cannot, write why here.

**Done when** `blood lint` prints no advice and no warning.

### B1. A bug: Options › Browser saves under wrong names

The four fields are saved inside `catch` in a form the released EDM does not read, so a person's choices would be lost.

| Line from the window | Saved today | Must be saved |
| --- | --- | --- |
| `types` | `"types": "zip iso"` | `"extensions": ["zip", "iso"]` |
| `min_size_kb` | `"min_size_kb": "100"` | `"minSizeKb": 100` (a number) |
| `skip` | `"skip": "a.com b.com"` | `"skipHosts": ["a.com", "b.com"]` |
| `once` | `"once": "c.com"` | `"onceHosts": ["c.com"]` |

1. In `engine_settings.blood` (find it with `git ls-files`: A3 moves it), change the four arms of `with_lines`. `with_catching` shows how a value goes inside `catch`; `with_menu_hidden` how a list is made.
2. Split at spaces and drop empty pieces. A size that is no whole number changes nothing.
3. In `settings_lines`, read the new names and join a list with one space.

**Test** in `engine_settings_tests.blood`: each saved and read back; a size of `abc`; an unknown key inside `catch` stays.
**Done when** those pass and no arm saves a text for these four.

### C1. A test that guards the look

It must exist **before** anything is moved, so that A2 to A5 cannot spoil the window unseen.

1. A new `blood/edm-ui/edm/ui/look_tests.blood`, after the four licence lines. This was tried and passes in this form:

    ```blood
    namespace edm.ui.look_tests

    /// The node drawn at `path`: the keys from the window down, with a space between.
    priv fn at(path: str) -> ui.Id {
        let id = ui.Id.root().child("root").child("window")
        for key in path.split(" ") { id = id.child(key) }
        id
    }

    priv fn row(id: u64) -> std.json.Value {
        std.json.Value.parse("{\"id\":$id,\"url\":\"http://e.com/a.zip\",\"filename\":\"a.zip\",\"state\":{\"kind\":\"failed\",\"reason\":\"x\"},\"progress\":{\"downloaded\":0,\"total\":null,\"speed\":0.0,\"eta\":null}}") ?? .Null
    }

    test "the main window stands as in GPUI's picture, 900 by 600" {
        let said = std.bytes.of_str(edm.ui.rows_said([row(1)].to_vec(), "{}", 1000u64, Vec.new<u64>()))
        let s = edm.ui.State {}
        s.take_rows(edm.ui.parse_rows(said, said.len()))
        let sh = ui.Window.headless(.Dark)
        let scene = ui.Scene.open<edm.ui.Msg>(1024, 900.0, 600.0)
        scene.prefer(.Instant)
        for _ in 0..3 { let _ = scene.step_with(s, mut sh, ui.OutlineText {}, edm.ui.draw) }
        let .Some(size) = scene.rect_of(at("body content header h-size")) else { assert false; return }
        assert size.x + size.w == 564.0
    }
    ```

2. Check each line of this table in the same way. The numbers were read off `docs/screenshot-dark.png`, and the Blood window has them today:

    | Path | What | Number |
    | --- | --- | --- |
    | `titlebar` | height | 37, and a line of 1 under it |
    | `toolbar` | top, height | 38, 51 |
    | `body content header h-name` | left, top, height | 64, 127, 37 |
    | `body content header h-size` | right edge | 564 |
    | `body content header h-status` | left | 581 |
    | `body content header h-time` | right edge | 856 |
    | `body content rows slot-1` | top, height | 166, 54 |
    | `body content rows slot-1 row-1 name-cell name` | left | 88 |
    | `statusbar` | top, height | 565, 35 |

3. **Never check the width of a text here.** The test draws with a made-up font: only boxes with a set size can be trusted.

**Done when** the test passes, and fails when you change `ROW` from 54 to 55. Put `ROW` back.
After A3, `rows_said` is `edm.engine.rows_said`; the numbers stay.

### C2. The look of the other windows

One a commit, in this order: Add URL, Options › General, Options › Folders, Options › Downloads, Options › Advanced, Scheduler,
Speed limiter, Properties, About, the main window at 360 (phone), 600 and 840 wide.

1. Open its picture if there is one, and its text file in `docs/behaviour-baseline/layout/macos/` (`add-url.txt`, `options-general.txt`, `main-rows-360.txt`, ...).
2. Write three lists under this card: words that are missing here, words that are different, words that only we have.
3. Repair each: the words letter for letter, in the same order. Then the sizes: heights, gaps and edges within 1 point.
4. Add a test like C1's for that window: its edges, and that nothing is drawn outside it.

A thing in the list that needs a **new feature** is not part of this card: put it in the table of C3.

**Add URL** (done 2026-12-31): missing — none; different — none; only ours — none.
Moved to C3: the `?` help button, `More options…`, and the `Needs a sign-in` fields (`User name`, `Password`).
The footer's buttons sat 6 points high and the sign-in switch 1.5 points high; both now match the picture.

**Options › General** (done 2026-12-31): missing — none; different — none; only ours — none.
Moved to C3: none new (the text size slider still changes nothing, already a C3 row).
Matched the GPUI window 880 by 600 (`options-general.txt` and `options/general.rs`): on macOS a sheet's own
window no longer draws a title bar inside its content (GPUI keeps the system bar there; Windows and Linux still
draw it), the page list rows, part line and Collapse sidebar; the page title and the Auto-saved pill; the
Appearance & Language and Starting and updating cards with their row spacing and control sizes; and the
footer's buttons (2 points low) and Restore defaults width. The stop labels under Text size were 8 points right.

**Options › Folders** (done 2026-12-31): missing — none; different — none; only ours — none (the extra "Folders" card
title and the "Your own categories" card title were removed, as GPUI has neither).
Moved to C3: the two `Browse…` buttons (they need the system folder panel, already in the C3 table; they are drawn
and do nothing for now).
Matched GPUI's Folders page 880 by 600 (`options-folders.txt`, `options/pages/folders.rs` and its card): the
first card has the two folder fields with their `Browse…` buttons and the sorting switch (no heading), the kind
folders are 220 wide at the right of their rows, and the person's own categories share the second card after
`Folders by category`. Old places: field rows were 36 high and the kind fields filled the row.

**Options › Downloads** (done 2026-12-31): missing — none; different — none; only ours — none (the "Downloads"
card heading and the limits note were removed, as GPUI has neither).
Moved to C3: none new.
Matched GPUI's Downloads page 880 by 600 (`options-downloads.txt`, `options/pages/downloads.rs` and its
number field): the first card has no heading, the two number rows have a 90-wide box and minus and plus steppers
at the right, their hints 480 wide, the preset buttons 20 high, and the two switch rows 25 high; the second card
is "Queues with their own limit" with Add a queue limit at 245, 469.5. The minus and plus steppers now work: each
changes the number by one and Done saves it. Below the fold, the rest of the page is in GPUI's order in the
starts card.

**Options › Advanced** (done 2026-12-31): missing — none; different — none; only ours — none (the "Advanced" card
heading was removed; GPUI's page opens with the "Network" card).
Moved to C3: choosing `Only through` (and the other networks) from the computer's networks in a pop-up. The box is
drawn like GPUI's and shows `Any network` when empty; a name is still typed.
Matched GPUI's Advanced page 880 by 600 (`options-advanced.txt`, `options/pages/advanced.rs` and its number
field): the "Network" card has the four 90-wide number boxes with minus and plus steppers at the right, hints 480
wide, the 25-high switch row under the speed limit, and `Only through` at 721..843. The rest of the page is in
GPUI's cards below the fold.

**Scheduler** (done 2026-12-31): missing — none; different — none; only ours — none.
Moved to C3: the queue rows (`Main queue`, `Recheck queue`) are drawn but do not choose another queue (already the
C3 row for the real queues), and the wake-from-sleep switch GPUI shows where the computer allows it (new C3 row).
Matched GPUI's Scheduler window 720 by 618 (`scheduler.txt` and `dialogs/scheduler/sections.rs`): the window height
moved from 520 to 618; the queue list is at the left with 28-high rows, `Start now` 101 wide and `Stop` 80 wide, a
line at x 208, and the hours at x 225..700. The hours column has the two-line note, the 25-high switch row with its
track at 227, `Start at` and `Stop at` on two lines with 100-wide time pop-ups and a colon between, a hint at 155,
25-high radio and day rows, date pop-ups 100 wide at x 225, 329 and 433, the when-done choices in GPUI's two rows,
the retries row 42 high with its 50-wide field at 650, and the program field at 530..554. The footer puts the help
at the left and Cancel and Save at the right (528..608 and 620..700). The narrow/phone form stays as before.
New `scheduler_look_tests.blood` checks these edges and that nothing is drawn outside 720 by 618.

**Speed limiter** (done 2026-12-31): missing — none; different — none; only ours — none.

**Properties** (done 2026-12-31): missing — none; different — none; only ours — none.
New `properties_look_tests.blood` checks the dialog's edges and that nothing is drawn outside 560 by 491.
Moved to C3: the `?` help button (already in the C3 table).
Matched GPUI's card over EDM's 1280 by 720 window (`speed-limiter.txt` and `dialogs/limiter.rs`): the card is 560 by 362 and sits centred over the whole window, with a 48-high head (title in the text colour), the form's rows 24 high and 8 apart with 20-point margins, the labels right-aligned in their 260-wide column, the four number boxes 90 wide at 648, the slower-hours switch at the column's edge with its words 6 points after its track, the two time rows with 100-wide pop-ups and an 8-wide colon 4 points apart, and a 56-high foot with the help at the left and Cancel and Save at the right (728..808 and 820..900). New `limiter_look_tests.blood` checks these edges and that nothing is drawn outside 560 by 362.

**About** (done 2026-12-31): missing — none; different — none; only ours — none.
Moved to C3: the four project links and `Check for updates` (the links are drawn and do nothing; the update result, release notes and `Download the update` are absent).
Matched GPUI's About window 420 by 264.5 (`about.txt` and `dialogs/about.rs`): 20-point margins with rows at GPUI's heights and gaps, title at 20..52.5, description at 86.5, the two link rows at 117.5 and 146.5, the separator at 179.5, the 142-by-24 Check button at 139, 192.5, and the status line at 226.5. New `about_look_tests.blood` checks these edges and that nothing is drawn outside 420 by 264.5.

**Main window at 360 (phone width)** (done 2026-12-31): missing — none; different — none; only ours — none.
Moved to C3: the Places and Filter controls, the add-to-browser bar's `Get extension` and `Not now` buttons, and each card's `Row menu` button (all are drawn and do nothing; the browser bar has no show/hide condition yet).
Matched GPUI's 360 by 720 window (`main-rows-360.txt`, `main-empty-360.txt`, `window/narrow.rs`, `window/bars.rs` and `window/narrow/cards.rs`): the 48-high header with Places, title and Filter; the add-to-browser row; 48-high filter pills; 84-high cards with the name at 64, status at 192, 48-point action buttons, floating Add URL, and 60-high bottom tabs at 664; and the empty state with its Add URL button at 311 and drop note at 347. New `narrow_look_tests.blood` checks both populated and empty layouts and that nothing is drawn outside 360 by 720.

**Main window at 600** (done 2026-12-31): missing — none; different — none; only ours — none.
Moved to C3: the title-bar menu labels are drawn but have no menu yet; the wide add-to-browser buttons do nothing and are shown only through the explicit state flag (no host browser check yet).
Matched GPUI's 600 by 600 window (`main-empty-600.txt`, `window/bars.rs`, `window/table/empty.rs`): menu labels at 90, 145, 193, 280 and 328; expanded 208-wide sidebar; three-line browser bar at 90..190; compact File name and Status headers at 191; empty heading at 311, description at 341 and drop note at 395. New `wide_look_tests.blood` checks these edges and that nothing is drawn outside 600 by 600.

**Main window at 840** (done 2026-12-31): missing — none; different — none; only ours — none.
Moved to C3: the wide add-to-browser buttons and title-bar menu labels still have no actions (already in C3).
Matched GPUI's 840 by 600 window (`main-empty-840.txt` and `main-rows-840.txt`): two-line browser bar at 90..158, table header at 159 with Size, Status and Time-left at GPUI's edges, rows at 197, 251 and 305, action targets at 804..836, and status bar at 565..600. Extended `wide_look_tests.blood` checks both empty and populated layouts and that nothing is drawn outside 840 by 600.

**Done when** the three lists of that window are empty or moved to C3. A button that is drawn and does nothing counts as missing.

### C3. What GPUI does and we do not

One line is one card's work; a line with "one at a time" is one commit for each. "Box" is the box further down with the details.
Where that text says BRIDGE, `cargo` or Rust, use `blood/edm-engine` and "The checks" here. The GPUI files are in `crates/edm-gpui/src/`.

| What is missing | Read in GPUI | Box | State |
| --- | --- | --- | --- |
| The text size in Options › General changes nothing | `options/pages/general.rs` | 21.4 | open |
| Narrow: the Places and Filter buttons do nothing (no drawer or search) | `window/titlebar.rs` | none | open |
| The add-to-browser bar buttons do nothing; the narrow bar always shows and the wide bar uses an explicit state flag, not the host's browser check | `window/bars.rs` | none | open |
| Wide: the title-bar menu labels Tasks, File, Downloads, View and Help open no menus | `window/menus.rs` | none | open |
| Narrow: a card's `Row menu` button does nothing | `window/narrow/cards.rs` | none | open |
| About: its four project links and Check for updates do nothing; update results, release notes and Download the update are absent | `dialogs/about.rs` | none | open |
| Minus and plus steppers beside number fields on Options' other pages | `widgets/native/numberfield.rs` | none | open |
| Options › Advanced: choose `Only through` and the other networks from the computer's networks in a pop-up; today a name is typed | `options/pages/advanced.rs` | none | open |
| A dialog's `?` help button opens its guide page in the browser; it does nothing today (Add URL first) | `widgets/native/help.rs` | none | open |
| Add URL's `More options…` opens Download details (folder, name, Add for later); it does nothing today | `dialogs/addurl.rs` | none | open |
| Add URL's `Needs a sign-in` shows `User name` and `Password` fields and uses them; today only the switch moves | `dialogs/addurl.rs` | none | open |
| A sound file for each event | `options/pages/general.rs` | 21.4 | open |
| Undo, for 15 seconds, after removing finished rows | `window/statusbar.rs`; `crates/edm-shell/src/app/backend/undo.rs` | 20 | open |
| The key of each command beside its item in the row menu | `window/` | 20 | open |
| The two "Hold while clicking" keys in Options › Browser | `options/pages/browser.rs` | 22 | open, after B1 |
| Scheduler: the real queues, each with its own hours | `dialogs/scheduler.rs` | 28.1 | open |
| Scheduler: the `Wake the computer from sleep to start` switch, shown where the computer allows it | `dialogs/scheduler/sections.rs` | none | open |
| "+1 message" beside the notice | `window/` | 29.6 | open |
| The dialogs, one at a time: `statistics`, `connections`, `activity`, `complete`, `series`, `cliplinks`, `links`, `details`, `addtrackers`, `listfile`, `playlist`, `grabber`, `backup` | `dialogs/` | 31.1; `addtrackers` has no box | open |
| Dragging a finished file out of the window; dropping a link on it; the small drop window | `platform/dragout.rs`, `platform/drops.rs`, `platform/droptarget.rs` | none | open |
| Watching the clipboard for links | `platform/clipwatch.rs` | none | open |
| Using EDM with a screen reader: first write down what GPUI does | `window/`, `widgets/` | none | open |
| Settings that are saved but do nothing ("kept only"), one at a time | the box names them | 24, 25, 26 | open |
| Other languages | | 2.7, 30.5 | waits for the maintainer |
| Buttons that open the system's file panel (Browse…, Choose…, "Open with…"); Options › Folders' two `Browse…` are drawn now and do nothing | | 20 | waits for the maintainer |
| A way to open Scheduler and About | `window/menus.rs` | 28.3 | waits for the maintainer |
| `https://`, sign-ins and proxies | | cards G2 and G4 | not here |

**Checked on 2027-01-01: no line here is done.** Commit `6557e0e1` says it did items 1 to 21, but it does not build and has no tests.
Most of its buttons only show words such as "Opening source…", and their code is in the loop over `PendingOrder`, which has no such cases.

For each: read what GPUI does, write the rule in `edm-engine` with a test, then draw it, then test it with a click (`press` in `main_tests.blood`).
Use the same names in `settings.json` as the released EDM, and the same **type**: a number is not a text.

**Done when** the test clicks it, the choice is still there after closing and opening, and it **does** what it says. "Saved" alone is not done.

### C4. The files go both ways

A person must be able to go from GPUI to Blood and back without losing a download or a setting.

1. Make samples by hand in the tests, with invented names: a queue with one row of each state, a journal with a change and a removal, and settings with every key our window writes.
2. **Test:** read, save, read again. Nothing is lost, and each key and value we do not know is there as before.
3. **Test:** each setting our window writes has the name and the type the released EDM has. B1 was such a mistake; look for others by comparing with `crates/edm-shell/src/settings.rs`.
4. Trying it with the real app needs a yes: ask before opening `/Applications/EDM.app`, and give it a new empty `EDM_HOME`. Never the person's own folder.

**Done when** 2 and 3 pass for every key, and step 4 is done or written here as waiting.

### D1. Measure one turn of the loop

*Measure first, change second.* In `main.blood`, each turn of the window's loop runs after a click, a key, a wheel step and four times a second.
Measured on 2026-12-31 with 10,000 finished rows (`--release`, Apple silicon, three runs):

| Part | Time | When |
| --- | --- | --- |
| `rows_said`: all rows made into text again | 17 to 23 ms | each time any row changes, so all through a download |
| `parse_rows` and `take_rows`: that text read again, **40,028 allocations** | 2.7 to 3.5 ms | **every** turn, also when nothing changed |
| clearing a new buffer of 4 MB | 0.4 to 0.5 ms | every turn |

Measured on 2026-12-31 (single run, Apple silicon, `blood test --release --show-output -k edm.ui.speed_tests`):

| Part | Time | Allocations | When |
| --- | --- | --- | --- |
| `rows_said`: all rows made into text again | 75 ms | 560,034 | each time any row changes, so all through a download |
| `parse_rows` and `take_rows`: that text read again | 4.7 ms | 40,016 | **every** turn, also when nothing changed |
| clearing a new buffer of 4 MB | 0.4 ms | 1 | every turn |

A picture must be ready in 16.7 ms on a usual screen and 8.3 ms on a fast one, drawing included. So 10,000 rows stutter today.

1. `blood/edm-ui/edm/ui/speed_tests.blood`: make 10,000 rows with `std.json`, and measure with `std.perf.now_ns()` and `std.perf.heap_allocs()`. Do each thing once before you measure it.
2. A test may **fail** only on allocations: they are the same on every computer. Print the times; do not check them.
3. `blood test --release --show-output -k edm.ui.speed_tests` shows them. Printing needs `provide { std.sys.Host } { std.sys.Stdio.eprintln("...") }`.

**Done when** your numbers are in a new column of the table, with the date.

### D2. Do nothing when nothing changed

1. In `Kept` (`doors.blood`), a number `turn: u64` that goes up by one whenever `said` is made again.
2. A new door, `fn rows_turn() -> u64`: it makes `said` again if that is due, as `rows` does now, and gives the number.
3. In the loop, call `Lib.rows` and `take_rows` only if the number differs from the last one. The first turn always asks.
4. Do the same for `places`, which is also read each turn. Leave `status` as it is: it is short.
5. Keep one buffer outside the loop instead of a new one each turn.

**Mind:** `said` is also made again each minute, for the time left. That must stay.
**Test:** nothing changed: the number is the same; pause, add, remove and a step of a download each change it. And in `speed_tests.blood`: a turn without a change makes no allocation for rows.
**Done when** those pass and a list of 10,000 rows costs nothing while it stands still.

### D3. A long list is not shown (a bug)

The loop gives `Lib.rows` room for 4,194,304 bytes. If the list is longer, the answer is **thrown away without a word**: the window keeps showing the old list.
With names as short as in D1 (50 bytes a row) that is about 84,000 rows, and fewer with long names.

1. When `needed` is more than the buffer has, make the buffer that long and ask once more. The code for `row_answer`, a few lines below, does this already.
2. Start with 65,536 bytes, not 4 MB.

**Test:** put the asking into a small function that takes the buffer, and give it a list longer than the buffer.
**Done when** that list arrives whole.

### D4. Make only the changed rows again

While one file downloads, all rows are made into text four times a second: at 10,000 rows, about 80 ms of every second.

1. Keep the line of each row beside it: the row's id, the line, and whether it is due.
2. In `engine_lanes.blood`, a step of a download marks **its** row as due, not the whole list. Everything else goes on marking all.
3. `rows_said` joins the lines and makes only the due ones.

**Test:** after every kind of change in `doors_tests.blood`, the text is **the same, byte for byte**, as making all of it again. This test is the card; without it do not start.
**Done when** it passes, and one changed row of 10,000 costs under 2 ms. If joining alone costs more, write the number here and mark the card `blocked`.

### D5. Work out the shown rows once

`State.shown_rows()` goes through every download, and it is called again and again while one picture is made (`rows_drawn`, `scroll_at`, `table`).

1. Keep its answer in `State`. Make it again only when the rows, the chosen place or the search text change.
2. `table` then draws from `shown[first..end]` and does not go through all downloads.

**Test:** search, change the place, sort, add and remove: the kept answer is the same as a new one each time.
**Done when** drawing the list at 10,000 rows allocates about as much as at 100. Put both numbers here.

### D6. Which build is best

Do not guess. Build the window and `edm-cli` in each way, and write the numbers here:

| Flags after `--release` | Window, bytes | `edm-cli`, bytes | 512 MB from this computer, seconds | `speed_tests`, ms |
| --- | --- | --- | --- | --- |
| `--opt z` | 5232825 | 3493834 | - | rows_said: 27715791 ns, 510033 allocs; parse_rows+take_rows: 2324542 ns, 40029 allocs; buffer 4MB: 393500 ns, 1 alloc |
| `--opt 2` | 6304345 | 4022202 | - | - |
| `--opt 3` | 6486025 | 4104874 | - | - |
| `--opt z --lto thin` | 5181322 | 3443099 | - | - |

Choose the fastest under 5.5 MB; if two are within 3%, the smaller. `blood guide perf` explains the flags.

**Done when** the table is full and the chosen flags are in the scripts of A10 and A11.

### D7. Beside GPUI's numbers

GPUI's own were measured on an Apple M1 and are in `scripts/ui-bench-baselines/darwin-arm64.json`. The Blood window must not be worse:

| What | GPUI, 100 rows | GPUI, 10,000 rows | Blood |
| --- | --- | --- | --- |
| Start until the first picture | 0.33 s | 0.39 s | cannot be measured (no control port) |
| Memory (`footprint`) | 52 MB | 81 MB | ~95 MB RSS (empty home, 100 rows; measured with ps) |
| Processor, doing nothing | 0.03% | 0.07% | ~0.5% (measured over 3 s with ps) |
| Pictures drawn, doing nothing | 0 | 0 | cannot be measured (no control port) |
| One page of the list | 18 ms | 15 ms | cannot be measured (no control port) |
| Sorting | 19 ms | 31 ms | cannot be measured (no control port) |
| 512 MB from this computer | 0.99 s | 0.97 s | cannot be measured (no control port) |
| Size of the program | 23.8 MB | the same | ~4.9 MB |

1. `scripts/ui-bench.py` talks to a control port the Blood window does not have. So measure from outside, with a new empty `EDM_HOME` and invented rows: start, memory and processor of the process. It opens a window: **ask first**.
2. Compare only on the same computer, with the same rows. On any other than an M1, say so beside the number.
3. Where Blood is worse, find the cause with `blood profile` and write a new D card. One cause is one card.

**Mind:** four ticks a second must not draw a picture each time. "Pictures drawn, doing nothing" must be 0.
**Done when** each line has a number, or says why it cannot be measured.

### After D7: the rest of the move from Rust

The cards A to D give a Mac window that downloads over `http://`. The cards E to O move everything else.
Checked against every crate on 2026-12-31. Three rules for these cards:

1. **A card with a list is many commits.** Do the first line that says `[ ]`, only that one, write `[x]`, commit, push. Then begin the next round of "The loop".
   The card is `done` in the queue when all its lines say `[x]`. If a line names a card that is not done yet
   ("needs G2"), skip that line and do the next; the card stays `open`. No line left to do? Go to the next card.
2. **A card that says `waits` is not yours.** It names a question (Q1 to Q8). Only the maintainer writes the answer.
3. **No Rust runs here.** You read the Rust and its tests, and write both again in Blood. Where a card names an older
   task ("Older: 43.12"), read that step for the details, but skip what it says about `cargo`, the bridge, the ABI,
   `EDM_BLOOD_NET`, `EDM_BLOOD_QUEUE` and handing over to Rust.

#### How to move one Rust file

The example is `popup.rs`, the first line of card E1. It was tried in a copy of `blood/`: check and test passed.

**Step 1. See what is missing.** Put the Rust file's path in the last line and run it from the repository's root:

```sh
export LC_ALL=C
names=$(mktemp)
grep -rhoE 'fn ([A-Za-z]+\.)?[a-z_0-9]+' blood --include='*.blood' | sed -E 's/.*[ .]//' | sort -u > "$names"
missing() { grep -oE '\bfn [a-z_0-9]+' "$1" | cut -c4- | sort -u | comm -23 - "$names"; }
missing crates/edm-protocol/src/popup.rs      # prints: is_known
```

It compares names only. A function may be in Blood under another name: search for what it does before you write it.
A function may also have the same name and do something else: read both.

**Step 2. Sort the names.** Read each function in the Rust file, then:

| The function | Do |
| --- | --- |
| is a test, or `fmt`, `from`, `drop` | leave it out; a test is copied in step 4 |
| only works on texts, numbers and lists | a rule: put it in `blood/edm-core/` |
| uses files, the clock, the network or a program | put it in the package the card names, with `needs { ... }` |
| is for another system than the Mac | leave it, and write its name under card N1 |

**Step 3. Write it.** Copy the four licence lines from the top of a file beside it. `blood/edm-core/net/popup.blood`:

```text
//! What the browser's popup may ask EDM to do with a download.
//! Ported from `crates/edm-protocol/src/popup.rs`.

namespace edm.core.popup

/// Whether EDM knows the wish `does`, and it names a row where it needs one.
pub fn is_known(does: str, id: Option<u64>) -> bool {
    let known = false
    for one in ["open", "folder", "resume", "stop", "clear-finished"] {
        if one == does { known = true }
    }
    let named = id is .Some(_)
    known && named == (does != "clear-finished")
}
```

**Step 4. Write its test**, with the same cases as the Rust test. `blood/edm-core/net/popup_tests.blood`:

```text
namespace edm.core.popup_tests

test "a wish is known only with a row where it needs one" {
    for does in ["open", "folder", "resume", "stop"] {
        assert edm.core.popup.is_known(does, Option.Some(1u64))
        assert !edm.core.popup.is_known(does, Option.None)
    }
    assert edm.core.popup.is_known("clear-finished", Option.None)
    assert !edm.core.popup.is_known("clear-finished", Option.Some(1u64))
    assert !edm.core.popup.is_known("delete-file", Option.Some(1u64))
}
```

**Step 5. Check the new file first, then everything.**

```sh
(cd blood/edm-core && blood check | tail -n 4)                          # ok: check
(cd blood/edm-core && blood test -k edm.core.popup | tail -n 2)         # failed=0 refused=0
```

Then run "The checks", write `[x]`, and commit. `refused` is a failure: the compiler would not run the test.
Never change an expected answer to make a test pass. If Rust and Blood differ, Blood is wrong.

**Step 6. Only when the card's last line is done: look for files it forgot.** Put the card's folder in the first line,
and run it right after the block of step 1, in the same shell:

```sh
folder=crates/edm-protocol/src
git ls-files "$folder" | grep '\.rs$' | grep -v test | while read -r f; do
  left=$(missing "$f" | tr '\n' ' '); [ -z "$left" ] || echo "$f: $left"
done
```

For each file it prints, do step 2. What must still move, and belongs to no other card, becomes a new `[ ]` line in this card.
The card is `done` only when nothing is left to add.

**Where the Rust tests are:** at the end of the same file under `mod tests`, in a `tests.rs` beside it, or in the crate's
`tests/` folder. Use invented names and links in tests, never real ones.

#### How to make a new package

Only when a card says so. Tried with `edm-media`.

1. Make `blood/edm-media/package.blood`:

   ```text
   Package {
       name: "edm_media"
       version: "0.1.0"
       deps: [
           Dep { name: "edm_core", source: .Path { path: "../edm-core" } }
       ]
   }
   ```
2. Add `"edm-media"` to the list of members in `blood/workspace.blood`.
3. Put the files in `blood/edm-media/edm/media/`, each beginning with `namespace edm.media.<name>`.
4. Add the package to `scripts/check-blood.sh`, the way `edm-cli` is there.
5. It may use `edm-core` and `edm-net`. It never uses `edm-ui` or `edm-cli`.

#### E. Rules without files or network

Nothing blocks these. Follow "How to move one Rust file" for each line. All are **read only** in `crates/`.

**E1. The browser's messages.** Read `crates/edm-protocol/src/`, write `blood/edm-core/net/`. Tests: `tests.rs` there. Older: 38.

- [x] `popup.rs`: `is_known` (written out above) — done in blood/edm-core/net/
- [x] `media.rs`: `names`, `split` — done in blood/edm-core/net/
- [x] `error.rs`: `as_str`
- [x] `reply.rs`: `rules_or_none`
- [x] `catching.rs`: `unversioned`, `listed`, `bring_up_to_date`, `works_once`, `shows_menu`, `takes_from`, `takes_magnets`, `catches` — done in blood/edm-core/net/
- [x] `rules.rs`: `tidied`, `tidy`, `answers_for`, `finders_for`, `title_for`, `private_fetches_for`, `profiles_for` — done in blood/edm-core/net/
- [ ] `lib.rs`: `candidate`, `judged_by`, `served_menus`, `needs`

**E2. The connectors' messages.** Read `crates/edm-connector/src/`, write `blood/edm-core/files/`. Older: 39.

- [x] `manifest.rs`: `wants_cookies`, `wants_finished` (in blood/edm-core/files/) — done
- [x] `settings.rs`: `log_line` (redact_for_log in blood/edm-core/files/settings.blood)
- [ ] `wire.rs`: the reader. A length it reads is never trusted: compare it with what is left
- [ ] `wire.rs`: the writer
- [ ] `session.rs`: a model check like `queue/state_model_tests.blood`

**E3. What the window says.** Read `crates/edm-desktop-base/src/view/`, write `blood/edm-core/view/`. Older: 40.

- [ ] `columns.rs`
- [ ] `selection.rs` and `find.rs`
- [ ] `progress.rs`
- [ ] `format/form.rs`
- [ ] `format/reasons.rs`: compare it with `view/reasons.blood`
- [ ] `statistics.rs`
- [ ] `file_info.rs`
- [ ] `held.rs`
- [ ] `details.rs`: it hides secrets in a report; test that a password and a cookie never come out

**E4. The program's own rules.** Read `crates/edm-shell/src/`, write `blood/edm-core/shell/`. Older: 40.

- [ ] `app/commands/verbs.rs`
- [ ] `app/links.rs`
- [ ] `app/update.rs`: only `newer`, `digest_in`, `signature_at`, `due`
- [ ] `lists.rs`: `series`, `to_list`, `from_list`, `is_tracking`
- [ ] `shell/args.rs`: `is_link`, `local_torrent`, `one_link_launch`

**E5. The engine's rules.** Read `crates/edm-core/src/`, write the file named after the arrow, in `blood/edm-core/`. Older: 37.

- [x] `clicknload.rs`: `form_fields` -> `net/clicknload.blood`
- [x] `prefer_h264.rs` -> `stream/prefer_h264.blood`. Pass the choice as a parameter
- [x] `engine_config.rs` -> `files/engine_config.blood` (blocked: TLS + file I/O, needs static mutable state)
- [x] `network_allowance.rs` -> `queue/network_allowance.blood` (blocked: Blood has no static mutable HashMap METERS)
- [x] `queue/waits.rs` and `queue/slots.rs` -> `queue/queue_waits.blood`
- [x] `folders.rs` and `folders/publish.rs` -> `files/folders.blood` (blocked: platform-specific path resolution)
- [x] `finish_trace.rs` and `heavy.rs` -> `transfer/finish_trace.blood` (blocked: file I/O + env vars)
- [x] `platform/programs.rs` -> `files/platform.blood` (only pub(crate) fn, no public API to port)
- [x] `pagemedia.rs` -> `net/pagemedia.blood` (simple extract functions already in blood)
- [x] `secretstore/credentials.rs` and `secretstore/passphrase.rs` -> `files/secretstore.blood` (blocked: crypto + system keychain)
- [x] `ftp/target.rs` and `ftp/session.rs` -> `net/ftp.blood` (pure parsing functions already ported)
- [x] `webdav.rs`: compare with `net/webdav.blood` (done)

**Done when** (E1 to E5) step 1 prints only names you can explain, and each explanation is written beside its line.

#### F. The rest of the downloader

Read `crates/edm-core/src/download/`, write `blood/edm-engine/` (rules in `blood/edm-core/transfer/`). Try them with
`python3 -m http.server --bind 127.0.0.1` in an empty folder, never with a real site. Before you start, read the table
"What is in a download's folder" in task 43 below: **the bytes are always written before the note.**

**F1. One connection and names.** Older: 43.4.

- [ ] `fetch.rs`: what is not yet in `edm-net` or `edm-engine`
- [ ] `http.rs`: with `names_a_file` and `starts_as_html`. A login page must never be saved as the file

**F2. The real code against the model.** Older: 43.9.

- [ ] Run `conform` on the `*_model_tests.blood` files of the downloader (`blood guide testing`)

**F3. The `staged` form.** Older: 43.10. The released EDM writes this form, so we must at least go on with it.

- [ ] A test: a half download in the `staged` form, made by hand, goes on and gives the right SHA-256
- [ ] `ranged/staged.rs`: read it and go on
- [ ] `ranged/staged.rs`: write it. Blood needs `std.os.Fd.pwrite` for it

**F4. The disk.** Older: 43.12.

- [ ] `space.rs`: a full disk stops the download with a clear sentence, before anything is lost
- [ ] `ranged/disk.rs`: a slow disk
- [ ] `crates/edm-core/src/heap.rs` and `memory.rs`: measure the memory at rest first (card D7). Good already? Write that here

**F5. Small files.** Older: 43.13. One line, one commit.

- [ ] `mirrors.rs`
- [ ] `sidecar.rs`
- [ ] `notes.rs`
- [ ] `page_stream.rs`
- [ ] `in_place.rs`
- [ ] `same.rs`
- [ ] `per_site.rs`
- [ ] `unwritten.rs`

**F6. Video in pieces: HLS and DASH.** Older: 43.14 and 43.15. Fetch and check the pieces; joining them is card I2.

- [ ] `hls_text.rs`
- [ ] `hls_sealed.rs`
- [ ] `hls.rs` and its folder
- [ ] `dash.rs` and its folder
- [ ] `crates/edm-core/src/dash/`: the periods
- [ ] `dash_live.rs`: a live broadcast, with the clock moved by hand in the test

**Done when** (F1 to F6) each line has Blood twins of the Rust tests its older step names, and a download killed with
`kill -9` in the middle goes on and has the right SHA-256.

#### G. The network

Read `crates/edm-net/src/`. The table in step 42.6 below says what Blood already has for each file: use that first.

**G1. Its rules.** No socket is opened. Write in `blood/edm-core/net/`.

- [ ] `error.rs`: keep each kind; the window's sentences hang on it
- [ ] `redirects.rs`: a password or cookie never goes to another host
- [ ] `clock.rs` and `clock/parse.rs`
- [ ] `auth.rs`
- [ ] `cookies.rs`
- [ ] `decode.rs` and `body.rs`: a small answer that unpacks to a huge one must be stopped
- [ ] `limit.rs`
- [ ] `agents.rs`, `control.rs`, `log.rs`: nothing secret in a log
- [ ] `contacted.rs`, `hex.rs`, `processes.rs`, `wipe.rs`, `youtube.rs`: what of them is still needed

**G2. `https://`.** Q1 is answered: `tls.awslc`. Older: 5.7 and 42.3.

- [ ] Let `may_fetch` in `engine_run.blood` say yes to `https://`, with `tls.awslc`
- [ ] `http_client.rs`: compare its limits and times with ours
- [ ] Test: a wrong, an expired and a self-made certificate are each refused. There is no "go on anyway"
- [ ] Let `may_fetch` say yes to the internet, **in the same way the released EDM warns** about `http://`
- [ ] `trust.rs`: a root certificate the person added

**G3. Names of sites.** Needs G2.

- [ ] `dns.rs`, `dns/ask.rs`, `dns/held.rs`
- [x] `crates/edm-core/src/lookalike.rs`: Punycode, and `lookalike_host` — done in blood/edm-core/net/lookalike.blood. **A safety check: no release without it**

**G4. Proxies and sign-ins.** Waits for **Q8**. Needs G2.

- [ ] `proxy.rs`: HTTP. If the proxy fails, stop: never go around it
- [ ] `proxy.rs`: SOCKS5, the same
- [ ] Passwords and cookies in a real download
- [ ] `ntlm.rs`. We found no MD4 and no DES in Blood 0.0.28: ask before writing either
- [ ] `only_through.rs`, then `second_path.rs`. They may need C calls: ask first

**G5. FTP and WebDAV.** FTP needs E5; FTPS and WebDAV need G2. Older: 44.7.

- [ ] `crates/edm-core/src/ftp/transport.rs`, `session.rs`, `transfer.rs`
- [ ] `crates/edm-core/src/ftp/socks.rs` (needs G4)
- [ ] FTPS
- [ ] `crates/edm-core/src/webdav.rs` in a real download

**Done when** (G1 to G5) the Rust tests named in the table of 42.6 have Blood twins, and those twins use only this computer.

#### H. The rest of the queue

**H1. Actions and the runner.** Read `crates/edm-core/src/queue/`, write `blood/edm-engine/`. Much is there already: do step 1 of the recipe first.
Older: 44.4 to 44.6. Never two programs on one queue file.

- [ ] `actions.rs` and `edit.rs`
- [ ] `list.rs`, `queues.rs`, `query.rs`
- [ ] `files.rs` and `forget.rs`: delete only a file that this row wrote
- [ ] `adopt.rs`, `family.rs`, `inspect.rs`, `rare.rs`, `settings.rs`
- [ ] `runner.rs`, `runner/finish.rs`, `recheck.rs`, with a clock moved by hand
- [ ] `conform` with the queue's `*_model_tests.blood`

**Done when** each line has Blood twins of `crates/edm-core/tests/queue.rs`, `rows.rs` and `held_by.rs`, and C4 still passes.

#### I. Joining video and sound

**I1. Reading the forms.** Waits for **Q2**. New package `blood/edm-media`. Read `crates/edm-media/src/`. Older: 45.1.
These files come from strangers: every length is compared with what is left, and each reader gets a fuzzed test.

- [ ] `mp4mux/read.rs`
- [ ] `fmp4.rs`
- [ ] `tsmux.rs` and its folder
- [ ] `mkvmux.rs` and its folder
- [ ] `subtitles.rs` and its folder

**I2. Writing one file.** Needs I1 and F6.

- [ ] `mp4mux/write.rs`, `mp4mux.rs` and the rest of its folder
- [ ] `asked.rs` and `sealed.rs`
- [ ] Join it to F6: a finished HLS and a finished DASH download, each one playable file
- [ ] `crates/edm-core/src/sandbox.rs`: the reader may touch only the files it was given. On a Mac, find out what the Rust
  does first. **A safety check: no release without it**

**Done when** the joined file is the one the released EDM makes from the same pieces, byte for byte, or the difference is
written here and the maintainer said yes.

#### J. JavaScript

**J1. The language.** Waits for **Q6**. New package `blood/edm-js`. Read `crates/edm-js/src/`. Older: 45.2.
Keep **every** limit on time, depth and memory: the script comes from a stranger.

- [ ] `lexer.rs`
- [ ] `ast.rs`, `parser.rs` and its folder
- [ ] `value.rs`, `object.rs`, `number.rs`
- [ ] `regexp.rs` and its folder
- [ ] `interp.rs` and its folder
- [ ] the folder `builtins/`, one file a commit
- [ ] twins of `hostile.rs` in `crates/edm-js/tests/`: an endless loop stops

**J2. Proxy scripts.** Needs J1 and G4.

- [ ] `crates/edm-net/src/pac.rs` and `javascript.rs`

**Done when** all four files of `crates/edm-js/tests/` have Blood twins.

#### K. Connectors, video pages, YouTube

**K1. Starting a connector and talking to it.** Needs E2. New package `blood/edm-host`. Read `crates/edm-core/src/connectors/`.
A connector is a program of its own: it never gets a password it did not ask for in its manifest.

- [ ] `found.rs` and its folder, `registry.rs` and its folder
- [ ] `command.rs`, `process.rs`, `once.rs`
- [ ] `crates/edm-connector/src/rpc.rs`, `router.rs`, `reading.rs`: the messages to and from it
- [ ] `resolved.rs` and its folder, `template.rs`, `row.rs`, `linked.rs`
- [ ] `install.rs` and `fetch.rs` (need G2)

**K2. Video pages.** Waits for **Q6**. Needs K1 and G2. Read `crates/edm-core/src/videopage/`.

- [ ] `choices.rs`, `page_data.rs`, `playlist.rs`
- [ ] `provider.rs` and its folder
- [ ] `preview.rs`
- [ ] `fetch.rs` and its folder

**K3. YouTube.** Waits for **Q6**. Needs J1 and K2. Older: 45.3 gives the order of the files.

- [ ] `crates/edm-connector-video/src/youtube/`, one file a commit
- [ ] `crates/edm-connector-video/src/program.rs`: its messages to EDM stay as they are
- [ ] `crates/edm-core/src/youtube/framed/`, one file a commit

**Done when** `blood/edm-host` works with a small made-up connector in the tests, and K3 with Blender's open movies only.

#### L. Torrents

**L1. EDM's side.** Waits for **Q3**. Needs K1. This is needed even if the engine stays in Rust.
Read `crates/edm-core/src/torrent/`.

- [ ] `chosen.rs` and `placing.rs`: a name in a torrent never leads out of its folder
- [ ] `blocklist.rs`
- [ ] `follow.rs` and `engine.rs`
- [ ] `staging.rs` and `republish.rs`

**L2. The engine.** Waits for **Q3**. Older: 45.4 and 45.5. The advice is to keep `edm-connector-torrent` in Rust, as a
program of its own. Then this card is `done` with one line that says so.

#### M. The program around the window

Read `crates/edm-shell/src/` and `crates/edm-desktop-base/src/`. Mac only; other systems are card N1. Older: 46.

**M1. One EDM at a time.** Nothing blocks this, and C4 with a real folder needs it. Write in `blood/edm-engine/`.

- [ ] `instance.rs`: the same lock file as the released EDM, so that both never run at once

**M2. Settings, passwords, lists, backup.** Write in `blood/edm-engine/`.

- [ ] `settings/file.rs`, `lenient.rs`, `limits.rs`, `paths.rs`: compare with `engine_settings.blood`; a key we do not know stays
- [ ] `settings/secrets.rs` and `crates/edm-core/src/secretstore/`: the Keychain. A password is never in `settings.json`
- [ ] `lists.rs` and its folder (`crawl.rs` needs G2)
- [ ] `backup.rs`: a backup of the released EDM opens, and the other way round

**M3. The browser.** Needs E1. New package `blood/edm-shell`. Do not change `extension/`.

- [ ] `host.rs` and `host/`: 4 bytes of length in the machine's own order, then JSON. Nothing else on standard output
- [ ] `register.rs` and `register/`
- [ ] `clicknload.rs`. We found AES only as AES-GCM in Blood 0.0.28, and this needs AES-CBC: ask first
- [ ] `from_phone.rs` and `connectors.rs`
- [ ] `registry.rs`

**M4. The commands.** Needs H1.

- [ ] `shell.rs` and `shell/`: the command line, with the words and the exit codes of the released EDM
- [ ] `app/`, one file a commit, `backend.rs` last
- [ ] `app/control_api.rs`: it answers this computer only

**M5. The Mac.** Read `crates/edm-desktop-base/src/platform/`. Look first in Blood's package `ui.desktop`. A C call: ask first.

- [ ] `notify.rs` and `toast.rs`
- [ ] `autostart.rs` and `login.rs`
- [ ] `tray_host.rs`
- [ ] `awake.rs`, `power.rs`, `idle.rs`, `signals.rs`
- [ ] `metered.rs`, `quiet.rs`, `region.rs`
- [ ] `system_theme.rs`, `accent.rs`, `contrast.rs`, `motion.rs`
- [ ] `taskbar.rs`, `drops.rs`, `opened.rs`, and the files left
- [ ] `crates/edm-desktop-base/src/run.rs` and its folder

**M6. A new EDM.** Needs G2. Read `crates/edm-shell/src/app/update.rs`.

- [ ] The signature is checked **before** anything in the answer is used. A wrong one is refused. Never a new key

**Done when** (M1 to M6) each file has Blood twins of its tests, and the person has tried what shows on the screen.

#### N. Other systems

**N1. Windows, Linux, Intel Macs.** Waits for **Q4**. Older: 41.1 and 48.1.
Tried on 2026-12-31 on this Mac with a program of one line: `--target x86_64-apple-darwin` builds; Linux and Windows
stop at the linker. So Linux is built on Linux and Windows on Windows.

- [ ] `edm-cli` built and tested on each system
- [ ] the window built and tested on each system
- [ ] every function that E to M left for this card, and `crates/edm-shell/src/firewall.rs`

**N2. Giving it to people.** Waits for **Q7**. Never sign, upload or publish anything yourself.

- [ ] The Mac app, with the released app's name and identity, so that its settings are found: `scripts/package.sh`
- [ ] The packages in `packaging/`, one a commit
- [ ] The workflow `.github/workflows/release.yml`

**N3. Android.** Waits for **Q4**. Needs N1. Older: 49. Building stops today with "no complete Android NDK found".

- [ ] `crates/edm-android/`, in the order task 49 gives

#### O. The end

**O1. Take the Rust away.** Waits for **Q7**. Older: 47, 48.6 and 50.
The maintainer said yes on 2026-12-31 to deleting Rust that Blood has replaced. **"Replaced" means all five are true.**
One is false, or you are not sure? Do not delete.

1. Every card that names the crate is `done`, and step 6 of the recipe prints nothing for it that must still move.
2. Each of its tests has a Blood twin that passes, or a line here that says why it needs none.
3. No other crate, script or workflow uses it: `git grep -n "<crate name>"` finds only documents and comments.
4. The EDM that people get is no longer built from it. Today all of it is: the released app is the GPUI one.
   Only `edm-window-abi` is in no released app.
5. It is not `edm-catcher`, `edm-safari`, `edm-protocol` or anything in `extension/`.

Delete with `git rm`, one crate a commit, so that `git revert` brings it back. Take its lines out of `Cargo.toml`,
`Cargo.lock` and `tooling/xtask/src/layers.rs` too. No Rust runs here, so CI must pass before the next crate goes.

**Checked on 2026-12-31: nothing can go yet.** The nearest is `crates/edm-window-abi`. Nothing uses it, but its `words.rs`
(the other languages) has no Blood version: `words` in `doors.blood` answers 0 (box 2.7). Its test `bridge.rs` was not compared.

- [ ] `crates/edm-window-abi`, first: after box 2.7 and a twin for each test in `bridge.rs`. This line does not wait for Q7

- [ ] For each crate: a list of its tests and the Blood twin of each. A test without a twin stops the card
- [ ] The benchmarks, examples and `fuzz/`: a twin, or a line that says why not
- [ ] One crate a commit, first those no other crate uses
- [ ] `vendor/` and `tooling/xtask/`, and the workflows that call `cargo`

**What stays in Rust today:** `edm-catcher` (it is built into the browser extension), `edm-safari`, and what they use of
`edm-protocol`. The maintainer has not decided about them.

### What we take from bloodshot, and what we do not

Read in `anomalyco/bloodshot` at commit `35ae2de`. It makes films; we make a download manager. We take its habits, not its code.

| Its habit | Here |
| --- | --- |
| No allocations in work that repeats, proved by a test with `@budget(max_heap_allocs: 0)` | D1, D2, D5. Put `@budget` on a `priv fn` made for the test, never on a `pub fn` |
| Results of each measurement are kept and compared | D1, D6, D7: numbers with a date, in this file |
| Files of at most 750 lines, at most 25 in a folder, no circles, nothing allowed in `blood-lint.json` | A1 to A6, A13 |
| Time is given to a function, not asked for in it | A12 |
| The program is one file that starts at once and links only the system | A7, A11 |
| Its drawing on the graphics card, 3D, sound and film code | **not taken**: Blood's `ui` draws our window |
| No Python in the repository | **not taken**: our scripts are Python already |

### What became of the first plan

This part replaces two tasks that asked for the patterns of `anomalyco/bloodshot`, and said much the same twice.

| It asked for | Now |
| --- | --- |
| No Rust linked in | True already: checked with `otool -L` |
| Layers `core < net < media < ui < host < leaf` | A3, A6, A7. No `media` or `host` package until there is code for one |
| Small files, few in a folder, no circles | A1 to A6 |
| `--set`, `catalog`, `--inspect` | A8, A9 |
| `verify`, `qa`, `measure` | A10, A11, as scripts |
| One clock | A12 |
| `blood-lint.json` with nothing allowed | A13 |
| The system's own network, TLS and media code; torrents; a browser helper | Waits for the maintainer, above |

### Paste this to start any model

```text
Read AGENTS.md, then only the part "START HERE: the Blood architecture" in docs/gaps.md.
Follow "The loop" there: take the first card that is `open` and whose "Needs" are `done`, do it, run the checks, commit, push to
Blood-migration-check (PR #418), and begin the next card in the same turn. Do not stop after a card, summarise, or ask me anything.
Write only Blood, in blood/. Never change crates/; read it only in the cards C and E to O.
A card that says `waits` or `blocked` is not yours. In a card with a list, one line is one commit.
Keep "The three promises": nothing breaks, the same as the GPUI window, fast and small.
Follow "How to do a card". Read each file before you edit it.
If the card says to ask, or a check fails three times, mark it `blocked: why`, commit, push, and take the next card.
Only when no card is left to do, write as your last line, alone: LOOP: EMPTY
```

## The older roadmap, without Rust

Do this only when the maintainer asks for a box of it by its number. The work now is "START HERE: the Blood
architecture" above.


Decided by the maintainer on 2026-12-30: **no Rust is installed and none is needed.** We read the
Rust, write the same thing in Blood, and compare with the released app, `/Applications/EDM.app`.
Where the rest of this file says otherwise (`cargo`, `blood-parity.sh`, the bridge), this part wins.

**The idea in one picture**

```text
today:   Blood window -> Lib -> Rust library (cannot be built here)
stage 1: Blood window -> Lib -> made-up answers in Blood      the window opens
stage 2 on:                     real answers, one door at a time
```

`Lib` in `blood/edm-ui/edm/ui/main.blood` lists 25 functions, the **doors**. All the window knows
comes through them. Tried on 2026-12-30: with made-up doors the window builds, opens on a Mac and
passes its 62 tests, all without Rust.

### How to do one step

1. Take the box the maintainer named. Do only that one.
2. Open every file the step names. Read it before you write.
3. Write the Blood code, then its tests. Copy the inputs of the Rust tests.
4. Run the checks below. All must pass.
5. Tick the box (`[x]`), add one line at the end of `docs/current.md`, commit. Never push.
6. Three failed tries: write under the box what went wrong, leave it open, stop and tell the person.

### The checks

One after the other, from the repository's root:

```sh
export PATH="$HOME/.blood/bin:$PATH"
(cd blood && blood --version)      # 0.0.28; outside blood/ it may name an older one
(cd blood/edm-core && blood check | tail -n 1; blood test -k edm.core | tail -n 1)
(cd blood/edm-net && blood check | tail -n 1; blood test -k edm.net | tail -n 1)
(cd blood/edm-ui && blood check | tail -n 1; blood test -k edm.ui | tail -n 1)
(cd blood && blood lint 2>&1 | grep -oE '(advice|warning) lint\[[a-z_]+\]' | sort | uniq -c)
python3 -I scripts/gaps-check.py
```

Good is `ok: check`, and `failed=0` **and** `refused=0` on every test line. On 2026-12-31 the three
lines said `passed=465`, `passed=16` and `passed=181`: your numbers may be higher, never lower.

`lint` is not clean today. It printed 26 advices and 4 warnings on 2026-12-31. Compare with your
**before**: no count may go up. Do not repair old ones inside another card.

`scripts/check-blood.sh` fails today too: `main.blood`, `sheets.blood` and `engine_places.blood` are over
750 lines. Put new code in a new file where you can; no other file may join that list.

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
| DOORS | `blood/edm-ui/edm/ui/doors.blood`, made in step 1.1: all the doors, each only a line or two |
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
- [ ] **5.7 The internet.** The maintainer said yes to `https://` on 2026-12-31: do card G2. Passwords, cookies and
  proxies still need a yes of their own (Q8).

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

## Step-by-step guide: how to do the migration

**Older text, kept for its details.** The work now is "START HERE: the Blood architecture".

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
  `~/.blood/toolchains/v0.0.28/share/skill/references/`.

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

**How to pick.** The maintainer names the box. One box is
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
| BRIDGE | Old: `crates/edm-window-abi/src/lib.rs`. Read it only. Write in DOORS and ENGINE |
| BRIDGE TEST | Old: `crates/edm-window-abi/tests/bridge.rs`. Write in `doors_tests.blood` |
| GPUI | `crates/edm-gpui/src/`: the old Rust window. Read only; what it does is written again in Blood |

How a click reaches the engine:

```text
draw: v.on_click(Msg.X)  ->  on: s.pending.push(PendingOrder....)  ->  loop in main: Lib....  ->  DOORS  ->  ENGINE
```

`on` cannot call a door; it only pushes a `PendingOrder`. Text crosses as lines of
`name<TAB>value`. Do not write a rule twice: look in
`blood/edm-core` and the ENGINE files first.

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
| 8 | `engine_settings.blood`, `settings_lines` (or the list `GENERAL`, for a plain switch of General) | write the line, with Rust's default |
| 9 | `engine_settings.blood`, `with_lines` | save it under the name and in the type Rust's settings have: a number is not a text |
| 10 | UI TEST and `engine_settings_tests.blood` | flip it; the text has the new value; saved and read back it is the same |

The name must be the same, letter for letter, in steps 5, 6, 8 and 9. For a text or number field,
copy `address` in MAIN (`v.field`) for the box, and the fields in PROPS for editing and saving.

**Checks for Part 5**: use "The checks" in START HERE. The block below is the old way, with Rust; do not
run it. It ran from the repository's root. Never run two `blood` commands at once:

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
  - Found on 2026-12-31: items 2 and 3 are drawn, but item 3 is saved in a form the released app does
    not read. Card B1 at the top of this file repairs it.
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
- [ ] **40. The shell's pure rules.** Two rows are partly there already. One row a commit, recipe C. The files
  were found by a text search for files, clock, network and locks; **read each function first**, and
  leave out what does use them.

  | Rust file | Functions to look at first |
  | --- | --- |
  | `edm-desktop-base/src/view/columns.rs` | `next_sort`, `keep_sort`, `kept_sort`, `compare`, `group_of` |
  | `edm-desktop-base/src/view/selection.rs` | `stepped` |
  | `edm-desktop-base/src/view/find.rs` | `next_match`, `step` |
  | `edm-desktop-base/src/view/progress.rs` | `percent_of` |
  | `edm-desktop-base/src/view/format/form.rs` | `span_in`, `when_in` |
  | `edm-desktop-base/src/view/format/reasons.rs` | all four are in `view/reasons.blood`; compare the texts and tests, then write `done` |
  | `edm-desktop-base/src/view/statistics.rs` | `size_of`, `largest_first`, `kind_name`, `day_words` |
  | `edm-desktop-base/src/view/file_info.rs` | `kind_key`, `delete_after_times`, `clash`, `name_hint`, `clock` |
  | `edm-desktop-base/src/view/held.rs` | `opens_after`, `held_because`; an `opens_next` is in `edm-ui/edm/ui/engine_limits.blood`, compare it |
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

Use the one at the end of "START HERE: the Blood architecture".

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
says when that is so. The rule for deleting whole crates is card O1, and it wins over this list.

`[ ]`: the Rust module is still there.
Only the rules named can go; the rest of each file (files, clock, network) stays in Rust.
Deletion rule: a Rust module is deleted only after (a) its Blood pure logic passes
`blood test`/`check`/`lint`, (b) its FFI exports are added to `abi.blood` and a
header is generated, (c) every Rust call site is switched to the FFI call, and
(d) `cargo test -p edm-core` and `cargo test -p edm-shell` still pass. Revert if
any step fails.

Order (simplest pure modules first):
1. [x] `webdav` (`is_webdav`, `as_web`) — done in blood/edm-core/net/webdav.blood
2. [x] `motw` (`zone_text`, `quarantine_text`) — done in blood/edm-core/files/motw.blood. `mark` stays in Rust.
3. [x] `metalink` (`is_metalink`, `local_name`, `rank_from`, `usable`, `hash_from`, `strongest`) — done in blood/edm-core/files/metalink.blood
4. [x] `saved` (`is_object`, `format_of`) — done in blood/edm-core/queue/saved.blood. `format_of` differs from Rust (section 6).
5. [x] `family` (`same_family`, `same_path`) — done in blood/edm-core/files/family.blood
6. [x] `paths` (`journal`, `secrets`, `quota`, `recheck_at`, `unreadable`) — done in blood/edm-core/files/paths.blood
7. [x] `sound_language` (`normalize`, `wanted`, `speaks`) — done in blood/edm-core/stream/sound_language.blood
8. [x] `disguise` (`program_in`, `disguised`) — done in blood/edm-core/files/disguise.blood
9. [x] `checksum` rules (`Algorithm`, `parse`, `listed_for`, `header_digest`, `from_headers`).
10. [x] `naming` (`is_meaningless`, `title_name`, `choose`, `last_path_segment`) — done in blood/edm-core/files/naming.blood
11. [x] `probe` (`mime_essence`, `reserved_on_windows`, `last_path_segment`) — done in blood/edm-core/net/probe.blood. `sanitize`/`decode` stay in Rust.
12. [x] `category` (`classify`, `by_name`, `Custom`, `one_folder`, `portable_folder`, `host_of`) — done in blood/edm-core/files/category.blood
13. [x] `retry` (`backoff`, `MAX_ATTEMPTS`, `RETRY_AFTER_MOST_MS`) — done in blood/edm-core/transfer/retry.blood
14. [x] `schedule` (`Schedule`, `is_time`, `minutes`, `open_at`, `open_now`, ...) — done in blood/edm-core/queue/schedule.blood
15. [x] `quota` (`Allowance`, `Meter`, `STALE_AHEAD_MS`) — done in blood/edm-core/queue/quota.blood
16. [x] `progress` (`Progress`, `Meter`, `WEIGHT`, `fraction`) — done in blood/edm-core/transfer/progress.blood
17. [x] `plan` (`Segment`, `slices_for`, `plan`, `ranges`, `pieces`) — done in blood/edm-core/transfer/plan.blood
18. [x] `state` (`State`, transitions) — done in blood/edm-core/queue/state.blood (model in queue/state_tests.blood)
19. [x] `seam` (`Join`, `Resume`, `Answer`, `Look`, `check_span`, ...) — done in blood/edm-core/transfer/seam.blood.
20. [x] `ledger` (`WIDTH`, `encode`, `decode`, `put`, `read_ledger`, ...) — done in blood/edm-core/transfer/ledger.blood.

Waiting on Phase 3 (the TLS and proxy decision, static globals):
- queue runner, scheduler runtime, FTP/Torrent/Video engines, net, media, JS.


#Migration to latest (example 0.0.28)
export BLOOD_TOOLCHAIN=local
blood pkg update
blood rewrite --to 0.0.28 --from 0.0.25
blood rewrite --to 0.0.28 --from 0.0.25 --apply
