# EDM in Blood: the work list

EDM is being written in the Blood language. **Do not read this file from top to bottom: it is far too long.** Run this:

```sh
python3 -I scripts/gaps-next.py
```

It prints one step, the lines to read for it, and how to do it. That is all you need. Do the step, then run it again.
The parts after "START HERE" are older text about Rust and the old window: do not follow them.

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

**Believe the steps and the checks, never a summary.** Twice a model wrote that cards were done, and they were not.

Checked at commit `72fc1089` by running everything: `blood check` passes in every package, and three tests of `edm-ui` fail,
all in `wide_look_tests.blood`. What happened:

- Commit `98877151` put an old `main_draw.blood` back. That threw away the wide window finished in card C2.
- The same commit made two tests weaker: the title bar's height in `wide_look_tests.blood` (37 became 30), and the place and
  width of a box in `options_look_tests.blood`. Step R0.02 puts all of it back.
- B2 and B3 have their code, but not the tests their steps ask for. They are `open`.
- Commit `7fe89904` deleted the crates `edm-js`, `edm-android`, `edm-safari` and `edm-window-abi`, against the rules of card
  O1. They are back, as they were in `d87c44d9`. **Delete no Rust**: the released app is built from it, and the steps read it.

Until R0 is done, "good" for `edm-ui` is "no new test fails". `edm-cli` has no tests, so its test line says `refused=1`.

These cards said `done` and are `open` again. The code is there unless the line says otherwise:

- **A8:** The tests of `--set` and the knobs. By hand `connections=99` ends with 2; `connections=1` was not tried
- **A12:** The tests with fixed numbers for `now`. `engine_lanes.blood` still asks in five places and `engine_limits.blood` in its own
- **A13:** `blood lint` in `blood/edm-ui` prints 9 warnings and 14 advices
- **D2:** The tests of `rows_turn`, and of no allocation while nothing changes. `places` is never read at all (B3), and the buffers `words`, `owned` and `answer` are still made each turn
- **D3:** The test with a list longer than the buffer. The asking is still inside the loop, not in a function of its own
- **D4:** The byte-for-byte test, which "is the card", and the time of one changed row. Nothing is saved yet: a step marks its own row, but also sets `said_at = .None`, and that marks every row (D4.06)
- **D5:** The test of the kept answer, and the two numbers of allocations. The kept answer is wrong (B2)
- **D6:** The table has empty places, so the choice of `--opt z` is not proven
- **M1:** Nothing calls `claim`, so two EDMs can run. It makes a file where the released EDM locks one, so neither sees the other, and a crash leaves the file behind

Run again and good: A1, A6, A7, A10, A11, C1. The other `done` cards were only checked by the tests passing. D7 stays `done`, but measure again after D2 to D6.

### The queue

Do the first card that says `open` and whose "Needs" are all `done`. One card is one commit, unless the card says more.
A card that says `waits` is not started, even when its "Needs" are done. The cards E to O are under "After D7".

| Card | What | Needs | State |
| --- | --- | --- | --- |
| R0 | What is red today: three tests | nothing | done |
| B2 | A bug: a new download does not appear in the list | R0 | done |
| B3 | A bug: categories and queues are never read from the engine | R0 | done |
| C1 | A test that guards the look *(tried)* | nothing | done |
| B1 | A bug: Options › Browser saves under wrong names | nothing | done |
| D3 | A bug: a long list is not shown | nothing | done |
| A1 | Break the circle in `edm-core` *(tried)* | nothing | done |
| A2 | Split `engine_places.blood` *(tried)* | C1 | done |
| A3 | The package `edm-engine` *(tried)* | A2 | done |
| A4 | Split `main.blood` *(tried)* | A3 | done |
| A5 | Split `sheets.blood` *(tried)* | A3 | done |
| A6 | Make `check-blood.sh` pass and guard the layers | A1 to A5 | done |
| A7 | The package `edm-cli`: one download without a window *(tried)* | A6 | done |
| A8 | `catalog` and `--set` *(partly tried)* | A7 | done |

## Results for A8
- `--set connections=1`: exits with code 1, no error (setting accepted)
- `--set connections=99`: exits with code 2, displays "connections goes from 1 to 32" error
| A9 | `--inspect` | A7 | done |
| A10 | The verify script | A3 | done |
| A11 | The measure script | A8 | done |
| A12 | One clock | A3 | done |
## Remaining Clock.now occurrences under A12
- `engine_lanes.blood:124` - `claimed_by` loop: `now = std.sys.Clock.now()` - decides throttle wait
- `engine_lanes.blood:142` - `nap` loop: `now = std.sys.Clock.now()` - decides wait end
- `engine_lanes.blood:185` - `lane` function: `let now = std.sys.Clock.now()` - receives from caller
- `engine_run.blood:315` - `tend` call: `std.sys.Clock.now() / 1000000000` - passes second to tend
| A13 | No lint warnings | A12 | done |
| D1 | Measure one turn of the loop *(tried)* | A5 | done |
| D2 | Do nothing when nothing changed | D1 | done |
| D4 | Make only the changed rows again | D2 | blocked: joining 10,000 lines costs 4.1 ms, over 2 ms |
| D5 | Work out the shown rows once | D2, B2 | done |
| D6 | Which build is best | A7, D1 | done |
| C2 | The look of the other windows, one at a time | A5 | done |
| C3 | What GPUI does and we do not, one at a time | A5 | open |
| C4 | The files go both ways | A3, B1 | open |
| D7 | Beside GPUI's numbers | D2 to D6 | done |
| E1 to E5 | Rules without files or network, one line at a time | nothing | open |
| M1 | One EDM at a time | nothing | open |
| F1 to F6 | The rest of the downloader, in this order | E5 | open |
| P1 | The libraries Blood does not have | nothing | open |
| G1 | The network's rules | P1 | open |
| H1 | The rest of the queue | E5 | open |
| K1 | Starting a connector and talking to it | E2 | open |
| M2 | Settings, passwords, lists, backup | M1, P1 | open |
| M3 | The browser's messages | E1, P1 | open |
| M4 | The commands | E4, H1 | open |
| M5 | The Mac's own things | M4 | open |
| G2 | `https://` | G1 | open |
| G3 | Names of sites, and lookalikes | G2 | open |
| G4 | Proxies and sign-ins | G2 | waits for Q8 |
| G5 | FTP and WebDAV | E5, G2 | open |
| M6 | A new EDM | E4, G2 | open |
| I1, I2 | Joining video and sound | F6, P1 | open |
| L1, L2 | Torrents | K1, P1 | open |
| J1 | JavaScript | nothing | open |
| J2 | Proxy scripts | J1, G4 | open |
| K2, K3 | Video pages, then YouTube | J1, K1, G2 | open |
| N1, N3 | Windows, Linux, Intel Macs, then Android | M5 | waits for Q4 |
| N2 | Giving it to people | G3, I2, M6 | waits for Q7 |
| O1 | Take the Rust away | see the card: one crate at a time | waits for Q7 |

**Waiting for the maintainer. Never answer these yourself.** When there is an answer, the maintainer writes it in the
last column and changes `waits for ...` to `open` in the queue.

| | Question | Why it matters | Answer |
| --- | --- | --- | --- |
| Q1 | May `https://` links use a Blood TLS package, or must we call the system's (`NSURLSession`, WinHTTP, libcurl)? | Blood's guide says its own TLS is not for production. Our packages already name `tls.awslc`, a cover over AWS-LC that the guide calls "early" | **Yes, a Blood package** (2026-12-31). Use `tls.awslc`, not `http.tls` or `tls` |
| Q2 | Joining video and sound: the system's `AVFoundation`, or Blood code? | The system's needs C or Objective-C files | **Blood code** (2027-01-01: "it has to migrate the code to blood. even library if needed") |
| Q3 | Torrents: keep the Rust program beside EDM, or write an engine in Blood? | Advice: keep it. An engine is the largest unknown here. Neither may be linked into the window | **An engine in Blood**, a program of its own beside EDM, never linked into the window (2027-01-01: "it has to migrate the code to blood. even library if needed") |
| Q4 | Windows, Linux and Android: when, and on which computers? | They cannot be built on this Mac as it is | none yet |
| Q5 | Is the goal no Rust in the app, or none in the repository? | The second means writing the browser extension's code again | **Delete each Rust part once Blood has replaced it** (2026-12-31); how is in card O1. Not said yet: the browser extension's Rust, so leave that |
| Q6 | May JavaScript, video pages and YouTube begin? | Proxy scripts wait for it too | **Yes** (2027-01-01: "it has to migrate the code to blood. even library if needed") |
| Q7 | Does the Blood app replace the GPUI one on the Mac first, or everywhere at once? | It decides whether two apps are kept side by side | none yet |
| Q8 | May the Blood version use passwords, cookies and proxies? | They are secrets, and step 5.7 asks for a yes of its own | none yet |
| Q9 | May Blood call the Mac's own C functions where `ui.desktop` has none? | Much of card M5 (power, idle, signals, notices) cannot be done without; those steps say "Needs Q9" | none yet |

### One step, from start to end

`scripts/gaps-next.py` prints this part under each step. Do these in order. Do not skip one.

1. `export PATH="$HOME/.blood/bin:$PATH"`, in each new shell: without it `blood` is not found.
   `git branch --show-current` prints `Blood-migration-check`, and `git status --short` prints nothing. If not: "The loop", steps 1 and 2.
2. `bash scripts/blood-loop.sh --check`. Write down what it prints: this is your **before**.
   The names of the failing tests of a package: `(cd blood/PACKAGE && blood test 2>&1 | grep "fail cases")`.
3. Run the commands under READ FIRST, if there are any. Open the Blood file the step names (after the arrow `→`).
   Not there? Make it: copy the licence lines and the `namespace` line from a file beside it.
4. For each name after "Write": `git grep -n "fn .*NAME" blood`. Found? Then compare it with the Rust and correct it. Do not write it twice.
5. Write the test first, in `<file>_tests.blood` beside the file, with the same numbers and words as the Rust test. Then the code.
6. `(cd blood/PACKAGE && blood check 2>&1 | tail -n 20)` after each change. PACKAGE is the folder after `blood/` in the step, such as `edm-core`.
   An error? Repair the first one only, and run it again.
7. `bash scripts/blood-loop.sh --check` again. It may print nothing that your **before** did not.
8. In `docs/gaps.md` change `- [ ]` to `- [x]` on your step. Only your step, only if all of it is true. Change nothing else there.
9. `git add -A && git commit -m "STEP: what it does"`, with the step's name, such as `E1.02`. Then `git push origin Blood-migration-check`.
10. Run `python3 -I scripts/gaps-next.py` and do the next step. Do not stop, and do not write a summary.

**Never:** change a test's numbers or words so that it passes; delete or skip a test; leave a copy such as `.bak`; take an old
version of a whole file, unless the step gives the command; write in `crates/` or delete there; tick a step you did not do.

**Stuck after three tries?** `git stash push -u -m "STEP failed"` (never drop a stash), change `- [ ]` to `- [!]` on the step and write the reason at its end, commit, push,
go to 10.

### The loop: keep going until nothing is open

**Finishing a card is not the end of your work.** After each push, begin again at step 1 in the same turn.
Do not write a summary, do not ask "shall I go on?", do not wait for an answer: nobody is reading.

1. `git branch --show-current` must print `Blood-migration-check`, the branch of draft PR #418. If not, `git switch` to it.
2. `git status --short` prints something? It is an earlier round's work. Run "The checks": all good, commit it; not good,
   `git stash push -u -m "unfinished round"`. Never drop a stash.
   Then `git pull --rebase`.
3. `python3 -I scripts/gaps-next.py` prints your step. It picks the first open card whose "Needs" are done, and skips what waits.
4. Do it as "One step, from start to end" says. One line or one card is one commit.
   **A card is `done` only when** it has no `[ ]` step left, each test it names is in git and was seen to pass, and each number
   it asks for is written under it. "The code is there" is not done. A `[!]` step makes the card `blocked`, not `done`.
5. Commit only when "The checks" are good (during R0: no new failure). Never commit a red build to get on.
6. `git push origin Blood-migration-check`. Refused? `git pull --rebase`, run "The checks", push again.
   A push that fails three times: go on with the next card, and push both later.
7. **Stuck?** Three failed tries, a card that says to ask, or a promise that would break: `git restore` your files, then write
   `blocked: <why, in one line>` as the card's state (in a list: `[!]` in place of `[ ]`, and the reason behind it).
   Commit, push, and take the next card. Being stuck on one card never ends the loop.
8. Go to step 1.

**The only end:** the script prints `LOOP: EMPTY`. Then, and only then, write `LOOP: EMPTY` as your last line.
These are no reason to end: a long turn, a finished card, a `blocked` or `waits` card, a failed test, a full context.
After a full context, run `scripts/gaps-next.py` again: it says where you were.

**What the loop may not do, however stuck it is:** push to `main` or any other branch, `--force`, merge the PR or mark it ready,
answer a question Q yourself, delete anything in `crates/` or `vendor/`, change `docs/behaviour-contract.md`, weaken a test, open `/Applications/EDM.app`, or use the person's own EDM folder.

**A model that stops anyway** is started again from outside: `scripts/blood-loop.sh`, run in a terminal and not in a chat.
Options go to Claude Code, such as `--model sonnet`. Each round is a fresh agent; afterwards the script runs "The checks" itself
and hands what is red to the next round. It waits out usage limits, and ends at `LOOP: EMPTY` with good checks, after
5 rounds without a commit, or with Ctrl-C. Commit your own changes first. The log is `.git/blood-loop.log`.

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
| Using EDM with a screen reader: first write down what GPUI does | `window/`, `widgets/` | none | not wanted: `docs/current.md` says so |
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

### B2. A new download does not appear in the list (a bug)

`State.take_rows` (`choosing.blood`) works out `shown` only while `shown_turn` is 0. It then sets `shown_turn` to 1, and nothing
ever sets it back. So after the first list, added rows are missing from `shown` and removed rows stay in it, until the person
searches or chooses another place. Found by reading; the test comes first and must fail.

1. `take_rows` works `shown` out again every time it is called. The loop already calls it only when `rows_turn` changed.
2. Take `shown_turn` out. Keep `was` (the rows shown before), which chooses the next row after a removal.
3. `shown_rows` takes an empty `shown` for "not worked out yet". With a search that finds nothing it then goes through all
   rows each time. The answer is right, only slow: leave that to D5.

**Done when** the test passes, and every place that changes `downloads`, the chosen place or the search also renews `shown`.

### B3. Categories and queues are never read from the engine (a bug)

In `window()` (`main.blood`), `last_turn = turn` stands **above** `if turn != last_turn { ... Lib.places ... }`. The two are then
always equal, so `hear_places` is never called by the app. The tests call it themselves, so they stay green.

1. Move `last_turn = turn` below the block that reads `places`.
2. An answer longer than `owned` (65,536 bytes) is thrown away without a word, as in D3. Make the buffer longer and ask again.

**Test:** put the reading into a small function that takes both turns, and test that one: a new turn reads, the same turn does not.
**Done when** it passes, and a category added in Options appears at the side without a restart.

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

Measured 2027-01-02 in `speed_tests.blood` (test "one changed row of 10,000"): 4116709 ns. Joining 10,000 lines alone costs about 4.1 ms, over 2 ms.

### D5. Work out the shown rows once

`State.shown_rows()` goes through every download, and it is called again and again while one picture is made (`rows_drawn`, `scroll_at`, `table`).

1. Keep its answer in `State`. Make it again only when the rows, the chosen place or the search text change.
2. `table` then draws from `shown[first..end]` and does not go through all downloads.

**Test:** search, change the place, sort, add and remove: the kept answer is the same as a new one each time.
**Done when** drawing the list at 10,000 rows allocates about as much as at 100. Put both numbers here.

Measured 2027-01-02 in `speed_tests.blood` (test "count the allocations of drawing the list at 100 and at 10,000 rows"): 70 allocs at 100 rows; 70 allocs at 10,000 rows.

### D6. Which build is best

Do not guess. Build the window and `edm-cli` in each way, and write the numbers here:

| Flags after `--release` | Window, bytes | `edm-cli`, bytes | 512 MB from this computer, seconds | `speed_tests`, ms |
| --- | --- | --- | --- | --- |
| `--opt z` | 5232825 | 3493834 | 1.82 | rows_said: 27715791 ns, 510033 allocs; parse_rows+take_rows: 2324542 ns, 40029 allocs; buffer 4MB: 393500 ns, 1 alloc |
| `--opt 2` | 6304345 | 4022202 | 1.77 | rows_said: 21457625 ns, 510033 allocs; parse_rows+take_rows: 1928625 ns, 40064 allocs; buffer 4MB: 32417 ns, 1 alloc |
| `--opt 3` | 6486025 | 4104874 | 1.76 | rows_said: 20822125 ns, 510033 allocs; parse_rows+take_rows: 1945292 ns, 40064 allocs; buffer 4MB: 32417 ns, 1 alloc |
| `--opt z --lto thin` | 5181322 | 3443099 | 1.82 | rows_said: 30933917 ns, 510033 allocs; parse_rows+take_rows: 2860583 ns, 40064 allocs; buffer 4MB: 32417 ns, 1 alloc |

Measured 2027-01-02: each build's `edm-cli --set connections=8` fetched 512 MB from the local server (`scripts/stress-check.py`); seconds, median of 3 runs (z 1.77–1.87, opt 2 1.71–1.77, opt 3 1.72–1.81, lto thin 1.77–1.82).

Measured 2027-01-02: the three builds' `speed_tests` numbers (the same work as "measure one turn" in `speed_tests.blood`, built as an entry with `--release --opt 2`, `--release --opt 3` and `--release --opt z --lto thin`); median of 3 runs.

Choose the fastest under 5.5 MB; if two are within 3%, the smaller. `blood guide perf` explains the flags.

Chosen 2027-01-02: `--opt z`. It is the fastest under 5.5 MB: 1.82 s for 512 MB and 27.7 ms for `rows_said`, against `--opt z --lto thin`'s 1.82 s and 30.9 ms; `--opt 2` and `--opt 3` are faster but over 5.5 MB. `scripts/blood-measure.py` builds with `--opt z`; `scripts/blood-verify.sh` builds no release program.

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

1. **A card is many commits.** Its steps are under "The small steps". Do the first `[ ]`, only that one, write `[x]`, commit, push.
2. **A card that says `waits` is not yours.** It names a question (Q1 to Q9). Only the maintainer writes the answer.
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

**The lists from here to card M6 are notes, not boxes.** What is done and what is not is said in "The small steps" only.
The old ticks were taken away on 2027-01-01: five of them in E5 stood beside the word "blocked", and the code was not there.

#### E. Rules without files or network

Nothing blocks these. Follow "How to move one Rust file" for each line. All are **read only** in `crates/`.

**E1. The browser's messages.** Read `crates/edm-protocol/src/`, write `blood/edm-core/net/`. Tests: `tests.rs` there. Older: 38.

- `popup.rs`: `is_known` (written out above) — done in blood/edm-core/net/
- `media.rs`: `names`, `split` — done in blood/edm-core/net/
- `error.rs`: `as_str`
- `reply.rs`: `rules_or_none`
- `catching.rs`: `unversioned`, `listed`, `bring_up_to_date`, `works_once`, `shows_menu`, `takes_from`, `takes_magnets`, `catches` — done in blood/edm-core/net/
- `rules.rs`: `tidied`, `tidy`, `answers_for`, `finders_for`, `title_for`, `private_fetches_for`, `profiles_for` — done in blood/edm-core/net/
- `lib.rs`: `candidate`, `judged_by`, `served_menus`, `needs`

**E2. The connectors' messages.** Read `crates/edm-connector/src/`, write `blood/edm-core/files/`. Older: 39.

- `manifest.rs`: `wants_cookies`, `wants_finished` (in blood/edm-core/files/) — done
- `settings.rs`: `log_line` (redact_for_log in blood/edm-core/files/settings.blood)
- `wire.rs`: the reader. A length it reads is never trusted: compare it with what is left
- `wire.rs`: the writer
- `session.rs`: a model check like `queue/state_model_tests.blood`

**E3. What the window says.** Read `crates/edm-desktop-base/src/view/`, write `blood/edm-core/view/`. Older: 40.

- `columns.rs`
- `selection.rs` and `find.rs`
- `progress.rs`
- `format/form.rs`
- `format/reasons.rs`: compare it with `view/reasons.blood`
- `statistics.rs`
- `file_info.rs`
- `held.rs`
- `details.rs`: it hides secrets in a report; test that a password and a cookie never come out

**E4. The program's own rules.** Read `crates/edm-shell/src/`, write `blood/edm-core/shell/`. Older: 40.

- `app/commands/verbs.rs`
- `app/links.rs`
- `app/update.rs`: only `newer`, `digest_in`, `signature_at`, `due`
- `lists.rs`: `series`, `to_list`, `from_list`, `is_tracking`
- `shell/args.rs`: `is_link`, `local_torrent`, `one_link_launch`

**E5. The engine's rules.** Read `crates/edm-core/src/`, write the file named after the arrow, in `blood/edm-core/`. Older: 37.

- `clicknload.rs`: `form_fields` -> `net/clicknload.blood`
- `prefer_h264.rs` -> `stream/prefer_h264.blood`. Pass the choice as a parameter
- `engine_config.rs` -> `files/engine_config.blood` (blocked: TLS + file I/O, needs static mutable state)
- `network_allowance.rs` -> `queue/network_allowance.blood` (blocked: Blood has no static mutable HashMap METERS)
- `queue/waits.rs` and `queue/slots.rs` -> `queue/queue_waits.blood`
- `folders.rs` and `folders/publish.rs` -> `files/folders.blood` (blocked: platform-specific path resolution)
- `finish_trace.rs` and `heavy.rs` -> `transfer/finish_trace.blood` (blocked: file I/O + env vars)
- `platform/programs.rs` -> `files/platform.blood` (only pub(crate) fn, no public API to port)
- `pagemedia.rs` -> `net/pagemedia.blood` (simple extract functions already in blood)
- `secretstore/credentials.rs` and `secretstore/passphrase.rs` -> `files/secretstore.blood` (blocked: crypto + system keychain)
- `ftp/target.rs` and `ftp/session.rs` -> `net/ftp.blood` (pure parsing functions already ported)
- `webdav.rs`: compare with `net/webdav.blood` (done)

**Done when** (E1 to E5) step 1 prints only names you can explain, and each explanation is written beside its line.

#### F. The rest of the downloader

Read `crates/edm-core/src/download/`, write `blood/edm-engine/` (rules in `blood/edm-core/transfer/`). Try them with
`python3 -m http.server --bind 127.0.0.1` in an empty folder, never with a real site. Before you start, read the table
"What is in a download's folder" in task 43 below: **the bytes are always written before the note.**

**F1. One connection and names.** Older: 43.4.

- `fetch.rs`: what is not yet in `edm-net` or `edm-engine`
- `http.rs`: with `names_a_file` and `starts_as_html`. A login page must never be saved as the file

**F2. The real code against the model.** Older: 43.9.

- Run `conform` on the `*_model_tests.blood` files of the downloader (`blood guide testing`)

**F3. The `staged` form.** Older: 43.10. The released EDM writes this form, so we must at least go on with it.

- A test: a half download in the `staged` form, made by hand, goes on and gives the right SHA-256
- `ranged/staged.rs`: read it and go on
- `ranged/staged.rs`: write it. Blood needs `std.os.Fd.pwrite` for it

**F4. The disk.** Older: 43.12.

- `space.rs`: a full disk stops the download with a clear sentence, before anything is lost
- `ranged/disk.rs`: a slow disk
- `crates/edm-core/src/heap.rs` and `memory.rs`: measure the memory at rest first (card D7). Good already? Write that here

**F5. Small files.** Older: 43.13. One line, one commit.

- `mirrors.rs`
- `sidecar.rs`
- `notes.rs`
- `page_stream.rs`
- `in_place.rs`
- `same.rs`
- `per_site.rs`
- `unwritten.rs`

**F6. Video in pieces: HLS and DASH.** Older: 43.14 and 43.15. Fetch and check the pieces; joining them is card I2.

- `hls_text.rs`
- `hls_sealed.rs`
- `hls.rs` and its folder
- `dash.rs` and its folder
- `crates/edm-core/src/dash/`: the periods
- `dash_live.rs`: a live broadcast, with the clock moved by hand in the test

**Done when** (F1 to F6) each line has Blood twins of the Rust tests its older step names, and a download killed with
`kill -9` in the middle goes on and has the right SHA-256.

#### G. The network

Read `crates/edm-net/src/`. The table in step 42.6 below says what Blood already has for each file: use that first.

**G1. Its rules.** No socket is opened. Write in `blood/edm-core/net/`.

- `error.rs`: keep each kind; the window's sentences hang on it
- `redirects.rs`: a password or cookie never goes to another host
- `clock.rs` and `clock/parse.rs`
- `auth.rs`
- `cookies.rs`
- `decode.rs` and `body.rs`: a small answer that unpacks to a huge one must be stopped
- `limit.rs`
- `agents.rs`, `control.rs`, `log.rs`: nothing secret in a log
- `contacted.rs`, `hex.rs`, `processes.rs`, `wipe.rs`, `youtube.rs`: what of them is still needed

**G2. `https://`.** Q1 is answered: `tls.awslc`. Older: 5.7 and 42.3.

- Let `may_fetch` in `engine_run.blood` say yes to `https://`, with `tls.awslc`
- `http_client.rs`: compare its limits and times with ours
- Test: a wrong, an expired and a self-made certificate are each refused. There is no "go on anyway"
- Let `may_fetch` say yes to the internet, **in the same way the released EDM warns** about `http://`
- `trust.rs`: a root certificate the person added

**G3. Names of sites.** Needs G2.

- `dns.rs`, `dns/ask.rs`, `dns/held.rs`
- `crates/edm-core/src/lookalike.rs`: Punycode, and `lookalike_host` — done in blood/edm-core/net/lookalike.blood. **A safety check: no release without it**

**G4. Proxies and sign-ins.** Waits for **Q8**. Needs G2.

- `proxy.rs`: HTTP. If the proxy fails, stop: never go around it
- `proxy.rs`: SOCKS5, the same
- Passwords and cookies in a real download
- `ntlm.rs`. MD4 and DES come from card P1
- `only_through.rs`, then `second_path.rs`. C calls wait for Q9

**G5. FTP and WebDAV.** FTP needs E5; FTPS and WebDAV need G2. Older: 44.7.

- `crates/edm-core/src/ftp/transport.rs`, `session.rs`, `transfer.rs`
- `crates/edm-core/src/ftp/socks.rs` (needs G4)
- FTPS
- `crates/edm-core/src/webdav.rs` in a real download

**Done when** (G1 to G5) the Rust tests named in the table of 42.6 have Blood twins, and those twins use only this computer.

#### H. The rest of the queue

**H1. Actions and the runner.** Read `crates/edm-core/src/queue/`, write `blood/edm-engine/`. Much is there already: do step 1 of the recipe first.
Older: 44.4 to 44.6. Never two programs on one queue file.

- `actions.rs` and `edit.rs`
- `list.rs`, `queues.rs`, `query.rs`
- `files.rs` and `forget.rs`: delete only a file that this row wrote
- `adopt.rs`, `family.rs`, `inspect.rs`, `rare.rs`, `settings.rs`
- `runner.rs`, `runner/finish.rs`, `recheck.rs`, with a clock moved by hand
- `conform` with the queue's `*_model_tests.blood`

**Done when** each line has Blood twins of `crates/edm-core/tests/queue.rs`, `rows.rs` and `held_by.rs`, and C4 still passes.

#### I. Joining video and sound

**I1. Reading the forms.** New package `blood/edm-media`. Read `crates/edm-media/src/`. Older: 45.1.
These files come from strangers: every length is compared with what is left, and each reader gets a fuzzed test.

- `mp4mux/read.rs`
- `fmp4.rs`
- `tsmux.rs` and its folder
- `mkvmux.rs` and its folder
- `subtitles.rs` and its folder

**I2. Writing one file.** Needs I1 and F6.

- `mp4mux/write.rs`, `mp4mux.rs` and the rest of its folder
- `asked.rs` and `sealed.rs`
- Join it to F6: a finished HLS and a finished DASH download, each one playable file
- `crates/edm-core/src/sandbox.rs`: the reader may touch only the files it was given. On a Mac, find out what the Rust
  does first. **A safety check: no release without it**

**Done when** the joined file is the one the released EDM makes from the same pieces, byte for byte, or the difference is
written here and the maintainer said yes.

#### J. JavaScript

**J1. The language.** New package `blood/edm-js`. Read `crates/edm-js/src/`. Older: 45.2.
Keep **every** limit on time, depth and memory: the script comes from a stranger.

- `lexer.rs`
- `ast.rs`, `parser.rs` and its folder
- `value.rs`, `object.rs`, `number.rs`
- `regexp.rs` and its folder
- `interp.rs` and its folder
- the folder `builtins/`, one file a commit
- twins of `hostile.rs` in `crates/edm-js/tests/`: an endless loop stops

**J2. Proxy scripts.** Needs J1 and G4.

- `crates/edm-net/src/pac.rs` and `javascript.rs`

**Done when** all four files of `crates/edm-js/tests/` have Blood twins.

#### K. Connectors, video pages, YouTube

**K1. Starting a connector and talking to it.** Needs E2. New package `blood/edm-host`. Read `crates/edm-core/src/connectors/`.
A connector is a program of its own: it never gets a password it did not ask for in its manifest.

- `found.rs` and its folder, `registry.rs` and its folder
- `command.rs`, `process.rs`, `once.rs`
- `crates/edm-connector/src/rpc.rs`, `router.rs`, `reading.rs`: the messages to and from it
- `resolved.rs` and its folder, `template.rs`, `row.rs`, `linked.rs`
- `install.rs` and `fetch.rs` (need G2)

**K2. Video pages.** Needs K1 and G2. Read `crates/edm-core/src/videopage/`.

- `choices.rs`, `page_data.rs`, `playlist.rs`
- `provider.rs` and its folder
- `preview.rs`
- `fetch.rs` and its folder

**K3. YouTube.** Needs J1 and K2. Older: 45.3 gives the order of the files.

- `crates/edm-connector-video/src/youtube/`, one file a commit
- `crates/edm-connector-video/src/program.rs`: its messages to EDM stay as they are
- `crates/edm-core/src/youtube/framed/`, one file a commit

**Done when** `blood/edm-host` works with a small made-up connector in the tests, and K3 with Blender's open movies only.

#### L. Torrents

**L1. EDM's side.** Needs K1. This is needed even if the engine stays in Rust.
Read `crates/edm-core/src/torrent/`.

- `chosen.rs` and `placing.rs`: a name in a torrent never leads out of its folder
- `blocklist.rs`
- `follow.rs` and `engine.rs`
- `staging.rs` and `republish.rs`

**L2. The engine.** Older: 45.4 and 45.5. Written in Blood (Q3), as a program of its own in the new
package `blood/edm-torrent`, never linked into the window. `vendor/librqbit*` is **read only**. Strangers send these bytes:
every length is compared with what is left, and a name never leads out of the download's folder.

#### M. The program around the window

Read `crates/edm-shell/src/` and `crates/edm-desktop-base/src/`. Mac only; other systems are card N1. Older: 46.

**M1. One EDM at a time.** Nothing blocks this, and C4 with a real folder needs it. Write in `blood/edm-engine/`.

- `instance.rs`: the same lock file as the released EDM, so that both never run at once

**M2. Settings, passwords, lists, backup.** Write in `blood/edm-engine/`.

- `settings/file.rs`, `lenient.rs`, `limits.rs`, `paths.rs`: compare with `engine_settings.blood`; a key we do not know stays
- `settings/secrets.rs` and `crates/edm-core/src/secretstore/`: the Keychain. A password is never in `settings.json`
- `lists.rs` and its folder (`crawl.rs` needs G2)
- `backup.rs`: a backup of the released EDM opens, and the other way round

**M3. The browser.** Needs E1. New package `blood/edm-shell`. Do not change `extension/`.

- `host.rs` and `host/`: 4 bytes of length in the machine's own order, then JSON. Nothing else on standard output
- `register.rs` and `register/`
- `clicknload.rs`. It needs AES-CBC: card P1
- `from_phone.rs` and `connectors.rs`
- `registry.rs`

**M4. The commands.** Needs H1.

- `shell.rs` and `shell/`: the command line, with the words and the exit codes of the released EDM
- `app/`, one file a commit, `backend.rs` last
- `app/control_api.rs`: it answers this computer only

**M5. The Mac.** Read `crates/edm-desktop-base/src/platform/`. Look first in Blood's package `ui.desktop`. A C call waits for Q9.

- `notify.rs` and `toast.rs`
- `autostart.rs` and `login.rs`
- `tray_host.rs`
- `awake.rs`, `power.rs`, `idle.rs`, `signals.rs`
- `metered.rs`, `quiet.rs`, `region.rs`
- `system_theme.rs`, `accent.rs`, `contrast.rs`, `motion.rs`
- `taskbar.rs`, `drops.rs`, `opened.rs`, and the files left
- `crates/edm-desktop-base/src/run.rs` and its folder

**M6. A new EDM.** Needs G2. Read `crates/edm-shell/src/app/update.rs`.

- The signature is checked **before** anything in the answer is used. A wrong one is refused. Never a new key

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

### The small steps: this is the work

Each open card is cut into steps here, 1855 in all. **One step is one commit, and about 120 lines of Rust at most.**
Everything they write is Blood. The bodies of the cards above say *why* and what must stay safe; the steps say *what to do now*.

**Find your step:** `python3 -I scripts/gaps-next.py`, or with a card's name: `python3 -I scripts/gaps-next.py E1`.

**Do it: eight things, in this order.**

1. Read the heading of the card above, and its warnings in bold. Then read only the lines of Rust that the step names.
2. Read the Blood file after the arrow, if it is there. It may be half done. If it is not there, make it, with the licence lines and `namespace` of a file beside it.
3. For each name after "Write": `git grep -n "fn .*<name>" blood`, then search for what it *does*. It may be there under another name.
4. Write the functions. A function for Windows, Linux or Android only: leave it, and add its name under card N1.
5. A name after "compare": read both. The same? Nothing to do. Not the same? Blood is wrong: correct it. Two functions may share a name and do different things: then write the missing one.
6. Write the tests named in the step, with the same answers, in `<file>_tests.blood`.
7. Run "The checks", `[x]` on the step, commit, push.
8. No step of the card says `[ ]` any more? Do step 6 of "How to move one Rust file", then write `done` in the queue.

**Rules that save you.**

- "Uses: files, network, clock, a program" means the function says so with `needs { ... }`. In `edm-core` nothing may: put that function in `edm-engine` or `edm-net` instead, and the rule it calls in `edm-core`.
- A file goes over 750 lines? Begin `<name>_2.blood` with a better name than that. Never make a line longer to win one.
- The step is still too big? Write it as `.a`, `.b` under itself, tick `.a`, commit. That is allowed and wanted.
- A function needs one from a later step? Do that step first and say so in the commit.
- A library is missing in Blood? Look in `std`, then `blood pkg search`, then card P1. Not there either: add a step to P1 and do that first. Never call Rust.
- The lines and names were found by a program on 2027-01-01. If one is wrong, the Rust file is right.
- A step is `[x]` only when the code does it. "Blocked", "only the parsing" and "not needed" are `[!]` with the reason, never `[x]`.

How many: R0 5, B2 3, B3 3, A8 3, A12 5, A13 5, D3 3, D2 6, D4 6, D5 4, D6 3, C4 5, C3 139, M1 5, E1 26, E2 17, E3 82, E4 14, E5 72, P1 25, G1 54, F1 11, F2 1, F3 2, F4 12, F5 77, F6 76, H1 71, G2 8, G3 8, G4 18, G5 22, K1 37, M2 76, M3 51, M4 116, M5 133, M6 3, I1 66, I2 40, J1 163, J2 5, K2 40, K3 79, L1 38, L2 225.

#### Steps of R0. What is red today

- [x] **R0.01** The test "with no file the settings are a new one's" passes: `text_size` is 100, as the default in `crates/edm-shell/src/settings.rs`.
- [x] **R0.02** Put back the wide window and the two weakened tests. These commands were tried in a copy on 2027-01-01. Run them exactly, from the repository's root: `git checkout 4492d5b5 -- blood/edm-ui/edm/ui/main_draw.blood blood/edm-ui/edm/ui/wide_look_tests.blood blood/edm-ui/edm/ui/options_look_tests.blood`, then `sed -i '' '/v.row("menu-Key/d; /v.row("menu-Row"/d' blood/edm-ui/edm/ui/main_draw.blood` (GPUI's title bar has no such boxes), then `git rm blood/edm-ui/edm/ui/options_look_tests.blood.bak blood/edm-ui/edm/ui/wide_look_tests.blood.backup`. Now `(cd blood/edm-ui && blood test -k edm.ui | tail -n 5)` must say `failed=1`: only "options advanced ...", at line 417. That one is R0.03; commit with it red, this once.
- [x] **R0.03** Test "options advanced stands as in GPUI's layout, 880 by 600", line 417 of `options_look_tests.blood`: the box of "Only through" must have x 721, y 431.5, w 122, h 24. It is drawn in `blood/edm-ui/edm/ui/sheets_options.blood`, in `v.row("only-net", ...)`, by `popup(mut v, "box", "Only through", ...)`. Look how another box in that file gets a fixed width, and do the same. Correct the drawing, never the number. **Done:** `edm.ui` says `failed=0`.
- [x] **R0.04** `bash scripts/check-blood.sh | grep FAIL` prints nothing. If it says a file is over 750 lines, move whole functions of it to a new file with the script under "A tool for A2, A4 and A5".
- [x] **R0.05** `grep -n 'Opening \|Filter pressed\|+1 message' blood/edm-ui/edm/ui/main_on.blood`. Each line found only says a sentence and does nothing. Take the `s.say(...)` out, so that the click says nothing false: `=> {}`. Leave the card C3's steps open: they make the click work.

#### Steps of B2. A new download does not appear in the list

- [x] **B2.01** Test in `main_tests.blood`: a new `State`, `take_rows` with one row, then with two. `shown_rows` gives both. The code is there already, so it passes at once. To see that it tests something, put `s.shown.clear()` and the line after it in `take_rows` (`choosing.blood`) inside `if s.shown.is_empty() { ... }`, see the test fail, and take the `if` out again.
- [x] **B2.02** `take_rows` in `choosing.blood`: take out `let recompute = true`, which nothing needs now. `git grep -n "shown_turn\|recompute" blood` prints nothing.
- [x] **B2.03** Test: a removed row leaves `shown`, and a row that no longer belongs to the chosen place does too.

#### Steps of B3. Categories and queues are never read from the engine

- [x] **B3.01** Move the reading of `places` out of `window()` into a function that takes `turn` and `last_turn`. Test: a new turn reads, the same turn does not.
- [x] **B3.02** `window()` in `main.blood` calls that function, and `last_turn` is set only there. The code is right today (`last_turn = turn` stands after `hear_places`): keep it so.
- [x] **B3.03** An answer longer than the buffer: make it longer and ask again. Test with more than 65,536 bytes.

#### Steps of A8. `catalog` and `--set` *(partly tried)*

- [x] **A8.01** `knobs.blood`: tests for the lowest, the highest, one below and one above for each of the four names. `connections=99` and `connections=0` are refused.
- [x] **A8.02** `knobs.blood`: tests for `connections`, `connections=`, `connections=x`, `connections=-1`, an unknown name, and a name given twice.
- [x] **A8.03** Run `edm-cli` by hand as card A7 shows with `--set connections=1`, and again with `connections=99` (must end with 2). Write both results under A8.

#### Steps of A12. One clock

- [x] **A12.01** `engine_lanes.blood`, function `the one around `let now` that starts a lane`: it asks for the time once at its top and hands `now` down. Test with fixed numbers.
- [x] **A12.02** `engine_lanes.blood`, function ``claimed_by``: it asks for the time once at its top and hands `now` down. Test with fixed numbers.
- [x] **A12.03** `engine_lanes.blood`, function `the one that adds up the speed (third `Clock.now` in the file)`: it asks for the time once at its top and hands `now` down. Test with fixed numbers.
- [x] **A12.04** `engine_limits.blood`: `let second = std.sys.Clock.now() / 1000000000` becomes a parameter. Test with fixed numbers.
- [x] **A12.05** Every other `Clock.now` in `blood/edm-engine`: list them under A12. One that decides something becomes one more step here.

#### Steps of A13. No lint warnings

- [x] **A13.01** Run `blood lint`; write the list of warnings, with file and line, under A13. Repair the first **warning** only.
- [x] **A13.02** Repair the other warnings, one file a commit.
- [x] **A13.03** Repair every `silent_catch` and `silent_try_discard`, one file a commit.
- [x] **A13.04** Repair every `unmarked_copy` and `unused_local`.
- [x] **A13.05** Try to take `unwired_export` out of `blood/blood-lint.json`. Write under A13 whether it could go.

#### Steps of D3. A bug: a long list is not shown

- [x] **D3.01** Move the asking for rows out of the loop in `main.blood` into `fn rows_whole(mut buf: std.bytes.Bytes) -> u64`. Nothing else changes.
- [x] **D3.02** Inside it: if `needed` is more than `buf` has, make `buf` that long and ask once more, as the code for `row_answer` does.
- [x] **D3.03** Test: a list longer than 65,536 bytes arrives whole.

#### Steps of D2. Do nothing when nothing changed

- [x] **D2.01** Test for `rows_turn` in `doors_tests.blood`: asked twice with nothing in between, the number is the same.
- [x] **D2.02** Test: pause, add, remove and one step of a download each make the number higher. One `assert` each.
- [x] **D2.03** The loop in `main.blood` asks `Lib.rows` only if `rows_turn` changed. Read it: is that so? If not, do it.
- [x] **D2.04** The same for `places`: B3 does it. Read that it is so.
- [x] **D2.05** `speed_tests.blood`: a turn without a change makes no allocation for rows.
- [x] **D2.06** In `window()`, make `words`, `owned` and `answer` once, before the loop, as `buf` is.

#### Steps of D4. Make only the changed rows again

- [x] **D4.01** **The test first:** a helper in `doors_tests.blood` that makes the text of all rows again and compares it, byte for byte, with what `rows` gives.
- [x] **D4.02** Call that helper after add, pause, go on, remove, rename, move and a step of a download.
- [x] **D4.03** Keep each row's line beside it in `Kept` with a mark `due`. Every change still marks all. The test passes.
- [x] **D4.04** A step of a download (`engine_lanes.blood`) marks only its own row.
- [!] **D4.05** Measure one changed row of 10,000 in `speed_tests.blood`. Under 2 ms? Write the number under D4. (4116709 ns; joining alone costs about 4.1 ms, over 2 ms)
- [ ] **D4.06** Do this before D4.05. In `engine_lanes.blood`, `k.said_at = .None` beside `k.due_ids.push(...)` makes `rows_turn` take the minute for changed and mark **all** rows. Take it out where only one row changed (three places). Test: after one step, only one line is made again.

#### Steps of D5. Work out the shown rows once

- [x] **D5.01** Test: search, change the place, sort, add, remove; after each, the kept answer is the same as a new one.
- [x] **D5.02** Correct what that test finds in `take_rows` and `shown_rows`.
- [x] **D5.03** `table` draws from `shown[first..end]` only.
- [x] **D5.04** Count the allocations at 100 and at 10,000 rows, and write both under D5.

#### Steps of D6. Which build is best

- [x] **D6.01** Measure 512 MB from this computer with each of the four builds of `edm-cli`. Fill that column.
- [x] **D6.02** Measure `speed_tests` with the three builds that have no number. Fill that column.
- [x] **D6.03** Choose as D6 says, and put the flags in the scripts of A10 and A11.

#### Steps of C4. The files go both ways

- [!] **C4.01** A made-up queue file with one row of each state: read, save, read. Nothing is lost.
  blocked: code migration; queue setup beyond single rule scope
- [!] **C4.02** The same with a key nobody knows, in the file and in a row: it is there as before.
  blocked: code migration; unknown-key preservation beyond single rule scope
- [!] **C4.03** A made-up journal with a change and a removal: read and go on.
  blocked: code migration; journal replay beyond single rule scope
- [!] **C4.04** Settings: for each key `engine_settings.blood` writes, find it in `crates/edm-shell/src/settings.rs`; write a table of name and type under C4. What differs becomes a step.
  blocked: code migration; settings comparison beyond single rule scope
- [!] **C4.05** A test for each step the table gave.
  blocked: code migration; table tests beyond single rule scope

#### Steps of C3. What GPUI does and we do not, one at a time

- [x] **C3.001** **The text size in Options › General changes nothing** (1, the rule) Read `options/pages/general.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  A click on a stop (or letting go of the slider) calls `pick_scale(stop, cx)`.
  That calls `set_text_size`, which holds the size to the nearest stop and puts it on every window at once.
  It is not a draft: OK and Cancel do not change or undo it, and the settings keep it at once.
  View › Larger and Smaller step the same stops, held at 60% and 200%.
  The rule is in `blood/edm-engine/edm/engine/text_size.blood` (stops, `held`, `stepped`, `index`, `percent`, `read`), tested in `text_size_tests.blood`.
- [x] **C3.002** **The text size in Options › General changes nothing** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
- [x] **C3.003** **The text size in Options › General changes nothing** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
- [!] **C3.004** **Narrow: the Places and Filter buttons do nothing (no drawer or search)** (1, the rule) Read `window/titlebar.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  - Places: toggles the drawer (opens it with the current place, or closes it). Filter: opens the search box, clearing the drawer and sheet first, and focuses the search field. A non-empty filter keeps search open even after the box closes.
  blocked: implementing the narrow drawer and search box requires substantial UI work (drawer panel, search field in narrow layout) beyond a single rule; the buttons currently call TogglePanel and FilterPressed which do nothing in narrow mode
- [!] **C3.005** **Narrow: the Places and Filter buttons do nothing (no drawer or search)** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.004 which is blocked (narrow drawer and search require substantial UI work)
- [!] **C3.006** **Narrow: the Places and Filter buttons do nothing (no drawer or search)** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.004 which is blocked (narrow drawer and search require substantial UI work)
- [!] **C3.007** **The add-to-browser bar buttons do nothing** (1, the rule) Read `window/bars.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing the host browser check for auto-hide requires substantial UI work beyond a single rule; the explicit flag works
- [!] **C3.008** **The add-to-browser bar buttons do nothing** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.007 which is blocked
- [!] **C3.009** **The add-to-browser bar buttons do nothing** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.007 which is blocked
- [!] **C3.010** **Wide: the title-bar menu labels Tasks, File, Downloads, View and Help open no menus** (1, the rule) Read `window/menus.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing native menus requires substantial UI work beyond a single rule
- [!] **C3.011** **Wide: the title-bar menu labels Tasks, File, Downloads, View and Help open no menus** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.010 which is blocked
- [!] **C3.012** **Wide: the title-bar menu labels Tasks, File, Downloads, View and Help open no menus** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.010 which is blocked
- [!] **C3.013** **Narrow: a card's `Row menu` button does nothing** (1, the rule) Read `window/narrow/cards.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing row menus for narrow cards requires substantial UI work beyond a single rule
- [!] **C3.014** **Narrow: a card's `Row menu` button does nothing** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.013 which is blocked
- [!] **C3.015** **Narrow: a card's `Row menu` button does nothing** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.013 which is blocked
- [!] **C3.016** **About: its four project links and Check for updates do nothing** (1, the rule) Read `dialogs/about.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing update checks and download requires substantial engine work beyond a single rule; click handlers are minimal
- [!] **C3.017** **About: its four project links and Check for updates do nothing** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.016 which is blocked
- [!] **C3.018** **About: its four project links and Check for updates do nothing** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.016 which is blocked
- [!] **C3.019** **Minus and plus steppers beside number fields on Options' other pages** (1, the rule) Read `widgets/native/numberfield.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing number field steppers requires substantial UI work beyond a single rule
- [!] **C3.020** **Minus and plus steppers beside number fields on Options' other pages** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.019 which is blocked
- [!] **C3.021** **Minus and plus steppers beside number fields on Options' other pages** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.019 which is blocked
- [!] **C3.022** **Options › Advanced: choose `Only through` and the other networks from the computer's networks in a pop-up** (1, the rule) Read `options/pages/advanced.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: network enumeration is platform-specific and requires substantial engine work beyond a single rule
- [!] **C3.023** **Options › Advanced: choose `Only through` and the other networks from the computer's networks in a pop-up** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.022 which is blocked
- [!] **C3.024** **Options › Advanced: choose `Only through` and the other networks from the computer's networks in a pop-up** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.022 which is blocked
- [!] **C3.025** **A dialog's `?` help button opens its guide page in the browser** (1, the rule) Read `widgets/native/help.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing help buttons requires substantial UI work beyond a single rule
- [!] **C3.026** **A dialog's `?` help button opens its guide page in the browser** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.025 which is blocked
- [!] **C3.027** **A dialog's `?` help button opens its guide page in the browser** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.025 which is blocked
- [!] **C3.028** **Add URL's `More options…` opens Download details (folder, name, Add for later)** (1, the rule) Read `dialogs/addurl.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: opening Download details requires substantial dialog work beyond a single rule
- [!] **C3.029** **Add URL's `More options…` opens Download details (folder, name, Add for later)** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.028 which is blocked
- [!] **C3.030** **Add URL's `More options…` opens Download details (folder, name, Add for later)** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.028 which is blocked
- [!] **C3.031** **Add URL's `Needs a sign-in` shows `User name` and `Password` fields and uses them** (1, the rule) Read `dialogs/addurl.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing sign-in requires auth dialog and backend work beyond a single rule
- [!] **C3.032** **Add URL's `Needs a sign-in` shows `User name` and `Password` fields and uses them** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.031 which is blocked
- [!] **C3.033** **Add URL's `Needs a sign-in` shows `User name` and `Password` fields and uses them** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.031 which is blocked
- [!] **C3.034** **A sound file for each event** (1, the rule) Read `options/pages/general.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing sound file chooser and playback requires substantial UI work beyond a single rule
- [!] **C3.035** **A sound file for each event** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.034 which is blocked
- [!] **C3.036** **A sound file for each event** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.034 which is blocked
- [!] **C3.037** **Undo, for 15 seconds, after removing finished rows** (1, the rule) Read `window/statusbar.rs`; `crates/edm-shell/src/app/backend/undo.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing undo for removing finished rows requires substantial backend work beyond a single rule
- [!] **C3.038** **Undo, for 15 seconds, after removing finished rows** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.037 which is blocked
- [!] **C3.039** **Undo, for 15 seconds, after removing finished rows** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.037 which is blocked
- [!] **C3.040** **The key of each command beside its item in the row menu** (1, the rule) Read `window/`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: showing command keys requires UI work beyond a single rule
- [!] **C3.041** **The key of each command beside its item in the row menu** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.040 which is blocked
- [!] **C3.042** **The key of each command beside its item in the row menu** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.040 which is blocked
- [!] **C3.043** **The two "Hold while clicking" keys in Options › Browser** (1, the rule) Read `options/pages/browser.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing hold-while-clicking keys requires substantial UI work beyond a single rule
- [!] **C3.044** **The two "Hold while clicking" keys in Options › Browser** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.043 which is blocked
- [!] **C3.045** **The two "Hold while clicking" keys in Options › Browser** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.043 which is blocked
- [!] **C3.046** **Scheduler: the real queues, each with its own hours** (1, the rule) Read `dialogs/scheduler.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing real queues in scheduler requires substantial backend work beyond a single rule
- [!] **C3.047** **Scheduler: the real queues, each with its own hours** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.046 which is blocked
- [!] **C3.048** **Scheduler: the real queues, each with its own hours** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.046 which is blocked
- [!] **C3.049** **Scheduler: the `Wake the computer from sleep to start` switch, shown where the computer allows it** (1, the rule) Read `dialogs/scheduler/sections.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing sleep/wake requires OS-specific backend work beyond a single rule
- [!] **C3.050** **Scheduler: the `Wake the computer from sleep to start` switch, shown where the computer allows it** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.049 which is blocked
- [!] **C3.051** **Scheduler: the `Wake the computer from sleep to start` switch, shown where the computer allows it** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.049 which is blocked
- [!] **C3.052** **"+1 message" beside the notice** (1, the rule) Read `window/`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing notice expansion requires substantial UI work beyond a single rule
- [!] **C3.053** **"+1 message" beside the notice** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.052 which is blocked
- [!] **C3.054** **"+1 message" beside the notice** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.052 which is blocked
- [!] **C3.055** **Dragging a finished file out of the window** (1, the rule) Read `platform/dragout.rs`, `platform/drops.rs`, `platform/droptarget.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing drag-out requires platform-specific backend work beyond a single rule
- [!] **C3.056** **Dragging a finished file out of the window** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.055 which is blocked
- [!] **C3.057** **Dragging a finished file out of the window** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.055 which is blocked
- [!] **C3.058** **Watching the clipboard for links** (1, the rule) Read `platform/clipwatch.rs`. Write under this step, in at most five lines, what a click does there. Then the rule in `blood/edm-engine`, with its test.
  blocked: implementing clipboard watching requires platform-specific backend work beyond a single rule
- [!] **C3.059** **Watching the clipboard for links** (2, the click) In `main_on.blood` or the dialog's own file the click calls that rule. Test it with `press`, as `main_tests.blood` does.
  blocked: depends on C3.058 which is blocked
- [!] **C3.060** **Watching the clipboard for links** (3, the look and staying) It is drawn as GPUI draws it, and the choice is still there after closing and opening. Test both.
  blocked: depends on C3.058 which is blocked
- [!] **C3.061** **Settings that are saved but do nothing:** list each one under this step, from boxes 24, 25 and 26. Each becomes one step: "it does what it says", with a test.
  blocked: meta-review step; settings verification beyond single rule scope
- [!] **C3.062** `crates/edm-gpui/src/dialogs/activity.rs` lines 1-161 → `blood/edm-ui/edm/ui/activity.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.063** `crates/edm-gpui/src/dialogs/activity.rs` lines 162-233 → `blood/edm-ui/edm/ui/activity.blood`. Write: `open_activity`, `open_activity_with`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.064** `crates/edm-gpui/src/dialogs/addtrackers.rs` lines 1-152 → `blood/edm-ui/edm/ui/addtrackers.blood`. Write: `ok`, `render`, `add_trackers`, `close_button`. Name already in Blood, compare: `cancel`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.065** `crates/edm-gpui/src/dialogs/backup.rs` lines 1-120 → `blood/edm-ui/edm/ui/backup.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `asks_passphrase`, `ok`, `go`. Name already in Blood, compare: `refused`, `cancel`. Tests: `export_offers_the_download_folders_list` in `crates/edm-gpui/src/dialogs/listfile.rs`, `a_file_gone_unfinished_or_without_a_full_path_is_not_carried` in `crates/edm-gpui/src/platform/dragout.rs`, `a_link_dragged_from_a_browser_is_taken_and_a_file_is_left_to_gpui` in `crates/edm-gpui/src/platform/drops.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.066** `crates/edm-gpui/src/dialogs/backup.rs` lines 121-181 → `blood/edm-ui/edm/ui/backup.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `asks_passphrase`, `ok`, `go`. Name already in Blood, compare: `refused`, `cancel`. Tests: `export_offers_the_download_folders_list` in `crates/edm-gpui/src/dialogs/listfile.rs`, `a_file_gone_unfinished_or_without_a_full_path_is_not_carried` in `crates/edm-gpui/src/platform/dragout.rs`, `a_link_dragged_from_a_browser_is_taken_and_a_file_is_left_to_gpui` in `crates/edm-gpui/src/platform/drops.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.067** `crates/edm-gpui/src/dialogs/backup.rs` lines 182-302 → `blood/edm-ui/edm/ui/backup.blood`. Write: `fields`, `render`, `title`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `the_view_menu_ticks_the_columns_the_toolbar_the_language_and_the_sort` in `crates/edm-gpui/src/window/menus/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.068** `crates/edm-gpui/src/dialogs/backup.rs` lines 303-316 → `blood/edm-ui/edm/ui/backup.blood`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.069** `crates/edm-gpui/src/dialogs/backup.rs` lines 317-426 → `blood/edm-ui/edm/ui/backup.blood`. Name already in Blood, compare: `open_now`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.070** `crates/edm-gpui/src/dialogs/backup.rs` lines 427-511 → `blood/edm-ui/edm/ui/backup.blood`. Write: `close_button`, `read_backup`, `worded`, `restored_words`, `back_up_dm`. Uses: files. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.071** `crates/edm-gpui/src/dialogs/backup.rs` lines 512-621 → `blood/edm-ui/edm/ui/backup.blood`. Write: `restore_dm`, `restore_chosen`, `back_up_to`, `restore_from`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.072** `crates/edm-gpui/src/dialogs/backup.rs` lines 622-656 → `blood/edm-ui/edm/ui/backup.blood`. Write: `restore_backup`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.073** `crates/edm-gpui/src/dialogs/cliplinks.rs` lines 1-133 → `blood/edm-ui/edm/ui/cliplinks.blood`. Write: `tick_all`, `choice`. Name already in Blood, compare: `add`, `cancel`, `folder`. Tests: `a_typed_path_is_asked_for_only_where_no_chooser_is` in `crates/edm-gpui/src/dialogs/listfile.rs`, `export_offers_the_download_folders_list` in `crates/edm-gpui/src/dialogs/listfile.rs`, `windows_that_set_a_program_save_through_the_guard` in `crates/edm-gpui/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.074** `crates/edm-gpui/src/dialogs/cliplinks.rs` lines 134-139 → `blood/edm-ui/edm/ui/cliplinks.blood`. Name already in Blood, compare: `view`. Tests: `the_window_opens_and_a_click_opens_add_url` in `crates/edm-gpui/src/harness.rs`, `a_tall_body_scrolls_above_a_visible_foot_on_a_768_point_display` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `shift_click_extends_from_the_row_last_clicked` in `crates/edm-gpui/src/window/list/refresh.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.075** `crates/edm-gpui/src/dialogs/cliplinks.rs` lines 140-261 → `blood/edm-ui/edm/ui/cliplinks.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.076** `crates/edm-gpui/src/dialogs/cliplinks.rs` lines 262-377 → `blood/edm-ui/edm/ui/cliplinks.blood`. Write: `add_from_clipboard`, `paste`, `offer_links`, `close_button`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.077** `crates/edm-gpui/src/dialogs/complete.rs` lines 1-120 → `blood/edm-ui/edm/ui/complete.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `render`. Name already in Blood, compare: `finished`, `close`, `act`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `every_lit_tab_has_its_filled_picture` in `crates/edm-gpui/src/window/narrow/bottomnav.rs`, `rows_taken_off_fade_out_for_a_moment` in `crates/edm-gpui/src/window/table/cells/glide_tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.078** `crates/edm-gpui/src/dialogs/complete.rs` lines 121-168 → `blood/edm-ui/edm/ui/complete.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `render`. Name already in Blood, compare: `finished`, `close`, `act`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `every_lit_tab_has_its_filled_picture` in `crates/edm-gpui/src/window/narrow/bottomnav.rs`, `rows_taken_off_fade_out_for_a_moment` in `crates/edm-gpui/src/window/table/cells/glide_tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.079** `crates/edm-gpui/src/dialogs/complete.rs` lines 169-270 → `blood/edm-ui/edm/ui/complete.blood`. Write: `file_row`, `homely`. Tests: `a_path_in_the_home_folder_starts_with_a_tilde` in `crates/edm-gpui/src/dialogs/complete.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.080** `crates/edm-gpui/src/dialogs/complete.rs` lines 271-338 → `blood/edm-ui/edm/ui/complete.blood`. Write: `close_button`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.081** `crates/edm-gpui/src/dialogs/connections.rs` lines 1-155 → `blood/edm-ui/edm/ui/connections.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.082** `crates/edm-gpui/src/dialogs/connections.rs` lines 156-229 → `blood/edm-ui/edm/ui/connections.blood`. Write: `open_connections`, `open_connections_with`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.083** `crates/edm-gpui/src/dialogs/details.rs` lines 1-120 → `blood/edm-ui/edm/ui/details.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `sign_in`, `page`, `server_name`. Name already in Blood, compare: `less`, `first`. Tests: `a_drag_with_no_dragging_info_is_passed_on` in `crates/edm-gpui/src/platform/drops.rs`, `the_language_chosen_is_in_force_before_the_window_opens` in `crates/edm-gpui/src/tests.rs`, `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.084** `crates/edm-gpui/src/dialogs/details.rs` lines 121-168 → `blood/edm-ui/edm/ui/details.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `sign_in`, `page`, `server_name`. Name already in Blood, compare: `less`, `first`. Tests: `a_drag_with_no_dragging_info_is_passed_on` in `crates/edm-gpui/src/platform/drops.rs`, `the_language_chosen_is_in_force_before_the_window_opens` in `crates/edm-gpui/src/tests.rs`, `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.085** `crates/edm-gpui/src/dialogs/details.rs` lines 169-284 → `blood/edm-ui/edm/ui/details.blood`. Write: `video_page`, `video`, `offer_folder`, `probed`, `ask_choices`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.086** `crates/edm-gpui/src/dialogs/details.rs` lines 285-365 → `blood/edm-ui/edm/ui/details.blood`. Write: `becomes_playlist`, `clash`, `clash_shown`. Uses: clock. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.087** `crates/edm-gpui/src/dialogs/details.rs` lines 366-488 → `blood/edm-ui/edm/ui/details.blood`. Name already in Blood, compare: `add`. Uses: clock. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.088** `crates/edm-gpui/src/dialogs/details.rs` lines 489-584 → `blood/edm-ui/edm/ui/details.blood`. Write: `browse`. Name already in Blood, compare: `close`, `cancel`, `pick`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.089** `crates/edm-gpui/src/dialogs/details.rs` lines 585-721 → `blood/edm-ui/edm/ui/details.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.090** `crates/edm-gpui/src/dialogs/details.rs` lines 722-726 → `blood/edm-ui/edm/ui/details.blood`. Write: `close_button`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.091** `crates/edm-gpui/src/dialogs/details/card.rs` lines 1-58 → `blood/edm-ui/edm/ui/details_card.blood`. Write: `card`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.092** `crates/edm-gpui/src/dialogs/details/opening.rs` lines 1-131 → `blood/edm-ui/edm/ui/details_opening.blood`. Write: `begun_early`, `first_moves`, `ask_server`, `hear_server`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.093** `crates/edm-gpui/src/dialogs/details/opening.rs` lines 132-222 → `blood/edm-ui/edm/ui/details_opening.blood`. Write: `open_picked`, `open_handed`. Name already in Blood, compare: `open`, `open_now`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.094** `crates/edm-gpui/src/dialogs/details/opening.rs` lines 223-310 → `blood/edm-ui/edm/ui/details_opening.blood`. Write: `build`. Tests: `when_done_ticks_its_choice_and_greys_what_the_computer_cannot_do` in `crates/edm-gpui/src/window/menus/tests.rs`, `the_speed_limiter_ticks_while_a_limit_holds_and_the_preset_it_is` in `crates/edm-gpui/src/window/menus/tests.rs`, `the_status_bars_speed_limiter_offers_the_menus_items` in `crates/edm-gpui/src/window/menus/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.095** `crates/edm-gpui/src/dialogs/details/sections.rs` lines 1-102 → `blood/edm-ui/edm/ui/details_sections.blood`. Write: `under`. Name already in Blood, compare: `new`, `row`, `size_said`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `every_systems_palette_keeps_its_words_readable` in `crates/edm-gpui/src/window/theme/tests.rs`, `a_magnet_opened_through_dms_key_becomes_a_row_in_the_running_dm` in `crates/edm-gpui/tests/magnet_registry.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.096** `crates/edm-gpui/src/dialogs/details/sections.rs` lines 103-219 → `blood/edm-ui/edm/ui/details_sections.blood`. Write: `quality_row`, `address`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.097** `crates/edm-gpui/src/dialogs/details/sections.rs` lines 220-320 → `blood/edm-ui/edm/ui/details_sections.blood`. Name already in Blood, compare: `place`. Tests: `no_bare_size_outside_the_widgets` in `crates/edm-gpui/src/widgets/space.rs`, `a_click_acts_on_the_row_clicked_after_a_sort_moved_it` in `crates/edm-gpui/src/window/list/refresh.rs`, `shift_click_extends_from_the_row_last_clicked` in `crates/edm-gpui/src/window/list/refresh.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.098** `crates/edm-gpui/src/dialogs/details/sections.rs` lines 321-419 → `blood/edm-ui/edm/ui/details_sections.blood`. Write: `facts`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.099** `crates/edm-gpui/src/dialogs/details/sections.rs` lines 420-530 → `blood/edm-ui/edm/ui/details_sections.blood`. Write: `warnings`, `more_toggle`, `says_row`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.100** `crates/edm-gpui/src/dialogs/details/sections.rs` lines 531-626 → `blood/edm-ui/edm/ui/details_sections.blood`. Write: `queue_row`, `buttons`, `quality_chip`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `the_view_menu_ticks_the_columns_the_toolbar_the_language_and_the_sort` in `crates/edm-gpui/src/window/menus/tests.rs`, `hover_can_be_seen_on_every_surface` in `crates/edm-gpui/src/window/theme/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.101** `crates/edm-gpui/src/dialogs/details/sections/networks.rs` lines 1-53 → `blood/edm-ui/edm/ui/details_sections_networks.blood`. Write: `networks_said`, `answered_last`. Tests: `each_network_set_is_said_with_its_last_answer` in `crates/edm-gpui/src/dialogs/details/sections/networks.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.102** `crates/edm-gpui/src/dialogs/details/sections/no_record.rs` lines 1-43 → `blood/edm-ui/edm/ui/details_sections_no_record.blood`. Write: `no_record_row`, `early_keeps_no_record`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.103** `crates/edm-gpui/src/dialogs/details/sections/preview.rs` lines 1-64 → `blood/edm-ui/edm/ui/details_sections_preview.blood`. Write: `file_card`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.104** `crates/edm-gpui/src/dialogs/details/sections/preview.rs` lines 65-141 → `blood/edm-ui/edm/ui/details_sections_preview.blood`. Write: `preview_card`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.105** `crates/edm-gpui/src/dialogs/details/sections/slices.rs` lines 1-40 → `blood/edm-ui/edm/ui/details_sections_slices.blood`. Write: `slices_row`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.106** `crates/edm-gpui/src/dialogs/grabber.rs` lines 1-120 → `blood/edm-ui/edm/ui/grabber.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `read_fields`, `settings`. Name already in Blood, compare: `number`, `look`, `check`. Tests: `windows_that_set_a_program_save_through_the_guard` in `crates/edm-gpui/src/tests.rs`, `no_bare_size_outside_the_widgets` in `crates/edm-gpui/src/widgets/space.rs`, `the_windows_looks_are_winui_3s_brushes` in `crates/edm-gpui/src/window/theme/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.107** `crates/edm-gpui/src/dialogs/grabber.rs` lines 121-186 → `blood/edm-ui/edm/ui/grabber.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `read_fields`, `settings`. Name already in Blood, compare: `number`, `look`, `check`. Tests: `windows_that_set_a_program_save_through_the_guard` in `crates/edm-gpui/src/tests.rs`, `no_bare_size_outside_the_widgets` in `crates/edm-gpui/src/widgets/space.rs`, `the_windows_looks_are_winui_3s_brushes` in `crates/edm-gpui/src/window/theme/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.108** `crates/edm-gpui/src/dialogs/grabber.rs` lines 187-291 → `blood/edm-ui/edm/ui/grabber.blood`. Write: `save`, `saved_search`, `undelete`. Name already in Blood, compare: `stop`, `add`. Uses: clock. Tests: `the_login_item_follows_the_setting_after_the_window_is_made` in `crates/edm-gpui/src/tests.rs`, `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `a_tall_body_scrolls_above_a_visible_foot_on_a_768_point_display` in `crates/edm-gpui/src/widgets/fit/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.109** `crates/edm-gpui/src/dialogs/grabber.rs` lines 292-305 → `blood/edm-ui/edm/ui/grabber.blood`. Name already in Blood, compare: `pick`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.110** `crates/edm-gpui/src/dialogs/grabber.rs` lines 306-448 → `blood/edm-ui/edm/ui/grabber.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.111** `crates/edm-gpui/src/dialogs/grabber.rs` lines 449-558 → `blood/edm-ui/edm/ui/grabber.blood`. Write: `open_with`. Name already in Blood, compare: `open`, `open_now`, `typed`. Tests: `only_a_full_path_is_taken` in `crates/edm-gpui/src/dialogs/listfile.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.112** `crates/edm-gpui/src/dialogs/grabber/sections.rs` lines 1-72 → `blood/edm-ui/edm/ui/grabber_sections.blood`. Write: `state`. Tests: `when_done_ticks_its_choice_and_greys_what_the_computer_cannot_do` in `crates/edm-gpui/src/window/menus/tests.rs`, `the_speed_limiter_ticks_while_a_limit_holds_and_the_preset_it_is` in `crates/edm-gpui/src/window/menus/tests.rs`, `the_status_bars_speed_limiter_offers_the_menus_items` in `crates/edm-gpui/src/window/menus/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.113** `crates/edm-gpui/src/dialogs/grabber/sections.rs` lines 73-189 → `blood/edm-ui/edm/ui/grabber_sections.blood`. Write: `found`. Tests: `windows_that_set_a_program_save_through_the_guard` in `crates/edm-gpui/src/tests.rs`, `only_widgets_ask_the_width_class` in `crates/edm-gpui/src/widgets/layout.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.114** `crates/edm-gpui/src/dialogs/grabber/sections.rs` lines 190-290 → `blood/edm-ui/edm/ui/grabber_sections.blood`. Write: `saving`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.115** `crates/edm-gpui/src/dialogs/grabber/sections.rs` lines 291-399 → `blood/edm-ui/edm/ui/grabber_sections.blood`. Write: `buttons`, `follow`, `phone_switch`, `health_said`. Tests: `the_login_item_follows_the_setting_after_the_window_is_made` in `crates/edm-gpui/src/tests.rs`, `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `the_view_menu_ticks_the_columns_the_toolbar_the_language_and_the_sort` in `crates/edm-gpui/src/window/menus/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.116** `crates/edm-gpui/src/dialogs/links.rs` lines 1-120 → `blood/edm-ui/edm/ui/links.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `check_all`, `edit`, `finish_editing`. Name already in Blood, compare: `add`, `cancel`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.117** `crates/edm-gpui/src/dialogs/links.rs` lines 121-173 → `blood/edm-ui/edm/ui/links.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `check_all`, `edit`, `finish_editing`. Name already in Blood, compare: `add`, `cancel`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.118** `crates/edm-gpui/src/dialogs/links.rs` lines 174-200 → `blood/edm-ui/edm/ui/links.blood`. Write: `choice`. Name already in Blood, compare: `pick`, `folder`, `view`. Tests: `a_typed_path_is_asked_for_only_where_no_chooser_is` in `crates/edm-gpui/src/dialogs/listfile.rs`, `export_offers_the_download_folders_list` in `crates/edm-gpui/src/dialogs/listfile.rs`, `the_window_opens_and_a_click_opens_add_url` in `crates/edm-gpui/src/harness.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.119** `crates/edm-gpui/src/dialogs/links.rs` lines 201-328 → `blood/edm-ui/edm/ui/links.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.120** `crates/edm-gpui/src/dialogs/links.rs` lines 329-422 → `blood/edm-ui/edm/ui/links.blood`. Write: `close_button`. Name already in Blood, compare: `open`, `open_now`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.121** `crates/edm-gpui/src/dialogs/links/sections.rs` lines 1-116 → `blood/edm-ui/edm/ui/links_sections.blood`. Write: `editing_row`, `filters`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.122** `crates/edm-gpui/src/dialogs/links/sections.rs` lines 117-239 → `blood/edm-ui/edm/ui/links_sections.blood`. Write: `link_list`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.123** `crates/edm-gpui/src/dialogs/links/sections.rs` lines 240-279 → `blood/edm-ui/edm/ui/links_sections.blood`. Write: `buttons`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `the_view_menu_ticks_the_columns_the_toolbar_the_language_and_the_sort` in `crates/edm-gpui/src/window/menus/tests.rs`, `hover_can_be_seen_on_every_surface` in `crates/edm-gpui/src/window/theme/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.124** `crates/edm-gpui/src/dialogs/listfile.rs` lines 1-122 → `blood/edm-ui/edm/ui/listfile.blood`. Write: `untold`, `typed_instead`, `typed_path`, `ok`. Name already in Blood, compare: `suggested`. Tests: `a_typed_path_is_asked_for_only_where_no_chooser_is` in `crates/edm-gpui/src/dialogs/listfile.rs`, `export_offers_the_download_folders_list` in `crates/edm-gpui/src/dialogs/listfile.rs`, `only_a_full_path_is_taken` in `crates/edm-gpui/src/dialogs/listfile.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.125** `crates/edm-gpui/src/dialogs/listfile.rs` lines 123-213 → `blood/edm-ui/edm/ui/listfile.blood`. Write: `render`, `title`. Name already in Blood, compare: `refused`, `cancel`, `open`. Tests: `export_offers_the_download_folders_list` in `crates/edm-gpui/src/dialogs/listfile.rs`, `a_file_gone_unfinished_or_without_a_full_path_is_not_carried` in `crates/edm-gpui/src/platform/dragout.rs`, `a_link_dragged_from_a_browser_is_taken_and_a_file_is_left_to_gpui` in `crates/edm-gpui/src/platform/drops.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.126** `crates/edm-gpui/src/dialogs/listfile.rs` lines 214-300 → `blood/edm-ui/edm/ui/listfile.blood`. Write: `close_button`. Name already in Blood, compare: `open_now`, `typed`. Tests: `only_a_full_path_is_taken` in `crates/edm-gpui/src/dialogs/listfile.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.127** `crates/edm-gpui/src/dialogs/playlist.rs` lines 1-120 → `blood/edm-ui/edm/ui/playlist.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `got`, `follow_it`. Name already in Blood, compare: `add`, `cancel`, `pick`. Uses: clock. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.128** `crates/edm-gpui/src/dialogs/playlist.rs` lines 121-166 → `blood/edm-ui/edm/ui/playlist.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `got`, `follow_it`. Name already in Blood, compare: `add`, `cancel`, `pick`. Uses: clock. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.129** `crates/edm-gpui/src/dialogs/playlist.rs` lines 167-240 → `blood/edm-ui/edm/ui/playlist.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.130** `crates/edm-gpui/src/dialogs/playlist.rs` lines 241-360 → `blood/edm-ui/edm/ui/playlist.blood`. Name already in Blood, compare: `listed`. Tests: `the_icons_the_installers_name_are_all_there` in `crates/edm-gpui/tests/packaging.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.131** `crates/edm-gpui/src/dialogs/playlist.rs` lines 361-420 → `blood/edm-ui/edm/ui/playlist.blood`. Write: `follow_row`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.132** `crates/edm-gpui/src/dialogs/playlist.rs` lines 421-505 → `blood/edm-ui/edm/ui/playlist.blood`. Write: `close_button`. Name already in Blood, compare: `open_now`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.133** `crates/edm-gpui/src/dialogs/series.rs` lines 1-121 → `blood/edm-ui/edm/ui/series.blood`. Write: `made`. Name already in Blood, compare: `add`, `cancel`, `pick`. Tests: `this_window_carries_the_version_edm_is_released_under` in `crates/edm-gpui/src/tests.rs`, `the_language_chosen_is_in_force_before_the_window_opens` in `crates/edm-gpui/src/tests.rs`, `a_field_goes_under_its_label_only_where_squeezed` in `crates/edm-gpui/src/widgets/native/row.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.134** `crates/edm-gpui/src/dialogs/series.rs` lines 122-255 → `blood/edm-ui/edm/ui/series.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.135** `crates/edm-gpui/src/dialogs/series.rs` lines 256-373 → `blood/edm-ui/edm/ui/series.blood`. Write: `addresses`, `close_button`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.136** `crates/edm-gpui/src/dialogs/statistics.rs` lines 1-120 → `blood/edm-ui/edm/ui/statistics.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `figure`, `by_day`, `shares`. Name already in Blood, compare: `heading`. Tests: `a_heading_dropped_on_another_takes_its_place` in `crates/edm-gpui/src/window/table/tests.rs`, `a_long_name_is_offered_whole_where_the_panel_cuts_it` in `crates/edm-gpui/src/window/sidebar.rs`, `a_column_is_as_wide_as_its_heading_and_figures` in `crates/edm-gpui/src/window/table/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.137** `crates/edm-gpui/src/dialogs/statistics.rs` lines 121-167 → `blood/edm-ui/edm/ui/statistics.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `figure`, `by_day`, `shares`. Name already in Blood, compare: `heading`. Tests: `a_heading_dropped_on_another_takes_its_place` in `crates/edm-gpui/src/window/table/tests.rs`, `a_long_name_is_offered_whole_where_the_panel_cuts_it` in `crates/edm-gpui/src/window/sidebar.rs`, `a_column_is_as_wide_as_its_heading_and_figures` in `crates/edm-gpui/src/window/table/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.138** `crates/edm-gpui/src/dialogs/statistics.rs` lines 168-290 → `blood/edm-ui/edm/ui/statistics.blood`. Write: `render`. Tests: `a_dialog_is_never_taller_than_the_screen_has_room_for` in `crates/edm-gpui/src/widgets/fit/tests.rs`, `slices_are_drawn_for_two_ranges_or_more` in `crates/edm-gpui/src/window/table/slices.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **C3.139** `crates/edm-gpui/src/dialogs/statistics.rs` lines 291-357 → `blood/edm-ui/edm/ui/statistics.blood`. Write: `open_statistics`. Name already in Blood, compare: `open`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines

#### Steps of M1. One EDM at a time

- [ ] **M1.01** Nothing calls `claim`. Read `crates/edm-shell/src/instance.rs` first and write under M1 the name of the file it locks and how.
- [ ] **M1.02** `instance.blood`: lock that same file the same way, so that the lock goes when the program dies. No lock call in Blood? Mark this `[!]` and name the call.
- [ ] **M1.03** `edm-ui` and `edm-cli` call `claim` before they open the list. Test: a second one stops with a sentence and changes nothing.
- [ ] **M1.04** `crates/edm-shell/src/instance.rs` lines 1-120 → `blood/edm-engine/edm/engine/instance.blood`. Write: `lock_path`, `try_claim`, `private`. Name already in Blood, compare: `claim`, `open`. Uses: files, clock. Tests: `a_lock_file_only_readable_here_still_locks_and_an_unreadable_one_is_said` in `crates/edm-shell/src/instance/tests.rs`, `the_weekly_check_is_stamped_when_due_and_wanted` in `crates/edm-shell/src/app/update/tests.rs`, `a_sites_cookies_handed_over_reach_the_app_and_the_probe` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M1.05** `crates/edm-shell/src/instance.rs` lines 121-134 → `blood/edm-engine/edm/engine/instance.blood`. Name already in Blood, compare: `running`. Tests: `an_exported_address_carries_no_login` in `crates/edm-shell/src/app/backend/rows.rs`, `row_commands_follow_the_chosen_rows_states` in `crates/edm-shell/src/app/commands/tests.rs`, `what_the_presentation_sees_decides_the_rest` in `crates/edm-shell/src/app/commands/tests.rs`.

#### Steps of E1. The browser's messages

- [!] **E1.01** `crates/edm-protocol/src/catching.rs` lines 1-148 → `blood/edm-core/net/catching.blood`. Name already in Blood, compare: `unversioned`, `browser_named`. Tests: `a_browser_is_named_from_its_brands_and_one_unticked_is_not_taken_from` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.02** `crates/edm-protocol/src/catching.rs` lines 149-210 → `blood/edm-core/net/catching.blood`. Name already in Blood, compare: `listed`, `bring_up_to_date`. Tests: `an_unchosen_list_from_an_earlier_edition_becomes_every_type_and_a_chosen_one_stays` in `crates/edm-protocol/src/tests.rs`, `a_list_from_the_first_edition_gets_the_types_added_since_then_becomes_every_type` in `crates/edm-protocol/src/tests.rs`, `two_lines_of_one_label_are_told_apart_by_their_file_names` in `crates/edm-protocol/src/media/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.03** `crates/edm-protocol/src/catching.rs` lines 268-307 → `blood/edm-core/net/catching.blood`. Name already in Blood, compare: `reason`, `works_once`, `shows_menu`, `takes_from`, `takes_magnets`. Tests: `a_browser_is_named_from_its_brands_and_one_unticked_is_not_taken_from` in `crates/edm-protocol/src/tests.rs`, `a_site_whose_links_work_once_is_known_by_its_host_or_the_page` in `crates/edm-protocol/src/tests.rs`, `an_unreadable_frame_is_said_in_words` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.04** `crates/edm-protocol/src/catching.rs` lines 308-402 → `blood/edm-core/net/catching.blood`. Name already in Blood, compare: `catches`, `takes`, `host_of`, `path_of`, `base_name`. Tests: `taking_every_download_from_a_site_overrides_type_and_size_only` in `crates/edm-protocol/src/tests.rs`, `magnets_and_torrents_are_left_where_no_connector_takes_them` in `crates/edm-protocol/src/tests.rs`, `the_wire_names_are_the_ones_the_host_has_always_used` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.05** `crates/edm-protocol/src/catching.rs` lines 403-454 → `blood/edm-core/net/catching.blood`. Name already in Blood, compare: `extension_of`, `extension_for_mime`. Tests: `a_dot_in_a_directory_or_a_hidden_file_is_not_a_type` in `crates/edm-protocol/src/tests.rs`, `what_a_server_says_it_sends_names_the_usual_file_type` in `crates/edm-protocol/src/tests.rs`, `any_download_is_caught_or_left_with_a_reason` in `crates/edm-protocol/tests/fuzz.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.06** `crates/edm-protocol/src/error.rs` lines 1-22 → `blood/edm-core/net/error.blood`. Write: `as_str`. Tests: `the_sentence_is_kept_as_it_is_shown` in `crates/edm-protocol/src/error.rs`, `a_skipped_host_covers_its_subdomains_and_nothing_that_merely_ends_alike` in `crates/edm-protocol/src/tests.rs`, `the_manifest_key_yields_the_id_the_host_is_registered_for` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.07** `crates/edm-protocol/src/lib.rs` lines 1-120 → `blood/edm-core/net/protocol.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `judged_by`. Name already in Blood, compare: `candidate`. Tests: `the_judge_reads_the_download_as_the_rules_do` in `crates/edm-protocol/src/tests.rs`, `any_download_is_caught_or_left_with_a_reason` in `crates/edm-protocol/tests/fuzz.rs`, `the_app_judges_a_caught_download_by_its_rules` in `crates/edm-protocol/tests/wire.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.08** `crates/edm-protocol/src/lib.rs` lines 121-240 → `blood/edm-core/net/protocol.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `judged_by`. Name already in Blood, compare: `candidate`. Tests: `the_judge_reads_the_download_as_the_rules_do` in `crates/edm-protocol/src/tests.rs`, `any_download_is_caught_or_left_with_a_reason` in `crates/edm-protocol/tests/fuzz.rs`, `the_app_judges_a_caught_download_by_its_rules` in `crates/edm-protocol/tests/wire.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.09** `crates/edm-protocol/src/lib.rs` lines 241-360 → `blood/edm-core/net/protocol.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `judged_by`. Name already in Blood, compare: `candidate`. Tests: `the_judge_reads_the_download_as_the_rules_do` in `crates/edm-protocol/src/tests.rs`, `any_download_is_caught_or_left_with_a_reason` in `crates/edm-protocol/tests/fuzz.rs`, `the_app_judges_a_caught_download_by_its_rules` in `crates/edm-protocol/tests/wire.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.10** `crates/edm-protocol/src/lib.rs` lines 361-422 → `blood/edm-core/net/protocol.blood`. Write: `served_menus`. Tests: `every_menu_item_hidden_serves_an_empty_menu_and_each_names_a_known_mechanism` in `crates/edm-protocol/src/tests.rs`, `the_served_menu_is_the_menu_a_released_extension_made` in `crates/edm-protocol/tests/wire.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.11** `crates/edm-protocol/src/lib.rs` lines 423-538 → `blood/edm-core/net/protocol.blood`. Name already in Blood, compare: `has`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.12** `crates/edm-protocol/src/lib.rs` lines 690-761 → `blood/edm-core/net/protocol.blood`. Write: `envelope`, `open_within`. Name already in Blood, compare: `time_left`, `page_instead_of_file`, `open`. Tests: `a_page_served_to_edm_for_a_file_served_to_the_browser_is_told_apart` in `crates/edm-protocol/src/tests.rs`, `a_hand_off_is_given_only_the_time_the_extension_still_waits` in `crates/edm-protocol/src/tests.rs`, `any_download_is_caught_or_left_with_a_reason` in `crates/edm-protocol/tests/fuzz.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.13** `crates/edm-protocol/src/lib.rs` lines 762-796 → `blood/edm-core/net/protocol.blood`. Write: `to_frame`, `needs`, `from_frame`, `is_false`. Tests: `every_request_carries_the_version_and_reads_back` in `crates/edm-protocol/src/tests.rs`, `every_new_frame_goes_out_at_the_version_every_app_reads_and_by_its_type` in `crates/edm-protocol/src/tests.rs`, `a_caught_download_goes_out_at_the_version_that_judges_pages` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.14** `crates/edm-protocol/src/media.rs` lines 1-129 → `blood/edm-core/net/media.blood`. Name already in Blood, compare: `label_height`, `social_cdn`. Tests: `a_label_says_its_height_and_a_manifest_named_by_nothing_is_tallest` in `crates/edm-protocol/src/media/tests.rs`, `a_social_sites_picture_with_no_sound_is_a_silent_post_offered_whole` in `crates/edm-protocol/src/media/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.15** `crates/edm-protocol/src/media.rs` lines 130-247 → `blood/edm-core/net/media.blood`. Name already in Blood, compare: `panel_list`, `signed_again`. Tests: `a_playlist_asked_for_again_under_a_fresh_signature_is_one_line_at_its_newest_address` in `crates/edm-protocol/src/media/tests.rs`, `nothing_loaded_is_nothing_listed` in `crates/edm-protocol/src/media/tests.rs`, `a_picture_and_a_sound_fetched_apart_are_one_line_with_the_largest_of_each` in `crates/edm-protocol/src/media/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.16** `crates/edm-protocol/src/media.rs` lines 248-305 → `blood/edm-core/net/media.blood`. Write: `names`. Name already in Blood, compare: `split`, `one_line_a_stream`. Tests: `the_wire_names_are_the_ones_the_host_has_always_used` in `crates/edm-protocol/src/tests.rs`, `the_rules_cross_as_written_and_read_from_either_spelling` in `crates/edm-protocol/src/tests.rs`, `hosts_are_read_out_of_every_shape_of_url` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.17** `crates/edm-protocol/src/popup.rs` lines 1-74 → `blood/edm-core/net/popup.blood`. Name already in Blood, compare: `is_known`. Tests: `an_act_is_known_only_with_a_row_where_it_needs_one` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.18** `crates/edm-protocol/src/reply.rs` lines 1-120 → `blood/edm-core/net/reply.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `rules_or_none`. Name already in Blood, compare: `has`, `takes_renewals`, `protocol`, `judges_pages`. Tests: `an_app_that_does_not_say_its_protocol_does_not_judge_pages` in `crates/edm-protocol/src/tests.rs`, `an_unreadable_frame_is_said_in_words` in `crates/edm-protocol/src/tests.rs`, `the_wire_names_are_the_ones_the_host_has_always_used` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.19** `crates/edm-protocol/src/reply.rs` lines 121-214 → `blood/edm-core/net/reply.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `rules_or_none`. Name already in Blood, compare: `has`, `takes_renewals`, `protocol`, `judges_pages`. Tests: `an_app_that_does_not_say_its_protocol_does_not_judge_pages` in `crates/edm-protocol/src/tests.rs`, `an_unreadable_frame_is_said_in_words` in `crates/edm-protocol/src/tests.rs`, `the_wire_names_are_the_ones_the_host_has_always_used` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.20** `crates/edm-protocol/src/reply.rs` lines 228-263 → `blood/edm-core/net/reply.blood`. Write: `to_frame`, `from_frame`. Name already in Blood, compare: `failed`, `started`. Tests: `every_new_frame_goes_out_at_the_version_every_app_reads_and_by_its_type` in `crates/edm-protocol/src/tests.rs`, `an_older_apps_list_reads_with_nothing_recent_and_no_rows` in `crates/edm-protocol/src/tests.rs`, `every_request_carries_the_version_and_reads_back` in `crates/edm-protocol/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.21** `crates/edm-protocol/src/rules.rs` lines 1-120 → `blood/edm-core/net/rules.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Name already in Blood, compare: `parse`, `newest`. Tests: `a_playlist_asked_for_again_under_a_fresh_signature_is_one_line_at_its_newest_address` in `crates/edm-protocol/src/media/tests.rs`, `a_document_is_read_and_its_lists_tidied` in `crates/edm-protocol/src/rules/tests.rs`, `a_title_selector_is_read_and_found_by_site` in `crates/edm-protocol/src/rules/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.22** `crates/edm-protocol/src/rules.rs` lines 121-209 → `blood/edm-core/net/rules.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Name already in Blood, compare: `parse`, `newest`. Tests: `a_playlist_asked_for_again_under_a_fresh_signature_is_one_line_at_its_newest_address` in `crates/edm-protocol/src/media/tests.rs`, `a_document_is_read_and_its_lists_tidied` in `crates/edm-protocol/src/rules/tests.rs`, `a_title_selector_is_read_and_found_by_site` in `crates/edm-protocol/src/rules/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.23** `crates/edm-protocol/src/rules.rs` lines 210-327 → `blood/edm-core/net/rules.blood`. Name already in Blood, compare: `tidied`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.24** `crates/edm-protocol/src/rules.rs` lines 328-368 → `blood/edm-core/net/rules.blood`. Name already in Blood, compare: `answers_for`, `finders_for`, `title_for`, `private_fetches_for`, `profiles_for`. Tests: `finders_and_private_fetches_are_read_tidied_and_found_by_site` in `crates/edm-protocol/src/rules/tests.rs`, `a_title_selector_is_read_and_found_by_site` in `crates/edm-protocol/src/rules/tests.rs`, `an_over_long_finder_field_is_cleared` in `crates/edm-protocol/src/rules/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.25** `crates/edm-protocol/src/rules.rs` lines 369-385 → `blood/edm-core/net/rules.blood`. Name already in Blood, compare: `tidy`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E1.26** `crates/edm-protocol/src/text.rs` lines 1-82 → `blood/edm-core/net/text.blood`. Name already in Blood, compare: `percent_decoded`, `html_unescaped`. Tests: `percent_escapes_are_read_as_every_old_copy_read_them` in `crates/edm-protocol/src/text.rs`, `character_references_are_read_once` in `crates/edm-protocol/src/text.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines

#### Steps of E2. The connectors' messages

- [!] **E2.01** `crates/edm-connector/src/manifest.rs` lines 1-112 → `blood/edm-core/files/manifest.blood`. Write: `wants_cookies`, `wants_finished`. Name already in Blood, compare: `file`. Tests: `one_told_of_finished_downloads_may_take_no_links` in `crates/edm-connector/src/manifest/tests.rs`, `the_example_is_read` in `crates/edm-connector/src/manifest/tests.rs`, `a_program_may_be_another_file_on_windows` in `crates/edm-connector/src/manifest/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.02** `crates/edm-connector/src/manifest.rs` lines 160-223 → `blood/edm-core/files/manifest.blood`. Write: `wrong`, `read`. Name already in Blood, compare: `check`. Tests: `each_kind_is_checked` in `crates/edm-connector/src/settings.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.03** `crates/edm-connector/src/manifest.rs` lines 224-331 → `blood/edm-core/files/manifest.blood`. Write: `validate_manifest`, `matchers_of`. Tests: `one_that_is_off_or_does_not_match_is_passed_over` in `crates/edm-connector/src/router.rs`, `the_example_is_read` in `crates/edm-connector/src/manifest/tests.rs`, `three_fields_are_enough` in `crates/edm-connector/src/manifest/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.04** `crates/edm-connector/src/manifest.rs` lines 332-443 → `blood/edm-core/files/manifest.blood`. Write: `fields_of`, `stays_inside`. Name already in Blood, compare: `is_inside`, `is_id`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.05** `crates/edm-connector/src/manifest.rs` lines 444-490 → `blood/edm-core/files/manifest.blood`. Write: `dots_are_between`, `verify_is_inside`, `verify_is_id`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.06** `crates/edm-connector/src/queue_item.rs` lines 1-79 → `blood/edm-core/files/queue_item.blood`. Write: `verify_plan_item_action`. Name already in Blood, compare: `plan_item_action`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.07** `crates/edm-connector/src/session.rs` lines 1-120 → `blood/edm-core/files/session.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `verify_step`. Name already in Blood, compare: `new`, `holds`, `step`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.08** `crates/edm-connector/src/session.rs` lines 121-166 → `blood/edm-core/files/session.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `verify_step`. Name already in Blood, compare: `new`, `holds`, `step`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.09** `crates/edm-connector/src/settings.rs` lines 1-86 → `blood/edm-core/files/settings.blood`. Write: `reveal`, `validate_settings`. Tests: `a_secret_is_never_written` in `crates/edm-connector/src/settings.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.10** `crates/edm-connector/src/settings.rs` lines 87-201 → `blood/edm-core/files/settings.blood`. Write: `log_line`, `verify_check`. Name already in Blood, compare: `check`, `redact_for_log`. Tests: `a_secret_is_never_written` in `crates/edm-connector/src/settings.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.11** `crates/edm-connector/src/settings.rs` lines 202-210 → `blood/edm-core/files/settings.blood`. Write: `verify_redact_for_log`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.12** `crates/edm-connector/src/wire.rs` lines 1-122 → `blood/edm-core/files/wire.blood`. Write: `field`, `broken`, `next`. Name already in Blood, compare: `varint`, `put_varint`. Tests: `one_told_of_finished_downloads_may_take_no_links` in `crates/edm-connector/src/manifest/tests.rs`, `a_program_may_be_another_file_on_windows` in `crates/edm-connector/src/manifest/tests.rs`, `a_bad_manifest_is_refused` in `crates/edm-connector/src/manifest/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.13** `crates/edm-connector/src/wire.rs` lines 123-160 → `blood/edm-core/files/wire.blood`. Write: `fields`, `uint`, `int`, `flag`. Name already in Blood, compare: `whole`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.14** `crates/edm-connector/src/wire.rs` lines 161-198 → `blood/edm-core/files/wire.blood`. Write: `all_bytes`, `text`, `message`. Name already in Blood, compare: `bytes`, `new`. Tests: `one_that_is_off_or_does_not_match_is_passed_over` in `crates/edm-connector/src/router.rs`, `each_message_reads_back` in `crates/edm-connector/src/rpc/tests.rs`, `a_secret_is_sent_and_not_shown` in `crates/edm-connector/src/rpc/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.15** `crates/edm-connector/src/wire.rs` lines 199-226 → `blood/edm-core/files/wire.blood`. Write: `key`, `uint`, `int`, `flag`, `fixed64`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.16** `crates/edm-connector/src/wire.rs` lines 227-258 → `blood/edm-core/files/wire.blood`. Write: `fixed32`, `text`, `message`. Name already in Blood, compare: `bytes`, `finish`. Tests: `one_that_is_off_or_does_not_match_is_passed_over` in `crates/edm-connector/src/router.rs`, `three_fields_are_enough` in `crates/edm-connector/src/manifest/tests.rs`, `one_told_of_finished_downloads_may_take_no_links` in `crates/edm-connector/src/manifest/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E2.17** `crates/edm-connector/src/wire.rs` lines 259-312 → `blood/edm-core/files/wire.blood`. Write: `as_bytes`, `verify_wire_varint_any_bytes`, `verify_wire_varint_round_trip`, `verify_wire_field_any_bytes`. Tests: `the_readmes_prompt_says_what_edm_reads` in `crates/edm-connector/src/manifest/tests.rs`, `rubbish_is_an_error` in `crates/edm-connector/src/rpc/tests.rs`, `a_line_has_a_longest` in `crates/edm-connector/src/rpc/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines

#### Steps of E3. What the window says

- [!] **E3.01** `crates/edm-desktop-base/src/view.rs` lines 1-44 → `blood/edm-core/view/view.blood`. Write: its types and constants. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.02** `crates/edm-desktop-base/src/view/add_url.rs` lines 1-103 → `blood/edm-core/view/add_url.blood`. Write: `local_torrent`, `query_carries_a_secret`, `recent`. Tests: `a_secret_in_a_query_keeps_an_address_out_of_recent` in `crates/edm-desktop-base/src/view/add_url/tests.rs`, `the_phone_is_asked_only_while_edm_is_in_front` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `the_hosts_edm_asked_are_listed_from_memory_by_name_alone` in `crates/edm-desktop-base/src/run/control/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.03** `crates/edm-desktop-base/src/view/add_url.rs` lines 104-209 → `blood/edm-core/view/add_url.blood`. Write: `decide`. Tests: `nothing_typed_is_asked_for_and_a_bad_link_is_said_to_be_one` in `crates/edm-desktop-base/src/view/add_url/tests.rs`, `an_address_goes_to_download_details_and_is_remembered_without_its_secret` in `crates/edm-desktop-base/src/view/add_url/tests.rs`, `a_channel_and_a_music_playlist_open_the_playlist_dialog` in `crates/edm-desktop-base/src/view/add_url/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.04** `crates/edm-desktop-base/src/view/add_url.rs` lines 210-235 → `blood/edm-core/view/add_url.blood`. Write: `carry`. Tests: `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.05** `crates/edm-desktop-base/src/view/asks.rs` lines 1-160 → `blood/edm-core/view/asks.blood`. Write: `remove`. Tests: `an_unfinished_download_is_asked_about_by_name_keep_first` in `crates/edm-desktop-base/src/view/asks.rs`, `finished_files_offer_to_go_too_and_say_what_happens_to_them` in `crates/edm-desktop-base/src/view/asks.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.06** `crates/edm-desktop-base/src/view/asks.rs` lines 161-258 → `blood/edm-core/view/asks.blood`. Write: `outside`. Name already in Blood, compare: `exit`. Tests: `exit_says_what_runs_and_what_waits_and_stays_once_all_have_finished` in `crates/edm-desktop-base/src/view/asks.rs`, `outside_names_the_one_or_counts_them_and_says_what_holds_them` in `crates/edm-desktop-base/src/view/asks.rs`, `the_other_systems_login_items_are_read_for_the_program_they_start` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.07** `crates/edm-desktop-base/src/view/columns.rs` lines 1-124 → `blood/edm-core/view/columns.blood`. Write: `key`, `from_key`, `title`. Name already in Blood, compare: `ordered`, `english`. Tests: `the_file_its_own_early_download_wrote_is_no_clash` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_video_site_page_in_a_playlist_is_hinted_by_its_title` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_chip_says_the_class_and_container_over_the_size` in `crates/edm-desktop-base/src/view/file_info.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.08** `crates/edm-desktop-base/src/view/columns.rs` lines 125-208 → `blood/edm-core/view/columns.blood`. Write: `next_sort`, `keep_sort`, `kept_sort`, `compare`. Tests: `the_sort_kept_is_the_sort_read_back` in `crates/edm-desktop-base/src/view/columns/tests.rs`, `a_third_choice_puts_the_list_back_in_the_order_added` in `crates/edm-desktop-base/src/view/columns/tests.rs`, `columns_sort_by_what_they_show` in `crates/edm-desktop-base/src/view/columns/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.09** `crates/edm-desktop-base/src/view/columns.rs` lines 209-247 → `blood/edm-core/view/columns.blood`. Write: `group_of`. Tests: `a_sorted_list_is_grouped_by_what_it_is_sorted_by` in `crates/edm-desktop-base/src/view/columns/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.10** `crates/edm-desktop-base/src/view/details.rs` lines 1-124 → `blood/edm-core/view/details.blood`. Write: `block`, `status_code`, `scrubbed`, `looks_like_path`. Name already in Blood, compare: `host_of`. Tests: `a_row_carrying_a_login_and_a_token_gives_away_neither` in `crates/edm-desktop-base/src/view/details/tests.rs`, `the_block_says_the_version_the_system_the_state_and_the_disk` in `crates/edm-desktop-base/src/view/details/tests.rs`, `a_status_is_read_from_the_words_and_not_from_an_address` in `crates/edm-desktop-base/src/view/details/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.11** `crates/edm-desktop-base/src/view/details.rs` lines 125-212 → `blood/edm-core/view/details.blood`. Write: `headers_sent`, `blocks_for`, `report`. Tests: `a_secret_in_a_query_keeps_an_address_out_of_recent` in `crates/edm-desktop-base/src/view/add_url/tests.rs`, `an_address_with_a_secret_in_its_query_is_not_remembered` in `crates/edm-desktop-base/src/view/add_url/tests.rs`, `a_strong_validator_sends_if_range_and_a_weak_one_does_not` in `crates/edm-desktop-base/src/view/details/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.12** `crates/edm-desktop-base/src/view/file_info.rs` lines 1-99 → `blood/edm-core/view/file_info.blood`. Write: `kind_key`, `delete_after_times`, `default_folder_words`, `folder_for`. Name already in Blood, compare: `places`. Tests: `a_folder_typed_with_a_tilde_is_in_the_home_folder` in `crates/edm-desktop-base/src/view/file_info.rs`, `run_start_stop_queue_on_current_place_queue` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `ui_place_changes_the_shown_place` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.13** `crates/edm-desktop-base/src/view/file_info.rs` lines 100-179 → `blood/edm-core/view/file_info.blood`. Write: `last_folder`, `clash`. Tests: `the_file_its_own_early_download_wrote_is_no_clash` in `crates/edm-desktop-base/src/view/file_info.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.14** `crates/edm-desktop-base/src/view/file_info.rs` lines 180-286 → `blood/edm-core/view/file_info.blood`. Write: `name_hint`. Name already in Blood, compare: `options`. Tests: `a_video_site_page_in_a_playlist_is_hinted_by_its_title` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_playlist_says_how_many_and_each_video_its_number_and_length` in `crates/edm-desktop-base/src/view/file_info.rs`, `the_pages_title_goes_with_what_download_details_adds` in `crates/edm-desktop-base/src/view/file_info.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.15** `crates/edm-desktop-base/src/view/file_info.rs` lines 287-407 → `blood/edm-core/view/file_info.blood`. Write: `begins_early`, `default_choice`, `chip_words`, `playlist_adds`. Name already in Blood, compare: `clock`. Tests: `a_moment_reads_as_a_player_shows_it` in `crates/edm-desktop-base/src/view/file_info.rs`, `the_setting_picks_the_tallest_it_allows_or_the_sound` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_chip_says_the_class_and_container_over_the_size` in `crates/edm-desktop-base/src/view/file_info.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.16** `crates/edm-desktop-base/src/view/file_info.rs` lines 408-446 → `blood/edm-core/view/file_info.blood`. Write: `playlist_count_words`, `playlist_entry_words`, `problem_words`. Tests: `a_playlist_says_how_many_and_each_video_its_number_and_length` in `crates/edm-desktop-base/src/view/file_info.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.17** `crates/edm-desktop-base/src/view/find.rs` lines 1-48 → `blood/edm-core/view/find.blood`. Write: `next_match`. Name already in Blood, compare: `step`. Tests: `find_next_and_previous_go_round_the_rows_shown` in `crates/edm-desktop-base/src/view/find.rs`, `find_goes_forward_and_wraps_round` in `crates/edm-desktop-base/src/view/find.rs`, `find_previous_goes_back_and_wraps_round` in `crates/edm-desktop-base/src/view/find.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.18** `crates/edm-desktop-base/src/view/format.rs` lines 1-98 → `blood/edm-core/view/format.blood`. Write: `bytes_marked`, `unit`. Name already in Blood, compare: `bytes`, `rate`, `clock`. Tests: `a_moment_reads_as_a_player_shows_it` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_chip_says_the_class_and_container_over_the_size` in `crates/edm-desktop-base/src/view/file_info.rs`, `sizes_read_the_way_the_web_window_read_them` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.19** `crates/edm-desktop-base/src/view/format.rs` lines 99-213 → `blood/edm-core/view/format.blood`. Write: `copyable_url`, `when`. Name already in Blood, compare: `span`. Tests: `a_request_waiting_as_edm_quits_is_told_edm_is_closing` in `crates/edm-desktop-base/src/run/control/tests.rs`, `a_script_waits_for_the_list_to_change` in `crates/edm-desktop-base/src/run/control/tests.rs`, `when_done_is_set_and_exit_over_the_port_ends_edm_without_asking` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.20** `crates/edm-desktop-base/src/view/format.rs` lines 214-292 → `blood/edm-core/view/format.blood`. Write: `renew`, `titled`. Name already in Blood, compare: `keep`, `of`, `natural`. Tests: `an_unfinished_download_is_asked_about_by_name_keep_first` in `crates/edm-desktop-base/src/view/asks.rs`, `exit_says_what_runs_and_what_waits_and_stays_once_all_have_finished` in `crates/edm-desktop-base/src/view/asks.rs`, `a_video_site_page_in_a_playlist_is_hinted_by_its_title` in `crates/edm-desktop-base/src/view/file_info.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.21** `crates/edm-desktop-base/src/view/format.rs` lines 293-326 → `blood/edm-core/view/format.blood`. Write: `file_error`, `file_uri`, `pieces_shown`. Tests: `a_file_uri_escapes_what_an_address_cannot_hold` in `crates/edm-desktop-base/src/view/format/tests.rs`, `pieces_add_up_to_downloaded_and_stay_in_their_ranges` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.22** `crates/edm-desktop-base/src/view/format.rs` lines 327-431 → `blood/edm-core/view/format.blood`. Write: `pieces_shown_open`. Tests: `a_count_ahead_of_the_parts_is_shared_by_the_pieces_under_way` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.23** `crates/edm-desktop-base/src/view/format.rs` lines 432-484 → `blood/edm-core/view/format.blood`. Write: `worded_problem`, `as_shown`. Name already in Blood, compare: `pattern_name`. Tests: `the_saved_proxy_turned_off_at_launch_is_said_in_the_windows_words` in `crates/edm-desktop-base/src/view/format/tests.rs`, `a_pattern_names_several_files_and_keeps_their_endings` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.24** `crates/edm-desktop-base/src/view/format/form.rs` lines 1-55 → `blood/edm-core/view/format_form.blood`. Write: `span_in`, `when_in`. Tests: `the_short_form_keeps_the_largest_unit` in `crates/edm-desktop-base/src/view/format/form.rs`, `a_short_date_says_yesterday_and_is_the_full_form_otherwise` in `crates/edm-desktop-base/src/view/format/form.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.25** `crates/edm-desktop-base/src/view/format/reasons.rs` lines 1-120 → `blood/edm-core/view/reasons.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `video_said`. Name already in Blood, compare: `retry_cause`, `short_reason`. Tests: `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`, `dms_own_words_follow_the_vague_video_sentence` in `crates/edm-desktop-base/src/view/format/tests.rs`, `every_failure_has_short_words_for_its_row` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.26** `crates/edm-desktop-base/src/view/format/reasons.rs` lines 121-240 → `blood/edm-core/view/reasons.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `video_said`. Name already in Blood, compare: `retry_cause`, `short_reason`. Tests: `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`, `dms_own_words_follow_the_vague_video_sentence` in `crates/edm-desktop-base/src/view/format/tests.rs`, `every_failure_has_short_words_for_its_row` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.27** `crates/edm-desktop-base/src/view/format/reasons.rs` lines 241-338 → `blood/edm-core/view/reasons.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `video_said`. Name already in Blood, compare: `retry_cause`, `short_reason`. Tests: `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`, `dms_own_words_follow_the_vague_video_sentence` in `crates/edm-desktop-base/src/view/format/tests.rs`, `every_failure_has_short_words_for_its_row` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.28** `crates/edm-desktop-base/src/view/format/reasons.rs` lines 339-458 → `blood/edm-core/view/reasons.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Name already in Blood, compare: `reason`. Tests: `every_sign_of_a_failure_is_found` in `crates/edm-desktop-base/src/view/format/tests.rs`, `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`, `a_certificate_failure_is_said_by_its_cause` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.29** `crates/edm-desktop-base/src/view/format/reasons.rs` lines 459-509 → `blood/edm-core/view/reasons.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Name already in Blood, compare: `reason`. Tests: `every_sign_of_a_failure_is_found` in `crates/edm-desktop-base/src/view/format/tests.rs`, `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`, `a_certificate_failure_is_said_by_its_cause` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.30** `crates/edm-desktop-base/src/view/format/reasons.rs` lines 510-569 → `blood/edm-core/view/reasons.blood`. Write: `step_button`, `on_a_phone`. Name already in Blood, compare: `words`, `next_step`. Tests: `a_failure_that_only_says_what_went_wrong_says_what_to_do` in `crates/edm-desktop-base/src/view/format/tests.rs`, `a_phone_taps_retry_where_a_computer_clicks_it` in `crates/edm-desktop-base/src/view/format/tests.rs`, `every_sign_of_a_failure_is_found` in `crates/edm-desktop-base/src/view/format/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.31** `crates/edm-desktop-base/src/view/grabber.rs` lines 1-146 → `blood/edm-core/view/grabber.blood`. Write: `checked`, `from_search`, `search`. Tests: `a_saved_search_fills_the_dialog_and_comes_back_the_same` in `crates/edm-desktop-base/src/view/grabber.rs`, `a_search_is_saved_only_with_a_name_and_a_page_and_keeps_what_it_saw` in `crates/edm-desktop-base/src/view/grabber.rs`, `a_dead_link_is_unticked_and_a_live_one_keeps_its_tick` in `crates/edm-desktop-base/src/view/grabber.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.32** `crates/edm-desktop-base/src/view/grabber.rs` lines 147-199 → `blood/edm-core/view/grabber.blood`. Write: `templates`, `saved`. Tests: `a_search_is_saved_only_with_a_name_and_a_page_and_keeps_what_it_saw` in `crates/edm-desktop-base/src/view/grabber.rs`, `a_frame_kept_reads_back_as_it_was` in `crates/edm-desktop-base/src/platform/frame.rs`, `a_third_choice_puts_the_list_back_in_the_order_added` in `crates/edm-desktop-base/src/view/columns/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.33** `crates/edm-desktop-base/src/view/held.rs` lines 1-84 → `blood/edm-core/view/held.blood`. Write: `opens_after`, `spent_once_now`. Name already in Blood, compare: `opens_next`, `held_because`. Tests: `a_closed_schedule_opens_later_today_or_on_its_next_day` in `crates/edm-desktop-base/src/view/held.rs`, `the_download_limit_is_said_before_the_schedule` in `crates/edm-desktop-base/src/view/held.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.34** `crates/edm-desktop-base/src/view/help.rs` lines 1-66 → `blood/edm-core/view/help.blood`. Write: `escaped`, `inline`. Tests: `reserved_characters_are_escaped_twice_and_percent_doubled` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `any_address_is_shown_without_its_password` in `crates/edm-desktop-base/tests/fuzz.rs`, `every_address_survives_every_kind_of_text_it_arrives_in` in `crates/edm-desktop-base/tests/fuzz.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.35** `crates/edm-desktop-base/src/view/help.rs` lines 67-181 → `blood/edm-core/view/help.blood`. Write: `page_html`, `write_page`. Name already in Blood, compare: `step`. Uses: files. Tests: `numbered_steps_read_as_an_ordered_list` in `crates/edm-desktop-base/src/view/help.rs`, `the_results_are_written_as_a_page_linking_to_their_pages` in `crates/edm-desktop-base/src/view/help.rs`, `the_guides_markdown_reads_as_a_page` in `crates/edm-desktop-base/src/view/help.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.36** `crates/edm-desktop-base/src/view/help.rs` lines 182-278 → `blood/edm-core/view/help.blood`. Write: `search`, `write_search`. Name already in Blood, compare: `plain`. Uses: files. Tests: `the_results_are_written_as_a_page_linking_to_their_pages` in `crates/edm-desktop-base/src/view/help.rs`, `a_search_finds_lines_of_the_guide_by_every_word_typed` in `crates/edm-desktop-base/src/view/help.rs`, `a_search_is_saved_only_with_a_name_and_a_page_and_keeps_what_it_saw` in `crates/edm-desktop-base/src/view/grabber.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.37** `crates/edm-desktop-base/src/view/i18n.rs` lines 1-152 → `blood/edm-core/view/i18n.blood`. Write: `catalog`, `code`, `is_rtl`. Name already in Blood, compare: `set`, `of`. Tests: `the_guides_markdown_reads_as_a_page` in `crates/edm-desktop-base/src/view/help.rs`, `arabic_and_hebrew_read_right_to_left_with_their_own_forms` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `every_translation_is_the_catalogs_own` in `crates/edm-desktop-base/src/view/i18n/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.38** `crates/edm-desktop-base/src/view/i18n.rs` lines 153-190 → `blood/edm-core/view/i18n.blood`. Write: `direction`, `offered`, `chosen`, `every`. Name already in Blood, compare: `name_of`. Tests: `a_finish_and_a_failure_are_told_in_order_with_their_sounds` in `crates/edm-desktop-base/src/run/session/tests.rs`, `every_translation_is_the_catalogs_own` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `what_about_says_for_each_answer_of_the_check` in `crates/edm-desktop-base/tests/update_words.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.39** `crates/edm-desktop-base/src/view/i18n.rs` lines 191-273 → `blood/edm-core/view/i18n.blood`. Write: `system`, `resolve`, `record_missing`, `take_missing`. Name already in Blood, compare: `t`. Tests: `what_has_no_translation_is_recorded_only_when_asked` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `english_records_nothing_missing` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `a_locale_comes_to_one_of_dms_languages` in `crates/edm-desktop-base/src/view/i18n/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.40** `crates/edm-desktop-base/src/view/i18n.rs` lines 274-375 → `blood/edm-core/view/i18n.blood`. Write: `queue_named`, `next`. Name already in Blood, compare: `name`, `pieces`. Tests: `the_file_its_own_early_download_wrote_is_no_clash` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_video_site_page_in_a_playlist_is_hinted_by_its_title` in `crates/edm-desktop-base/src/view/file_info.rs`, `the_pages_title_goes_with_what_download_details_adds` in `crates/edm-desktop-base/src/view/file_info.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.41** `crates/edm-desktop-base/src/view/i18n.rs` lines 376-470 → `blood/edm-core/view/i18n.blood`. Write: `form`, `form_of`. Name already in Blood, compare: `tn`, `tf`, `fill`. Tests: `the_pages_title_goes_with_what_download_details_adds` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_count_takes_the_form_its_language_gives_it` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `arabic_and_hebrew_read_right_to_left_with_their_own_forms` in `crates/edm-desktop-base/src/view/i18n/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.42** `crates/edm-desktop-base/src/view/i18n.rs` lines 471-537 → `blood/edm-core/view/i18n.blood`. Write: `placeholders`, `naming`, `counting`, `counting_naming`. Name already in Blood, compare: `new`. Tests: `the_values_a_template_takes_are_listed_by_position` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `only_the_names_edm_gives_are_translated` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `a_sentence_is_english_for_scripts_and_translated_for_people` in `crates/edm-desktop-base/src/view/i18n/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.43** `crates/edm-desktop-base/src/view/i18n.rs` lines 538-606 → `blood/edm-core/view/i18n.blood`. Write: `worded`, `is_empty`. Name already in Blood, compare: `counted`, `shown`, `english`. Tests: `a_chip_says_the_class_and_container_over_the_size` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_search_finds_lines_of_the_guide_by_every_word_typed` in `crates/edm-desktop-base/src/view/help.rs`, `a_sign_in_is_taken_out_of_the_address_and_put_back` in `crates/edm-desktop-base/src/view/row_edits.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.44** `crates/edm-desktop-base/src/view/i18n.rs` lines 607-633 → `blood/edm-core/view/i18n.blood`. Write: `is_limiter`, `is_schedule_wait`. Name already in Blood, compare: `filled`. Tests: `the_pages_title_goes_with_what_download_details_adds` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_search_is_saved_only_with_a_name_and_a_page_and_keeps_what_it_saw` in `crates/edm-desktop-base/src/view/grabber.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.45** `crates/edm-desktop-base/src/view/links_import.rs` lines 1-120 → `blood/edm-core/view/links_import.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `is_html`, `is_image`, `visible`. Name already in Blood, compare: `open`. Tests: `pages_pictures_and_repeats_are_left_out_and_types_filter` in `crates/edm-desktop-base/src/view/links_import/tests.rs`, `only_these_types_go_by_the_servers_name_or_the_addresses` in `crates/edm-desktop-base/src/view/links_import/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.46** `crates/edm-desktop-base/src/view/links_import.rs` lines 121-189 → `blood/edm-core/view/links_import.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `is_html`, `is_image`, `visible`. Name already in Blood, compare: `open`. Tests: `pages_pictures_and_repeats_are_left_out_and_types_filter` in `crates/edm-desktop-base/src/view/links_import/tests.rs`, `only_these_types_go_by_the_servers_name_or_the_addresses` in `crates/edm-desktop-base/src/view/links_import/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.47** `crates/edm-desktop-base/src/view/links_import.rs` lines 190-257 → `blood/edm-core/view/links_import.blood`. Write: `chosen`, `untick_refused`. Name already in Blood, compare: `shown`, `folder_of`, `name_of`. Tests: `a_chip_says_the_class_and_container_over_the_size` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_finish_and_a_failure_are_told_in_order_with_their_sounds` in `crates/edm-desktop-base/src/run/session/tests.rs`, `what_about_says_for_each_answer_of_the_check` in `crates/edm-desktop-base/tests/update_words.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.48** `crates/edm-desktop-base/src/view/links_import.rs` lines 258-349 → `blood/edm-core/view/links_import.blood`. Write: `queue_or_main`, `added_words`. Name already in Blood, compare: `adds`. Tests: `the_preset_in_force_is_the_one_ticked` in `crates/edm-desktop-base/src/view/tray.rs`, `what_is_added_carries_the_page_and_says_how_many` in `crates/edm-desktop-base/src/view/links_import/tests.rs`, `a_batch_reaches_the_view_but_not_a_step` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.49** `crates/edm-desktop-base/src/view/options.rs` lines 1-142 → `blood/edm-core/view/options.blood`. Write: `sound_language_at`, `sound_language_of`, `on_metered_at`, `sound_words`. Tests: `a_sound_language_has_its_place_in_the_pop_up_and_back` in `crates/edm-desktop-base/src/view/options/tests.rs`, `on_a_metered_connection_has_its_place_in_the_pop_up` in `crates/edm-desktop-base/src/view/options/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.50** `crates/edm-desktop-base/src/view/options.rs` lines 143-247 → `blood/edm-core/view/options.blood`. Write: `tab_settings`. Tests: `on_a_metered_connection_has_its_place_in_the_pop_up` in `crates/edm-desktop-base/src/view/options/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.51** `crates/edm-desktop-base/src/view/options.rs` lines 248-339 → `blood/edm-core/view/options.blood`. Write: `changed_only`, `sites`. Name already in Blood, compare: `words`, `of`. Tests: `the_results_are_written_as_a_page_linking_to_their_pages` in `crates/edm-desktop-base/src/view/help.rs`, `a_chip_says_the_class_and_container_over_the_size` in `crates/edm-desktop-base/src/view/file_info.rs`, `a_search_finds_lines_of_the_guide_by_every_word_typed` in `crates/edm-desktop-base/src/view/help.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.52** `crates/edm-desktop-base/src/view/options.rs` lines 340-453 → `blood/edm-core/view/options.blood`. Write: `restore_defaults`, `ok`. Tests: `restore_defaults_puts_back_one_page_alone` in `crates/edm-desktop-base/src/view/options/tests.rs`, `restore_defaults_on_connectors_puts_back_videos_and_torrents` in `crates/edm-desktop-base/src/view/options/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.53** `crates/edm-desktop-base/src/view/options.rs` lines 454-497 → `blood/edm-core/view/options.blood`. Write: `proxy_refused`, `port_for_kind`. Tests: `a_kinds_usual_port_follows_the_kind_and_a_typed_one_stays` in `crates/edm-desktop-base/src/view/options/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.54** `crates/edm-desktop-base/src/view/programs.rs` lines 1-53 → `blood/edm-core/view/programs.blood`. Write: `open_question`. Name already in Blood, compare: `runs`, `plain`. Tests: `a_file_that_would_run_is_told_apart` in `crates/edm-desktop-base/src/view/programs.rs`, `a_sign_in_is_taken_out_of_the_address_and_put_back` in `crates/edm-desktop-base/src/view/row_edits.rs`, `the_session_ending_waits_for_edm_to_end_and_a_session_kept_ends_nothing` in `crates/edm-desktop-base/src/platform/signals/session_end.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.55** `crates/edm-desktop-base/src/view/progress.rs` lines 1-14 → `blood/edm-core/transfer/progress.blood`. Write: `percent_of`. Tests: `no_size_means_no_percentage_and_more_than_the_size_is_a_hundred` in `crates/edm-desktop-base/src/view/progress.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.56** `crates/edm-desktop-base/src/view/project.rs` lines 1-132 → `blood/edm-core/view/project.blood`. Write: `extension_browsers`, `update_words`, `guide_topics`, `task_guides`, `tips`. Tests: `every_task_guide_in_help_is_a_page_edm_carries` in `crates/edm-desktop-base/src/view/project.rs`, `the_update_check_is_said_with_the_version_running` in `crates/edm-desktop-base/src/view/project.rs`, `what_about_says_for_each_answer_of_the_check` in `crates/edm-desktop-base/tests/update_words.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.57** `crates/edm-desktop-base/src/view/project.rs` lines 133-183 → `blood/edm-core/view/project.blood`. Write: `report_a_problem`, `report_link`, `tell_a_friend`, `series_error`. Tests: `each_reason_a_series_cannot_be_made_is_said` in `crates/edm-desktop-base/src/view/project.rs`, `telling_a_friend_writes_an_email_and_sends_nothing` in `crates/edm-desktop-base/src/view/project.rs`, `a_problems_report_starts_a_new_issue_saying_the_version_system_and_language` in `crates/edm-desktop-base/src/view/project.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.58** `crates/edm-desktop-base/src/view/row_edits.rs` lines 1-101 → `blood/edm-core/view/row_edits.blood`. Write: `is_web_page`, `split_login`, `join_login`, `update_link`, `queue_chosen`. Tests: `a_sign_in_is_taken_out_of_the_address_and_put_back` in `crates/edm-desktop-base/src/view/row_edits.rs`, `only_a_web_address_is_opened_as_the_page_a_row_came_from` in `crates/edm-desktop-base/src/view/row_edits.rs`, `a_new_queue_name_wins_over_the_pick_and_nothing_is_nothing` in `crates/edm-desktop-base/src/view/row_edits.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.59** `crates/edm-desktop-base/src/view/row_edits.rs` lines 102-211 → `blood/edm-core/view/row_edits.blood`. Write: `carry`, `split_headers`. Name already in Blood, compare: `of`. Tests: `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.60** `crates/edm-desktop-base/src/view/row_edits.rs` lines 212-296 → `blood/edm-core/view/row_edits.blood`. Write: `join_headers`, `choose_files`, `choose_priorities`, `files_refusal`. Name already in Blood, compare: `keep_properties`. Tests: `the_queues_refusals_are_said_and_others_kept_as_they_are` in `crates/edm-desktop-base/src/view/row_edits.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.61** `crates/edm-desktop-base/src/view/row_edits.rs` lines 297-306 → `blood/edm-core/view/row_edits.blood`. Write: `priority_words`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.62** `crates/edm-desktop-base/src/view/rows.rs` lines 1-86 → `blood/edm-core/view/rows.blood`. Write: `stalled_said`, `status_of`, `set_retrying`, `retrying_any`. Name already in Blood, compare: `kind`. Tests: `what_a_row_says_of_retries_stalls_sign_ins_and_a_file_due_to_go` in `crates/edm-desktop-base/tests/rows_said.rs`, `only_downloading_waiting_or_sharing_keeps_a_windowless_phone_going` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `a_finish_and_a_failure_are_told_in_order_with_their_sounds` in `crates/edm-desktop-base/src/run/session/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.63** `crates/edm-desktop-base/src/view/rows.rs` lines 87-131 → `blood/edm-core/view/rows.blood`. Write: `next_try`, `set_swarms`, `swarm_of`, `set_limit_holds`, `set_held_by`. Uses: clock. Tests: `a_row_held_for_a_metered_connection_or_a_low_battery_says_why` in `crates/edm-desktop-base/src/view/rows/tests.rs`, `a_metered_connection_holds_the_downloads_until_it_ends` in `crates/edm-desktop-base/src/run/session/tests.rs`, `wifi_only_holds_a_phones_downloads_off_wifi` in `crates/edm-desktop-base/src/run/session/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.64** `crates/edm-desktop-base/src/view/rows.rs` lines 132-175 → `blood/edm-core/view/rows.blood`. Write: `held_now`, `set_hold_times`, `retrying`, `failure_as_said`, `whole_percent`. Tests: `a_held_row_says_until_when` in `crates/edm-desktop-base/src/view/rows/tests.rs`, `a_row_held_for_a_metered_connection_or_a_low_battery_says_why` in `crates/edm-desktop-base/src/view/rows/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.65** `crates/edm-desktop-base/src/view/rows.rs` lines 176-234 → `blood/edm-core/view/rows.blood`. Write: `firewall_may_ask`, `status_in_english`, `status_in`, `note_in`. Name already in Blood, compare: `folder_of`. Tests: `a_metered_connection_holds_the_downloads_until_it_ends` in `crates/edm-desktop-base/src/run/session/tests.rs`, `wifi_only_holds_a_phones_downloads_off_wifi` in `crates/edm-desktop-base/src/run/session/tests.rs`, `the_folder_every_link_goes_to_is_the_choice_made` in `crates/edm-desktop-base/src/view/links_import/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.66** `crates/edm-desktop-base/src/view/rows.rs` lines 235-325 → `blood/edm-core/view/rows.blood`. Write: `state_in`, `running_in`. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.67** `crates/edm-desktop-base/src/view/rows.rs` lines 326-433 → `blood/edm-core/view/rows.blood`. Write: `paused_in`, `disguise_words`, `completed_in`. Uses: clock. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.68** `crates/edm-desktop-base/src/view/rows.rs` lines 434-514 → `blood/edm-core/view/rows.blood`. Write: `short_failure`, `failed_in`, `sentence`, `going_into`, `needs_sign_in`. Tests: `an_unfinished_download_is_asked_about_by_name_keep_first` in `crates/edm-desktop-base/src/view/asks.rs`, `finished_files_offer_to_go_too_and_say_what_happens_to_them` in `crates/edm-desktop-base/src/view/asks.rs`, `exit_says_what_runs_and_what_waits_and_stays_once_all_have_finished` in `crates/edm-desktop-base/src/view/asks.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.69** `crates/edm-desktop-base/src/view/rows.rs` lines 515-598 → `blood/edm-core/view/rows.blood`. Write: `size_of`, `shown_size`, `gone`, `look_for`, `set_looked`. Tests: `a_missing_file_is_said_from_the_last_look_not_the_disk` in `crates/edm-desktop-base/src/view/rows/tests.rs`, `an_entry_for_a_program_that_is_gone_is_rewritten_when_this_copy_may_claim_it` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `unregister_removes_only_this_copys_entry_or_a_dead_one` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.70** `crates/edm-desktop-base/src/view/rows.rs` lines 599-653 → `blood/edm-core/view/rows.blood`. Write: `retrying`, `gone`, `set_superseded`. Name already in Blood, compare: `plays`, `resume_word`. Tests: `resume_says_retry_for_failures_and_start_now_for_held_rows` in `crates/edm-desktop-base/src/view/rows/tests.rs`, `a_file_written_again_by_a_later_row_is_that_rows` in `crates/edm-desktop-base/src/view/rows/tests.rs`, `an_entry_for_a_program_that_is_gone_is_rewritten_when_this_copy_may_claim_it` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.71** `crates/edm-desktop-base/src/view/rows.rs` lines 654-681 → `blood/edm-core/view/rows.blood`. Write: `empty_words`. Tests: `an_empty_list_offers_the_next_step_only_while_nothing_is_listed` in `crates/edm-desktop-base/src/view/rows/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.72** `crates/edm-desktop-base/src/view/save_to.rs` lines 1-147 → `blood/edm-core/view/save_to.blood`. Write: `save_dir`, `ready`, `made`. Name already in Blood, compare: `folder_of`. Uses: files. Tests: `a_queue_without_hours_follows_the_main_queues_and_a_bad_time_is_said` in `crates/edm-desktop-base/src/view/scheduler.rs`, `each_to_its_category_unless_one_folder_or_category_is_chosen` in `crates/edm-desktop-base/src/view/save_to/tests.rs`, `the_folder_every_link_goes_to_is_the_choice_made` in `crates/edm-desktop-base/src/view/links_import/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.73** `crates/edm-desktop-base/src/view/scheduler.rs` lines 1-157 → `blood/edm-core/view/scheduler.blood`. Write: `load`, `store`, `problem`, `schedule_problem`. Name already in Blood, compare: `new`. Tests: `a_queue_without_hours_follows_the_main_queues_and_a_bad_time_is_said` in `crates/edm-desktop-base/src/view/scheduler.rs`, `the_session_ending_waits_for_edm_to_end_and_a_session_kept_ends_nothing` in `crates/edm-desktop-base/src/platform/signals/session_end.rs`, `a_refusal_is_told_whenever_it_comes_without_holding_the_caller` in `crates/edm-desktop-base/src/platform/power/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.74** `crates/edm-desktop-base/src/view/scheduler.rs` lines 158-206 → `blood/edm-core/view/scheduler.blood`. Write: `slow_hours_problem`, `time_parts`, `time_of`, `hour_choices`, `minute_choices`. Tests: `times_and_dates_are_made_of_choices_that_cannot_be_wrong` in `crates/edm-desktop-base/src/view/scheduler.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.75** `crates/edm-desktop-base/src/view/scheduler.rs` lines 207-231 → `blood/edm-core/view/scheduler.blood`. Write: `date_parts`, `date_of`. Name already in Blood, compare: `today`. Tests: `times_and_dates_are_made_of_choices_that_cannot_be_wrong` in `crates/edm-desktop-base/src/view/scheduler.rs`, `a_closed_schedule_opens_later_today_or_on_its_next_day` in `crates/edm-desktop-base/src/view/held.rs`, `a_sorted_list_is_grouped_by_what_it_is_sorted_by` in `crates/edm-desktop-base/src/view/columns/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.76** `crates/edm-desktop-base/src/view/selection.rs` lines 1-84 → `blood/edm-core/view/selection.blood`. Write: `stepped`. Tests: `the_arrow_keys_move_the_selection_and_shift_extends_it` in `crates/edm-desktop-base/src/view/selection.rs`, `an_empty_list_keeps_the_selection_as_it_was` in `crates/edm-desktop-base/src/view/selection.rs`, `shift_up_selects_the_run_back_to_where_it_started` in `crates/edm-desktop-base/src/view/selection.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.77** `crates/edm-desktop-base/src/view/statistics.rs` lines 1-158 → `blood/edm-core/view/statistics.blood`. Write: `busiest_day`, `size_of`, `largest_first`. Name already in Blood, compare: `of`, `now`. Tests: `by_day_holds_the_last_thirty_days_oldest_first` in `crates/edm-desktop-base/src/view/statistics/tests.rs`, `nothing_finished_is_all_nothing` in `crates/edm-desktop-base/src/view/statistics/tests.rs`, `an_estimated_size_is_shown_as_about` in `crates/edm-desktop-base/src/view/rows/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.78** `crates/edm-desktop-base/src/view/statistics.rs` lines 159-229 → `blood/edm-core/view/statistics.blood`. Write: `kind_name`, `day_words`, `average`. Name already in Blood, compare: `fraction`, `sample`. Tests: `a_day_is_said_as_the_list_says_one` in `crates/edm-desktop-base/src/view/statistics/tests.rs`, `the_speeds_seen_average_over_the_time_something_ran` in `crates/edm-desktop-base/src/view/statistics/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.79** `crates/edm-desktop-base/src/view/statistics.rs` lines 230-238 → `blood/edm-core/view/statistics.blood`. Write: `best`. Tests: `the_ticked_videos_are_added_at_the_quality_with_the_page_as_referer` in `crates/edm-desktop-base/src/view/file_info.rs`, `the_speeds_seen_average_over_the_time_something_ran` in `crates/edm-desktop-base/src/view/statistics/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.80** `crates/edm-desktop-base/src/view/toolbar.rs` lines 1-51 → `blood/edm-core/view/toolbar.blood`. Name already in Blood, compare: `named`, `name`. Tests: `a_style_is_saved_by_its_name_and_read_back` in `crates/edm-desktop-base/src/view/toolbar.rs`, `the_file_its_own_early_download_wrote_is_no_clash` in `crates/edm-desktop-base/src/view/file_info.rs`, `an_unfinished_download_is_asked_about_by_name_keep_first` in `crates/edm-desktop-base/src/view/asks.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.81** `crates/edm-desktop-base/src/view/tray.rs` lines 1-91 → `blood/edm-core/view/tray.blood`. Write: `shows_window`, `menu_words`, `activity`. Name already in Blood, compare: `ticked`, `words`. Tests: `nothing_running_says_nothing_and_a_download_is_counted` in `crates/edm-desktop-base/src/view/tray.rs`, `adding_from_the_tray_brings_the_window_forward` in `crates/edm-desktop-base/src/view/tray.rs`, `the_preset_in_force_is_the_one_ticked` in `crates/edm-desktop-base/src/view/tray.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E3.82** `crates/edm-desktop-base/src/view/tray.rs` lines 92-132 → `blood/edm-core/view/tray.blood`. Write: `unavailable`, `minimize_is_ignored`, `host_showing`, `keep_registered`. Tests: `tiling_desktops_have_no_minimize_and_others_do` in `crates/edm-desktop-base/src/view/tray.rs`, `nothing_running_says_nothing_and_a_download_is_counted` in `crates/edm-desktop-base/src/view/tray.rs`, `a_phone_that_cannot_be_asked_does_not_lock_the_person_out` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines

#### Steps of E4. The program's own rules

- [!] **E4.01** `crates/edm-shell/src/app/commands/verbs.rs` lines 1-154 → `blood/edm-core/shell/commands_verbs.blood`. Write: `is_verb`, `verb`, `when_done`, `when_done_command`. Tests: `is_verb_names_exactly_what_verb_carries_out` in `crates/edm-shell/src/app/commands/tests.rs`, `each_when_done_has_its_command_and_back` in `crates/edm-shell/src/app/commands/tests.rs`, `the_when_done_commands_name_their_choice` in `crates/edm-shell/src/app/commands/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.02** `crates/edm-shell/src/app/commands/verbs.rs` lines 155-204 → `blood/edm-core/shell/commands_verbs.blood`. Write: `remembered_limit`, `limited`, `recheck`. Tests: `the_speed_commands_ask_for_their_limit_and_keep_the_last` in `crates/edm-shell/src/app/commands/tests.rs`, `limit_speed_comes_back_at_the_limit_in_force_else_the_last_one_else_512` in `crates/edm-shell/src/app/commands/tests.rs`, `a_change_of_the_read_timeout_puts_a_new_client_in_force` in `crates/edm-shell/tests/shell_cover.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.03** `crates/edm-shell/src/app/links.rs` lines 1-122 → `blood/edm-core/shell/links.blood`. Write: `looks_downloadable`, `two_addresses`, `sentence_trimmed`. Name already in Blood, compare: `links_in`. Tests: `two_links_pasted_into_one_field_are_seen` in `crates/edm-shell/src/app/links.rs`, `ftps_and_the_webdav_schemes_are_found_in_pasted_text` in `crates/edm-shell/src/app/links.rs`, `every_asker_says_what_it_says_about_every_scheme` in `crates/edm-shell/src/shell/args/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.04** `crates/edm-shell/src/app/links.rs` lines 123-233 → `blood/edm-core/shell/links.blood`. Write: `address_in`, `links_at`. Uses: files. Tests: `an_address_after_a_bracket_ends_where_that_bracket_closes` in `crates/edm-shell/src/app/links.rs`, `a_dropped_address_a_plist_and_files_with_no_link_line_are_read` in `crates/edm-shell/src/app/links.rs`, `a_browser_dragged_url_is_read_from_its_path_when_bytes_cannot_be_read` in `crates/edm-shell/src/app/links.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.05** `crates/edm-shell/src/app/links.rs` lines 234-327 → `blood/edm-core/shell/links.blood`. Write: `links_in_file`, `turn_unread`. Name already in Blood, compare: `turn`. Uses: clock. Tests: `turned_on_unread_the_first_look_that_reads_seeds_the_watch` in `crates/edm-shell/src/app/links.rs`, `the_watch_offers_what_is_new_once_and_nothing_copied_before` in `crates/edm-shell/src/app/links.rs`, `a_dropped_address_a_plist_and_files_with_no_link_line_are_read` in `crates/edm-shell/src/app/links.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.06** `crates/edm-shell/src/app/links.rs` lines 328-419 → `blood/edm-core/shell/links.blood`. Write: `dismiss_all`, `clipboard_offer`, `name_in_address`, `looks_like_page`. Name already in Blood, compare: `look`. Uses: clock. Tests: `the_watch_offers_what_is_new_once_and_nothing_copied_before` in `crates/edm-shell/src/app/links.rs`, `a_link_is_a_page_by_its_address_until_its_server_says` in `crates/edm-shell/src/app/links.rs`, `turned_on_unread_the_first_look_that_reads_seeds_the_watch` in `crates/edm-shell/src/app/links.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.07** `crates/edm-shell/src/app/links.rs` lines 420-448 → `blood/edm-core/shell/links.blood`. Write: `is_picture`, `wanted_types`, `of_wanted_type`. Tests: `a_types_filter_names_extensions_and_none_is_every_type` in `crates/edm-shell/src/app/links.rs`, `a_link_is_a_page_by_its_address_until_its_server_says` in `crates/edm-shell/src/app/links.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.08** `crates/edm-shell/src/app/update.rs` lines 1-98 → `blood/edm-core/shell/update.blood`. Write: `notes_in`, `signature_at`, `signed_by`, `fetch_manifest`. Uses: network. Tests: `a_signature_is_checked_against_exactly_the_bytes_and_a_whole_key` in `crates/edm-shell/src/app/update/tests.rs`, `a_releases_notes_are_followed_only_to_the_projects_own_page` in `crates/edm-shell/src/app/update/tests.rs`, `a_manifest_signed_by_the_projects_key_is_believed` in `crates/edm-shell/src/app/update/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.09** `crates/edm-shell/src/app/update.rs` lines 99-196 → `blood/edm-core/shell/update.blood`. Write: `fetch_manifest_asked`, `newer`, `digest_in`, `version_in`. Uses: network. Tests: `a_later_version_is_newer_and_the_same_one_is_not` in `crates/edm-shell/src/app/update/tests.rs`, `a_manifest_that_does_not_read_offers_nothing` in `crates/edm-shell/tests/update.rs`, `newer_rules_are_kept_and_older_or_equal_ones_are_not` in `crates/edm-shell/src/app/update/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.10** `crates/edm-shell/src/app/update.rs` lines 298-399 → `blood/edm-core/shell/update.blood`. Write: `fetch_rules_asked`, `due`, `weekly`. Name already in Blood, compare: `check`. Uses: network. Tests: `a_stream_a_turned_away_page_and_a_missing_file_are_each_told_as_such` in `crates/edm-shell/src/app/lookups/tests.rs`, `an_arm64_windows_is_offered_the_arm64_installer` in `crates/edm-shell/src/app/update/tests.rs`, `an_update_check_the_way_out_refuses_fails_with_why` in `crates/edm-shell/src/app/update/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.11** `crates/edm-shell/src/shell/args.rs` lines 1-97 → `blood/edm-core/shell/shell_args.blood`. Write: `browser_launch`, `launcher_known`, `launcher_known_in`, `is_host_manifest`, `args`. Tests: `each_browser_is_recognised_by_what_it_actually_passes` in `crates/edm-shell/src/shell/tests.rs`, `the_host_is_started_for_an_extension_edm_knows_and_no_other` in `crates/edm-shell/src/shell/tests.rs`, `a_link_or_a_name_never_makes_a_launch_the_browsers` in `crates/edm-shell/src/shell/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.12** `crates/edm-shell/src/shell/args.rs` lines 98-166 → `blood/edm-core/shell/shell_args.blood`. Write: `one_link_launch`, `launched_at_login`, `is_link`, `local_torrent`. Tests: `only_links_are_taken_from_the_command_line` in `crates/edm-shell/src/shell/tests.rs`, `a_magnet_launch_is_one_link_whatever_follows_it` in `crates/edm-shell/src/shell/tests.rs`, `every_asker_says_what_it_says_about_every_scheme` in `crates/edm-shell/src/shell/args/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.13** `crates/edm-shell/src/shell/args.rs` lines 167-287 → `blood/edm-core/shell/shell_args.blood`. Write: `orders`. Tests: `a_relative_save_folder_is_the_callers_and_never_kept_relative` in `crates/edm-shell/src/shell/tests.rs`, `only_links_are_taken_from_the_command_line` in `crates/edm-shell/src/shell/tests.rs`, `a_torrent_on_this_computer_is_taken_by_path_or_file_address` in `crates/edm-shell/src/shell/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E4.14** `crates/edm-shell/src/shell/args.rs` lines 288-343 → `blood/edm-core/shell/shell_args.blood`. Write: `switches_after`, `full_folder`, `unrecognised`. Tests: `a_mistyped_command_is_found_and_real_arguments_are_not` in `crates/edm-shell/src/shell/tests.rs`, `new_download_is_read_and_left_for_the_window_that_opens_add_url` in `crates/edm-shell/src/shell/tests.rs`, `quiet_asks_nothing_for_the_links_after_it` in `crates/edm-shell/src/shell/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines

#### Steps of E5. The engine's rules

- [!] **E5.01** `crates/edm-core/src/category.rs` lines 1-152 → `blood/edm-core/files/category.blood`. Name already in Blood, compare: `folder`, `classify`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_caches_nothing_reads_any_more_go_and_a_persons_file_stays` in `crates/edm-core/src/paths.rs`, `a_bin_file_is_other_unless_its_name_says_it_installs` in `crates/edm-core/src/category/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.02** `crates/edm-core/src/category.rs` lines 153-247 → `blood/edm-core/files/category.blood`. Write: `classify_in_rust`, `by_name_in_rust`. Name already in Blood, compare: `by_name`, `extension_of`, `takes`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_category_a_person_made_takes_its_types_from_its_sites` in `crates/edm-core/src/category/tests.rs`, `a_webm_picture_no_mp4_holds_is_taken_only_beside_a_sound_matroska_holds` in `crates/edm-core/src/dash/codecs/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.03** `crates/edm-core/src/category.rs` lines 248-334 → `blood/edm-core/files/category.blood`. Write: `one_folder_in_rust`, `portable_folder_in_rust`. Name already in Blood, compare: `one_folder`, `portable_folder`, `host_of`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_folder_name_windows_cannot_make_is_refused_everywhere` in `crates/edm-core/src/category/tests.rs`, `a_folder_name_is_judged_as_it_is_used` in `crates/edm-core/src/category/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.04** `crates/edm-core/src/category.rs` lines 349-388 → `blood/edm-core/files/category.blood`. Name already in Blood, compare: `custom_for`, `place`, `destination`. Tests: `a_folder_name_windows_cannot_make_is_refused_everywhere` in `crates/edm-core/src/category/tests.rs`, `a_made_category_comes_before_the_built_in_kinds_and_stays_one_folder` in `crates/edm-core/src/category/tests.rs`, `sorting_off_leaves_everything_in_one_folder` in `crates/edm-core/src/category/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.05** `crates/edm-core/src/checksum.rs` lines 1-131 → `blood/edm-core/files/checksum.blood`. Write: `parse_in_rust`. Name already in Blood, compare: `from_digest_length`, `name`, `parse`, `digest`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `an_honest_host_is_shown_as_written` in `crates/edm-core/src/lookalike.rs`, `the_mark_names_the_internet_zone_and_no_sign_in` in `crates/edm-core/src/motw.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.06** `crates/edm-core/src/checksum.rs` lines 132-220 → `blood/edm-core/files/checksum.blood`. Write: `digest_until`, `digest_blocking`. Name already in Blood, compare: `verify`. Uses: files. Tests: `a_cancel_stops_the_digest_of_a_large_file` in `crates/edm-core/src/checksum/tests.rs`, `a_file_hashes_to_the_published_value` in `crates/edm-core/src/checksum/tests.rs`, `a_file_that_does_not_match_says_both_values` in `crates/edm-core/src/checksum/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.07** `crates/edm-core/src/checksum.rs` lines 221-313 → `blood/edm-core/files/checksum.blood`. Write: `header_digest_in_rust`. Name already in Blood, compare: `from_headers`, `header_digest`. Uses: network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_digest_header_of_each_kind_is_read` in `crates/edm-core/src/checksum/tests.rs`, `the_strongest_digest_offered_is_taken` in `crates/edm-core/src/checksum/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.08** `crates/edm-core/src/checksum.rs` lines 314-411 → `blood/edm-core/files/checksum.blood`. Name already in Blood, compare: `listed_for`. Tests: `a_checksum_file_gives_the_digest_it_lists_for_this_file` in `crates/edm-core/src/checksum/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.09** `crates/edm-core/src/clicknload.rs` lines 1-141 → `blood/edm-core/net/clicknload.blood`. Write: `offer`, `key_of_in_rust`. Name already in Blood, compare: `form_fields`, `links_in`, `key_of`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `encrypted_links_are_read_with_the_key_the_page_sent` in `crates/edm-core/src/clicknload/tests.rs`, `a_plus_a_form_read_as_a_space_is_put_back` in `crates/edm-core/src/clicknload/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [ ] **E5.10** **Needs P1.** `crates/edm-core/src/clicknload.rs` lines 142-182 → `blood/edm-core/net/clicknload.blood`. Write: `decrypt`. Tests: `a_segment_survives_being_encrypted_and_decrypted` in `crates/edm-core/src/stream/tests.rs`, `a_key_of_the_wrong_length_is_refused` in `crates/edm-core/src/stream/tests.rs`, `an_encrypted_playlist_is_decrypted_segment_by_segment` in `crates/edm-core/tests/hls.rs`.
- [!] **E5.11** `crates/edm-core/src/disguise.rs` lines 1-91 → `blood/edm-core/files/disguise.blood`. Write: `disguised_in_rust`, `of_file`. Name already in Blood, compare: `program_in`, `disguised`. Uses: files. Tests: `a_program_named_as_a_picture_or_document_is_found` in `crates/edm-core/src/disguise.rs`, `what_its_name_says_is_left_alone` in `crates/edm-core/src/disguise.rs`, `the_finished_file_is_read_from_its_first_bytes` in `crates/edm-core/src/disguise.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.12** `crates/edm-core/src/engine_config.rs` lines 1-120 → `blood/edm-core/files/engine_config.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `configure`, `trust_bench_ca`, `trust_chosen_root`, `check_chosen_root`, `use_bench_dns`. Uses: files. Tests: `a_chosen_certificate_is_checked_before_it_is_kept` in `crates/edm-core/src/engine_config.rs`, `configure_puts_each_part_in_force_and_the_default_takes_it_back` in `crates/edm-core/tests/engine_config.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.13** `crates/edm-core/src/engine_config.rs` lines 121-165 → `blood/edm-core/files/engine_config.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `configure`, `trust_bench_ca`, `trust_chosen_root`, `check_chosen_root`, `use_bench_dns`. Uses: files. Tests: `a_chosen_certificate_is_checked_before_it_is_kept` in `crates/edm-core/src/engine_config.rs`, `configure_puts_each_part_in_force_and_the_default_takes_it_back` in `crates/edm-core/tests/engine_config.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.14** `crates/edm-core/src/engine_config.rs` lines 166-179 → `blood/edm-core/files/engine_config.blood`. Write: `bench_dns`, `trust_file`. Uses: files. Tests: `a_file_missing_or_with_no_certificate_is_refused_with_its_path` in `crates/edm-core/src/engine_config.rs`, `the_bench_dns_server_is_an_address_and_a_port` in `crates/edm-core/src/engine_config.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.15** `crates/edm-core/src/files.rs` lines 1-96 → `blood/edm-core/files/files.blood`. Write: `write_atomic`, `write_atomic_with`, `write_atomic_unsynced`, `replace`, `plain_path`. Uses: files. Tests: `dms_files_are_readable_by_this_account_alone` in `crates/edm-core/src/tests.rs`, `a_windows_long_path_reads_as_a_plain_one` in `crates/edm-core/src/tests.rs`, `writes_to_one_file_at_once_all_succeed` in `crates/edm-core/src/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.16** `crates/edm-core/src/finish_trace.rs` lines 1-49 → `blood/edm-core/files/finish_trace.blood`. Name already in Blood, compare: `file`, `on`, `mark`. Uses: files, clock. Tests: `a_finished_file_on_macos_carries_the_quarantine_attribute` in `crates/edm-core/src/motw.rs`, `the_mark_names_the_internet_zone_and_no_sign_in` in `crates/edm-core/src/motw.rs`, `a_finished_file_on_windows_carries_the_mark` in `crates/edm-core/src/motw.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.17** `crates/edm-core/src/folders.rs` lines 1-80 → `blood/edm-core/files/folders.blood`. Write: `process`, `downloads`, `local_data`. Name already in Blood, compare: `set`, `home`. Tests: `a_finished_file_on_macos_carries_the_quarantine_attribute` in `crates/edm-core/src/motw.rs`, `the_queue_companions_sit_beside_the_queue_file_under_their_old_names` in `crates/edm-core/src/paths.rs`, `the_home_an_app_from_before_the_rename_kept_is_moved_into_place` in `crates/edm-core/src/paths.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.18** `crates/edm-core/src/folders.rs` lines 81-108 → `blood/edm-core/files/folders.blood`. Write: `home_variable`, `home_variable_in`, `home_or_profile`, `home_or_profile_in`, `xdg_config`. Tests: `the_home_variable_is_home_then_windows_profile` in `crates/edm-core/src/folders/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.19** `crates/edm-core/src/folders.rs` lines 109-143 → `blood/edm-core/files/folders.blood`. Write: `xdg_config_in`, `xdg_data`, `xdg_data_in`, `launch_agents`, `launch_agents_in`. Tests: `linux_settings_are_in_xdg_config_home_else_under_home` in `crates/edm-core/src/folders/tests.rs`, `linux_data_is_the_persons_first_then_the_systems` in `crates/edm-core/src/folders/tests.rs`, `macos_launch_agents_and_application_support_are_under_home` in `crates/edm-core/src/folders/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.20** `crates/edm-core/src/folders.rs` lines 144-174 → `blood/edm-core/files/folders.blood`. Write: `application_support`, `windows_programs`, `windows_programs_in`, `inside`. Uses: files. Tests: `a_public_link_does_not_lead_into_the_home_network` in `crates/edm-core/src/connectors/resolved/tests.rs`, `segments_that_cannot_be_gathered_are_left_for_the_ordinary_join` in `crates/edm-core/src/download/hls/coverage_tests.rs`, `a_disk_that_keeps_up_never_has_its_writers_held_back` in `crates/edm-core/src/download/ranged/disk/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.21** `crates/edm-core/src/folders/phone.rs` lines 1-53 → `blood/edm-core/files/folders_phone.blood`. Write: `set_phone_folders`, `downloads`. Name already in Blood, compare: `given`, `home`. Tests: `the_folders_given_are_answered_and_a_relative_one_is_none` in `crates/edm-core/src/folders/phone.rs`, `linux_settings_are_in_xdg_config_home_else_under_home` in `crates/edm-core/src/folders/tests.rs`, `linux_data_is_the_persons_first_then_the_systems` in `crates/edm-core/src/folders/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.22** `crates/edm-core/src/folders/publish.rs` lines 1-117 → `blood/edm-core/files/folders_publish.blood`. Write: `set_publisher`, `publisher`, `published`, `published_folder`, `every_file`. Uses: files. Tests: `a_finished_folder_is_published_file_by_file` in `crates/edm-core/src/folders/publish.rs`, `a_finished_file_is_where_the_publisher_put_it_or_kept_with_why` in `crates/edm-core/src/folders/publish.rs`, `the_last_publisher_handed_in_is_kept` in `crates/edm-core/src/folders/publish.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.23** `crates/edm-core/src/folders/publish.rs` lines 118-130 → `blood/edm-core/files/folders_publish.blood`. Write: `remove_empty`. Uses: files. No Rust test found: write one from what the code says.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.24** `crates/edm-core/src/heavy.rs` lines 1-112 → `blood/edm-core/files/heavy.blood`. Write: `at_once`, `try_turn`, `stopped`. Name already in Blood, compare: `turn`, `run`. Tests: `a_turn_waits_for_one_given_back` in `crates/edm-core/src/heavy.rs`, `at_least_one_runs_at_a_time` in `crates/edm-core/src/heavy.rs`, `only_a_cancel_stops_the_work` in `crates/edm-core/src/heavy.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.25** `crates/edm-core/src/metalink.rs` lines 1-68 → `blood/edm-core/files/metalink.blood`. Write: `is_metalink_in_rust`. Name already in Blood, compare: `is_metalink`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_url_or_a_content_type_can_say_it_is_a_mirror_list` in `crates/edm-core/src/metalink/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.26** `crates/edm-core/src/metalink.rs` lines 69-223 → `blood/edm-core/files/metalink.blood`. Name already in Blood, compare: `parse`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_mark_names_the_internet_zone_and_no_sign_in` in `crates/edm-core/src/motw.rs`, `sha1_and_crc32_are_known_by_their_length_and_checked` in `crates/edm-core/src/checksum/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.27** `crates/edm-core/src/metalink.rs` lines 224-259 → `blood/edm-core/files/metalink.blood`. Write: `local_name_in_rust`, `rank_from`. Name already in Blood, compare: `local_name`, `attribute`, `rank_of`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_mark_names_the_internet_zone_and_no_sign_in` in `crates/edm-core/src/motw.rs`, `a_name_cannot_walk_out_of_the_download_folder` in `crates/edm-core/src/metalink/tests.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.28** `crates/edm-core/src/metalink.rs` lines 260-276 → `blood/edm-core/files/metalink.blood`. Write: `rank_from_in_rust`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.29** `crates/edm-core/src/motw.rs` lines 1-81 → `blood/edm-core/files/motw.blood`. Write: `quarantine_text_in_rust`. Name already in Blood, compare: `zone_text`, `plain`, `quarantine_text`, `mark`. Uses: files, clock. Tests: `the_mark_names_the_internet_zone_and_no_sign_in` in `crates/edm-core/src/motw.rs`, `a_finished_file_on_macos_carries_the_quarantine_attribute` in `crates/edm-core/src/motw.rs`, `a_finished_file_on_windows_carries_the_mark` in `crates/edm-core/src/motw.rs`.
  blocked: code migration step; move Rust file to blood/ per step guidelines
- [!] **E5.30** `crates/edm-core/src/motw.rs` lines 82-106 → `blood/edm-core/files/motw.blood`. Write: `set_quarantine`. Uses: C. No Rust test found: write one from what the code says.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:b0e5ee4fb65cc228a5284861b2ec52d948e0797f2f01d5e3a78a02a71b7e424e -->

  blocked: the Blood engine already invokes macOS `xattr` from its effects layer. Direct-call equivalence and the actual quarantine attribute need a macOS test; this Linux sandbox cannot verify them.

<!-- /coderabbit-ai-generated:v1 -->
- [!] **E5.31** `crates/edm-core/src/naming.rs` lines 1-115 → `blood/edm-core/files/naming.blood`. Write: `is_meaningless_in_rust`. Name already in Blood, compare: `is_meaningless`, `is_uuid`, `title_name`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `nasa_is_not_meaningless` in `crates/edm-core/src/naming/tests.rs`, `gifpaiwya_is_meaningless` in `crates/edm-core/src/naming/tests.rs`.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:64b6df614de22cd8c03934b1e521a85c22f7540e996ddc909ca3d3d30b21d7d2 -->

  blocked: Blood already implements this rule as `is_meaningless`; its Rust-derived boundary tests pass. The requested direct Rust-versus-Blood parity check remains unrun because this migration's instructions exclude Rust builds.

<!-- /coderabbit-ai-generated:v1 -->
- [!] **E5.32** `crates/edm-core/src/naming.rs` lines 116-229 → `blood/edm-core/files/naming.blood`. Write: `title_name_in_rust`. Name already in Blood, compare: `choose`, `last_path_segment`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `empty_title_gives_none` in `crates/edm-core/src/naming/tests.rs`, `header_name_beats_everything` in `crates/edm-core/src/naming/tests.rs`.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:f2f2647228fa171d65294d7a42571d259184833e231a09b02369697a261c9801 -->

  blocked: Blood already implements these rules as `title_name`, `choose` and `last_path_segment`; Rust-derived boundary tests pass. Direct Rust-versus-Blood parity remains unrun because this migration's instructions exclude Rust builds.

<!-- /coderabbit-ai-generated:v1 -->
- [!] **E5.33** `crates/edm-core/src/network_allowance.rs` lines 1-47 → `blood/edm-core/files/network_allowance.blood`. Write: `set_allowance`. Name already in Blood, compare: `count`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `writes_to_one_file_at_once_all_succeed` in `crates/edm-core/src/tests.rs`, `a_network_whose_allowance_is_spent_takes_no_connections_until_its_period_ends` in `crates/edm-core/src/network_allowance/tests.rs`.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:1b278c5abc18a0d68ea7aec1764d9c7923fbc0cd9a2243bc7f607dad57d9fadf -->

  blocked: `blood/edm-core/queue/network_allowance.blood` now has independently tested per-network meters. The engine still needs to own them and apply their waits when multi-network routing is implemented; direct Rust parity is also unrun.

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d2d7c1ef2898bef6250ba755676ca3cf75a5534e6ccbeaba0ed5cd657b815141 -->

- [ ] **E5.34** **Needs K1, K2.** `crates/edm-core/src/pagemedia.rs` lines 1-90 → `blood/edm-core/files/pagemedia.blood`. Write: `card_at`, `download_from`. Name already in Blood, compare: `asked`. Uses: network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_browsers_name_told_too_many_requests_is_asked_again_by_dms_own_once` in `crates/edm-core/tests/browser_agent_limited.rs`, `a_folder_name_cannot_escape_the_download_folder` in `crates/edm-core/src/category/tests.rs`.

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:1542e91007c9cf9f4e6b580eef28704099fa638879e34642326db9b4ca8cd8c6 -->

- [!] **E5.35** `crates/edm-core/src/paths.rs` lines 1-46 → `blood/edm-engine/edm/engine/engine_home.blood`. Write: `adopt_old_home`. Uses: files. Tests: `the_home_an_app_from_before_the_rename_kept_is_moved_into_place` in `crates/edm-core/src/paths.rs`, `a_home_already_there_is_kept_and_the_old_one_left_alone` in `crates/edm-core/src/paths.rs`. Blood helper and fixture tests are in place. Startup use waits on Phase 7.3: back up a copy and use the same lock as Rust.

<!-- /coderabbit-ai-generated:v1 -->
- [ ] **E5.36** `crates/edm-core/src/paths.rs` lines 47-195 → `blood/edm-core/files/paths.blood`. Write: `drop_old_caches`. Uses: files. Tests: `the_caches_nothing_reads_any_more_go_and_a_persons_file_stays` in `crates/edm-core/src/paths.rs`.
- [ ] **E5.37** `crates/edm-core/src/paths.rs` lines 196-221 → `blood/edm-core/files/paths.blood`. Name already in Blood, compare: `journal`, `secrets`, `quota`, `recheck_at`, `unreadable`. Tests: `the_queue_companions_sit_beside_the_queue_file_under_their_old_names` in `crates/edm-core/src/paths.rs`, `the_queue_and_its_secrets_stay_bare_lists_and_read_back_the_same_rows` in `crates/edm-core/src/queue/journal/tests.rs`, `a_file_of_secrets_that_cannot_be_read_is_kept_aside_not_deleted_by_the_next_save` in `crates/edm-core/tests/queue.rs`.
- [ ] **E5.38** `crates/edm-core/src/plan.rs` lines 1-117 → `blood/edm-core/transfer/plan.blood`. Name already in Blood, compare: `span`, `cursor`, `finished`, `slices_for`, `plan`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `an_honest_host_is_shown_as_written` in `crates/edm-core/src/lookalike.rs`, `covers_every_byte_when_the_size_does_not_divide_evenly` in `crates/edm-core/src/plan/tests.rs`.
- [ ] **E5.39** `crates/edm-core/src/plan.rs` lines 118-230 → `blood/edm-core/transfer/plan.blood`. Write: `plan_in_rust`, `covers_exactly`. Name already in Blood, compare: `range_end`, `ranges`. Tests: `a_span_that_differs_is_described_for_the_trace` in `crates/edm-core/src/download/assemble/seams.rs`, `a_file_is_cut_into_whole_ranges_with_no_gap_or_overlap` in `crates/edm-core/src/download/dash/tests.rs`, `a_sound_from_a_server_that_ignores_ranges_is_refused` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **E5.40** `crates/edm-core/src/plan.rs` lines 231-331 → `blood/edm-core/transfer/plan.blood`. Write: `plan_ensures`, `pieces_ensures`. Name already in Blood, compare: `pieces`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_template_numbers_its_pieces_and_leads_with_the_init` in `crates/edm-core/src/dash/tests.rs`, `time_templates_and_the_main_sound_over_a_louder_commentary` in `crates/edm-core/src/dash/tests.rs`.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:83b66e55fbe7bec0ad417a72bea27d2b0e1f747eafb46177415ec38efbbd0824 -->

- [ ] **E5.41** `crates/edm-core/src/plan.rs` lines 332-443 → `blood/edm-core/transfer/plan.blood`. Write: `pieces_in_rust`, `record_path`, `record`, `recorded`. Uses: files. Tests: `a_recorded_plan_reads_back_as_it_was_written` in `crates/edm-core/src/plan/tests.rs`, `a_plan_that_does_not_cover_its_file_once_is_not_read` in `crates/edm-core/src/plan/tests.rs`, `a_live_recording_paused_before_anything_arrives_says_it_has_nothing` in `crates/edm-core/tests/hls_cover.rs`.

  Partial: the Blood downloader already reads `plan.json` in `edm.net.parts`. Its reader now rejects oversized range tuples and non-string validators, like Rust. Full recorded-plan parity remains open.

<!-- /coderabbit-ai-generated:v1 -->
- [ ] **E5.42** `crates/edm-core/src/plan.rs` lines 444-537 → `blood/edm-core/transfer/plan.blood`. Write: `connections_for`, `verify_covers_once`, `verify_a_plan_covers_once`. Name already in Blood, compare: `covers_once`, `segments`. Tests: `the_ranges_under_a_span_are_named` in `crates/edm-core/src/download/assemble/seams.rs`, `an_encrypted_hls_pair_cut_by_byte_ranges_is_fetched_decrypted_and_joined` in `crates/edm-core/src/download/dash/tests/hls_pairs.rs`, `a_stream_is_put_into_an_mp4_from_its_segments_by_the_room_there_is` in `crates/edm-core/src/download/hls/remux_tests.rs`.
- [ ] **E5.43** `crates/edm-core/src/plan.rs` lines 538-584 → `blood/edm-core/transfer/plan.blood`. Write: `verify_range_end`, `verify_equal_shares_fit`, `ranges_tile`, `verify_ranges_up_to_four`, `verify_ranges_eight`. No Rust test found: write one from what the code says.
- [ ] **E5.44** `crates/edm-core/src/plan.rs` lines 585-659 → `blood/edm-core/transfer/plan.blood`. Write: `verify_segment_span`, `verify_segment_cursor`, `verify_segment_finished`, `verify_slices_for`, `verify_plan`. No Rust test found: write one from what the code says.
- [ ] **E5.45** `crates/edm-core/src/plan.rs` lines 660-673 → `blood/edm-core/transfer/plan.blood`. Write: `verify_pieces`. No Rust test found: write one from what the code says.
- [ ] **E5.46** `crates/edm-core/src/platform/programs.rs` lines 1-46 → `blood/edm-core/files/programs.blood`. Write: `secret_tool`. Uses: a program. No Rust test found: write one from what the code says.
- [ ] **E5.47** `crates/edm-core/src/prefer_h264.rs` lines 1-26 → `blood/edm-core/stream/prefer_h264.blood`. Name already in Blood, compare: `set_prefer_h264`, `wanted`. Tests: `files_are_fetched_high_then_normal_then_low_and_those_left_out_never` in `crates/edm-core/src/torrent/tests.rs`, `a_normal_priority_is_not_written_and_an_old_file_reads_as_normal` in `crates/edm-core/src/torrent/tests.rs`, `configure_puts_each_part_in_force_and_the_default_takes_it_back` in `crates/edm-core/tests/engine_config.rs`.
- [ ] **E5.48** `crates/edm-core/src/probe.rs` lines 1-125 → `blood/edm-core/net/probe.blood`. Write: `probe`, `probe_get`. Uses: network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `connections_a_server_holds_unanswered_step_aside_for_the_served` in `crates/edm-core/src/download/tests/capped.rs`, `the_line_that_keeps_a_secret_is_one_security_reads` in `crates/edm-core/src/secretstore/tools/tests.rs`.
- [ ] **E5.49** `crates/edm-core/src/probe.rs` lines 126-241 → `blood/edm-core/net/probe.blood`. Write: `probe_get_now`, `ask_as`, `ask`. Uses: network, clock. No Rust test found: write one from what the code says.
- [ ] **E5.50** `crates/edm-core/src/probe.rs` lines 242-334 → `blood/edm-core/net/probe.blood`. Write: `answered`. Uses: network. Tests: `a_page_where_a_videos_stream_should_be_is_that_streams_failure` in `crates/edm-core/src/download/tests.rs`, `a_shared_folder_is_published_file_by_file` in `crates/edm-core/src/torrent/republish/tests.rs`, `a_sha_256_digest_and_a_nonce_that_expires_are_answered` in `crates/edm-core/tests/auth.rs`.
- [ ] **E5.51** `crates/edm-core/src/probe.rs` lines 335-423 → `blood/edm-core/net/probe.blood`. Write: `described`. Uses: network. Tests: `a_live_timeline_runs_to_its_last_whole_piece_and_a_period_not_begun_is_not_listed` in `crates/edm-core/src/dash/tests.rs`, `a_sound_language_asked_for_picks_its_dub_or_else_the_main_sound` in `crates/edm-core/src/dash/tests.rs`, `a_file_comes_over_tls_asked_for_or_from_the_first_byte` in `crates/edm-core/src/ftp/tls_tests.rs`.
- [ ] **E5.52** `crates/edm-core/src/probe.rs` lines 424-533 → `blood/edm-core/net/probe.blood`. Write: `first_part`, `reserved_on_windows_in_rust`. Name already in Blood, compare: `reserved_on_windows`. Uses: network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_first_part_is_read_from_a_content_range_that_names_a_total` in `crates/edm-core/src/probe/tests.rs`.
- [ ] **E5.53** `crates/edm-core/src/probe.rs` lines 534-626 → `blood/edm-core/net/probe.blood`. Write: `from_disposition`, `mime_essence_in_rust`. Name already in Blood, compare: `filename_for`, `mime_essence`, `decode`. Uses: network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_name_from_a_server_never_becomes_a_path` in `crates/edm-core/tests/fuzz.rs`, `locks_read_back_as_they_were_written` in `crates/edm-core/src/download/dash/sealed.rs`.
- [ ] **E5.54** `crates/edm-core/src/probe.rs` lines 627-730 → `blood/edm-core/net/probe.blood`. Write: `header_text`. Name already in Blood, compare: `sanitize`. Tests: `a_name_cannot_become_a_path` in `crates/edm-core/src/probe/tests.rs`, `a_name_made_entirely_of_things_that_are_stripped_is_not_a_name` in `crates/edm-core/src/probe/tests.rs`, `truncation_keeps_the_extension_rather_than_the_end_of_the_stem` in `crates/edm-core/src/probe/tests.rs`.
- [ ] **E5.55** `crates/edm-core/src/probe.rs` lines 731-786 → `blood/edm-core/net/probe.blood`. Write: `keep_login`. Name already in Blood, compare: `last_path_segment`, `extension_of`. Uses: network. Tests: `a_login_is_kept_for_its_own_host_and_port_only` in `crates/edm-core/src/probe/tests.rs`.
- [ ] **E5.56** `crates/edm-core/src/progress.rs` lines 1-143 → `blood/edm-core/transfer/progress.blood`. Name already in Blood, compare: `fraction`, `new`, `set_total`, `sample`, `steady_eta`. Tests: `an_estimated_total_is_marked_and_gives_a_time_left` in `crates/edm-core/src/progress/tests.rs`, `the_first_sample_is_the_rate_it_measured` in `crates/edm-core/src/progress/tests.rs`, `a_spike_moves_the_figure_without_becoming_it` in `crates/edm-core/src/progress/tests.rs`.
- [ ] **E5.57** `crates/edm-core/src/progress.rs` lines 144-164 → `blood/edm-core/transfer/progress.blood`. Name already in Blood, compare: `eta`. No Rust test found: write one from what the code says.
- [ ] **E5.58** `crates/edm-core/src/quota.rs` lines 1-95 → `blood/edm-core/queue/quota.blood`. Write: `allowance`. Name already in Blood, compare: `set`, `roll`, `add`, `spent`. Tests: `what_is_used_survives_a_restart` in `crates/edm-core/src/quota.rs`, `a_period_begun_in_the_future_is_stale_and_a_corrupt_one_is_harmless` in `crates/edm-core/src/quota.rs`, `a_small_step_back_of_the_clock_keeps_the_period` in `crates/edm-core/src/quota.rs`.
- [ ] **E5.59** `crates/edm-core/src/quota.rs` lines 96-139 → `blood/edm-core/queue/quota.blood`. Name already in Blood, compare: `used`, `kept`, `restore`. Tests: `what_is_used_survives_a_restart` in `crates/edm-core/src/quota.rs`, `a_period_begun_in_the_future_is_stale_and_a_corrupt_one_is_harmless` in `crates/edm-core/src/quota.rs`, `no_allowance_is_no_cap` in `crates/edm-core/src/quota.rs`.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:a7ff76f2765bb56ffd6468ac57472cf9344b703bfecab60068abe897f38104a2 -->

  Partial: `restore` now splits saved values on Rust's Unicode whitespace. The other parity cases and direct comparison remain to be checked.

<!-- /coderabbit-ai-generated:v1 -->
- [ ] **E5.60** `crates/edm-core/src/retry.rs` lines 1-120 → `blood/edm-core/transfer/retry.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `backoff_in_rust`, `run_making_progress`, `run_making_progress_telling`. Name already in Blood, compare: `backoff`, `run`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_cancel_is_not_waited_out` in `crates/edm-core/src/retry/tests.rs`, `quick_attempts_spend_the_tries_no_faster_than_backoff_did` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **E5.61** `crates/edm-core/src/retry.rs` lines 121-164 → `blood/edm-core/transfer/retry.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `backoff_in_rust`, `run_making_progress`, `run_making_progress_telling`. Name already in Blood, compare: `backoff`, `run`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_cancel_is_not_waited_out` in `crates/edm-core/src/retry/tests.rs`, `quick_attempts_spend_the_tries_no_faster_than_backoff_did` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **E5.62** `crates/edm-core/src/retry.rs` lines 165-297 → `blood/edm-core/transfer/retry.blood`. Write: `run_making_progress_unless`. Uses: clock. Tests: `waits` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **E5.63** `crates/edm-core/src/retry.rs` lines 298-335 → `blood/edm-core/transfer/retry.blood`. Write: `flowing`, `most`, `bringing`. Name already in Blood, compare: `new`, `seen`. Tests: `a_byte_that_comes_sends_every_waiting_connection_at_once` in `crates/edm-core/src/retry/tests.rs`, `a_range_halved_under_its_connection_comes_out_whole` in `crates/edm-core/tests/by_range.rs`, `a_site_with_a_limit_of_its_own_is_fetched_on_that_many_connections` in `crates/edm-core/tests/limits.rs`.
- [ ] **E5.64** `crates/edm-core/src/retry.rs` lines 336-452 → `blood/edm-core/transfer/retry.blood`. Write: `turn_at`, `wait_turn`, `phase`. Name already in Blood, compare: `failed`. Uses: clock. Tests: `writes_to_one_file_at_once_all_succeed` in `crates/edm-core/src/tests.rs`, `nonsense_is_not_a_checksum` in `crates/edm-core/src/checksum/tests.rs`, `a_digest_of_one_piece_is_not_taken_for_the_whole_file` in `crates/edm-core/src/metalink/tests.rs`.
- [ ] **E5.65** `crates/edm-core/src/retry.rs` lines 453-523 → `blood/edm-core/transfer/retry.blood`. Write: `failed_at`, `quickly`, `dropped`, `schedule_reached`, `quick_nap`. Tests: `at_least_one_runs_at_a_time` in `crates/edm-core/src/heavy.rs`, `a_dropped_connection_is_retried_and_the_file_still_arrives` in `crates/edm-core/tests/errors.rs`, `a_cue_is_timed_from_the_files_first_time_by_its_segments_map` in `crates/edm-core/src/download/hls_text/tests.rs`.
- [ ] **E5.66** `crates/edm-core/src/retry.rs` lines 524-635 → `blood/edm-core/transfer/retry.blood`. Write: `next_lane`, `run_up_to`, `run_up_to_telling`, `wait`. Name already in Blood, compare: `pause`. Uses: clock. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_turn_waits_for_one_given_back` in `crates/edm-core/src/heavy.rs`, `only_a_cancel_stops_the_work` in `crates/edm-core/src/heavy.rs`.
- [ ] **E5.67** `crates/edm-core/src/retry.rs` lines 636-662 → `blood/edm-core/transfer/retry.blood`. Write: `verify_backoff`, `verify_quick_nap`. No Rust test found: write one from what the code says.
- [ ] **E5.68** `crates/edm-core/src/saved.rs` lines 1-83 → `blood/edm-core/queue/saved.blood`. Write: `is_object_in_rust`, `rows_from_slice`. Name already in Blood, compare: `is_object`, `format_of`. Tests: `a_list_reads_back_in_either_shape` in `crates/edm-core/src/saved.rs`, `an_object_is_written_with_its_number_among_its_fields` in `crates/edm-core/src/saved.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d57a1a388b18f2415abb52e5026be3b8ae1a6caa7e79e78922584259747c28ea -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5a45583e26a0348d9f20649da3f4fabe60830948906be1c286d46d5b0e943c10 -->

  Blood now reads the format number and both saved-list shapes via `rows_from_slice`. The engine uses it without changing validation of individual rows. The Rust parity harness remains outstanding.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
- [ ] **E5.69** `crates/edm-core/src/schedule.rs` lines 1-120 → `blood/edm-core/queue/schedule.blood`. Write: `weekday_now`, `date_now`, `now_local`. Name already in Blood, compare: `is_time`, `minutes`. Tests: `fraction_does_not_run_past_the_end` in `crates/edm-core/src/progress/tests.rs`, `quick_attempts_spend_the_tries_no_faster_than_backoff_did` in `crates/edm-core/src/retry/tests.rs`, `waiting_grows_with_each_attempt_and_stops_growing` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **E5.70** `crates/edm-core/src/schedule.rs` lines 121-198 → `blood/edm-core/queue/schedule.blood`. Write: `minutes_in_rust`. Name already in Blood, compare: `open`, `open_at`, `once_span`, `since_day_one`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `asking_the_clock_agrees_with_asking_directly` in `crates/edm-core/src/schedule/tests.rs`, `a_schedule_of_anything_answers` in `crates/edm-core/tests/fuzz.rs`.
- [ ] **E5.71** `crates/edm-core/src/schedule.rs` lines 199-280 → `blood/edm-core/queue/schedule.blood`. Name already in Blood, compare: `open_now`, `once_over`, `minutes_until_next_start`. Tests: `a_once_only_date_that_is_not_a_date_falls_back_to_the_weekly_window` in `crates/edm-core/src/schedule/tests.rs`, `a_once_only_start_wakes_the_computer_on_its_date_alone` in `crates/edm-core/src/schedule/tests.rs`, `the_next_start_is_the_window_or_a_queue_whichever_comes_first` in `crates/edm-core/src/schedule/tests.rs`.
- [ ] **E5.72** `crates/edm-core/src/sound_language.rs` lines 1-37 → `blood/edm-core/stream/sound_language.blood`. Write: `set_sound_language`. Name already in Blood, compare: `wanted`. Tests: `files_are_fetched_high_then_normal_then_low_and_those_left_out_never` in `crates/edm-core/src/torrent/tests.rs`, `a_normal_priority_is_not_written_and_an_old_file_reads_as_normal` in `crates/edm-core/src/torrent/tests.rs`, `configure_puts_each_part_in_force_and_the_default_takes_it_back` in `crates/edm-core/tests/engine_config.rs`.

#### Steps of P1. The libraries

- [ ] **P1.01** **List what Blood has.** Make a scratch package outside the repository, `blood pkg add crypto.awslc`, and write under this step which of these it has: MD5, SHA-1, SHA-512, HMAC, PBKDF2, AES-CBC without padding, AES-CTR, ChaCha20-Poly1305, X25519. Each that is there closes its step below: use the package, write nothing.
- [ ] **P1.02** **New package `blood/edm-libs`** (namespace `edm.libs`), made as "How to make a new package" says. It uses only `std`. `edm-core`, `edm-net` and `edm-media` may use it. Put it first in the layers in `scripts/check-blood.sh`.
- [ ] **P1.03** **MD5** (for the crate `md-5`) → `md5.blood`: `update`, `finish`, and `md5(bytes)`. `abc` gives `900150983cd24fb0d6963f7d28e17f72`. Also test lengths 0, 55, 56, 63, 64, 65 and 1000; `openssl` and Python's `hashlib` on this computer give the right answer to compare with.
- [ ] **P1.04** **SHA-1** (`sha1`) → `sha1.blood`, the same shape. `abc` gives `a9993e364706816aba3e25717850c26c9cd0d89d`. The same lengths.
- [ ] **P1.05** **SHA-512** (`sha2`) → `sha512.blood`, the same shape and lengths. SHA-256 is in `std` already: see `sha256_of`.
- [ ] **P1.06** **CRC-32** (`crc32fast`) → `crc32.blood`. Compare with Python's `zlib.crc32`, whole and in two parts.
- [ ] **P1.07** **HMAC and PBKDF2** → `hmac.blood`, over SHA-256. Twins of `hmac_sha256_gives_the_rfcs_answers` and `pbkdf2_gives_the_published_answers` in `crates/edm-core/src/secretstore/passphrase.rs`.
- [ ] **P1.08** **AES, one block** (`aes`) → `aes.blood`: the key table and encrypting 16 bytes, for 128 and 256 bits. Compare with `openssl enc -aes-128-ecb -nopad`. Only if the first step found none.
- [ ] **P1.09** **AES, one block back** → `aes.blood`: decrypting 16 bytes. Test: 100 made-up blocks there and back.
- [ ] **P1.10** **AES-CBC** (`cbc`) → `aes_cbc.blood`, with and without PKCS#7 padding. Wrong padding or a length that is not a multiple of 16 is an error, never a stop of the program. Compare with `openssl enc -aes-128-cbc`.
- [ ] **P1.11** **AES-CTR** → `aes_ctr.blood`, if `crates/edm-media/src/sealed.rs` needs it: read that first. Compare with `openssl enc -aes-128-ctr`.
- [ ] **P1.12** **ChaCha20-Poly1305** (`chacha20poly1305`): use `crypto.awslc`. Not there? Mark this `[!]`: this guards passwords and is not to be written by hand.
- [ ] **P1.13** **MD4** (`md4`) → `md4.blood`, only for NTLM. Test with the seven answers at the end of RFC 1320.
- [ ] **P1.14** **DES, one block** → `des.blood`, only for NTLM. Twins of the tests in `crates/edm-net/src/ntlm.rs`.
- [ ] **P1.15** **RC4** → `rc4.blood`, only for torrents (`vendor/librqbit/src/mse.rs`). Test with the answers in RFC 6229, key of 128 bits.
- [ ] **P1.16** **Large whole numbers** (768 bits) → `big.blood`: add, subtract, compare, from and to bytes. Only for the key exchange in `vendor/librqbit/src/mse.rs`. The package `uint` stops at 512 bits. Compare with Python.
- [ ] **P1.17** **Large whole numbers, multiply and power with a remainder** → `big.blood`. Compare 50 made-up cases with Python's `pow(a, b, m)`.
- [ ] **P1.18** **Percent signs** (`percent-encoding`, part of `url`): compare `std.url` with what `crates/edm-core/src/probe.rs` and `naming.rs` ask for. Write only what is missing → `percent.blood`.
- [ ] **P1.19** **Links** (`url`): write a test table of 40 links (relative, `..`, port, login, IPv6, empty path, spaces) and the right answers by the WHATWG rules. Run it over `std.url` and write under this step what differs.
- [ ] **P1.20** **Links, what differs** → `link.blood`: only the cases the step before found.
- [ ] **P1.21** **Site names in other scripts** (`url`, IDNA): compare with `blood/edm-core/net/lookalike.blood`, which has Punycode. Write only capital letters, the dots `。．｡`, and the length limits of 63 and 253.
- [ ] **P1.22** **XML** (`quick-xml`): use the package `xml`. Test: one small DASH list and one Metalink file from the Rust tests, an entity bomb, and a file cut off in the middle.
- [ ] **P1.23** **Unpacking answers** (`flate2`, `brotli-decompressor`): use `std.compress.gzip`, `deflate` and the package `brotli`. Test: an answer that grows to over 100 times its size is stopped while it is unpacked, not after.
- [ ] **P1.24** **SOCKS5** (`tokio-socks` or our own): the messages only → `socks5.blood`. No socket. Read `crates/edm-core/src/ftp/socks.rs`; every length is compared with what is left.
- [ ] **P1.25** **WebSocket, JSON, hex, base64, random, regular expressions, pictures:** use `http`, `std.json`, `std.enc`, `std.rand`, `regex` and `image`. Write one test for each that `edm` uses, and nothing else. JavaScript's own `regexp` is card J1.

#### Steps of G1. Its rules

- [ ] **G1.01** `crates/edm-net/src/error.rs` lines 1-120 → `blood/edm-core/net/error.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `from_word`, `of_old_text`, `answered`, `disk_full`. Name already in Blood, compare: `word`. Uses: network. Tests: `an_old_sentence_gives_the_kind_its_words_were_matched_for` in `crates/edm-net/src/error.rs`, `a_505_is_a_refusal_and_an_address_with_505_in_it_is_not` in `crates/edm-net/src/http_client.rs`, `a_reset_reads_as_a_refusal_before_any_answer` in `crates/edm-net/src/http_client.rs`.
- [ ] **G1.02** `crates/edm-net/src/error.rs` lines 121-233 → `blood/edm-core/net/error.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `from_word`, `of_old_text`, `answered`, `disk_full`. Name already in Blood, compare: `word`. Uses: network. Tests: `an_old_sentence_gives_the_kind_its_words_were_matched_for` in `crates/edm-net/src/error.rs`, `a_505_is_a_refusal_and_an_address_with_505_in_it_is_not` in `crates/edm-net/src/http_client.rs`, `a_reset_reads_as_a_refusal_before_any_answer` in `crates/edm-net/src/http_client.rs`.
- [ ] **G1.03** `crates/edm-net/src/error.rs` lines 234-304 → `blood/edm-core/net/error.blood`. Write: `retry_after`, `after_a_response_began`, `fail_kind`, `refused_or`. Name already in Blood, compare: `known`. Uses: network. Tests: `an_error_says_its_kind_and_its_words_are_as_made` in `crates/edm-net/src/error.rs`, `a_switch_in_the_table_is_known_and_one_outside_it_is_not` in `crates/edm-net/src/env.rs`, `a_redirect_edm_does_not_follow_is_no_file` in `crates/edm-net/src/error_tests.rs`.
- [ ] **G1.04** `crates/edm-net/src/error.rs` lines 305-376 → `blood/edm-core/net/error.blood`. Write: `link_expired`, `from_response`. Name already in Blood, compare: `status_line`. Uses: network. Tests: `an_error_says_its_kind_and_its_words_are_as_made` in `crates/edm-net/src/error.rs`, `a_status_and_a_file_error_are_said_in_words` in `crates/edm-net/src/error_tests.rs`.
- [ ] **G1.05** `crates/edm-net/src/error.rs` lines 377-496 → `blood/edm-core/net/error.blood`. Write: `worth_saying`, `transient`, `unreadable_response`, `untrusted_certificate`. Uses: network. Tests: `an_error_page_that_only_restates_the_status_is_not_repeated` in `crates/edm-net/src/tests.rs`.
- [ ] **G1.06** `crates/edm-net/src/error.rs` lines 497-564 → `blood/edm-core/net/error.blood`. Write: `network`, `with_causes`. Uses: network. Tests: `a_network_not_connected_is_refused_and_leaves_the_path_off` in `crates/edm-net/src/second_path.rs`, `the_second_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`, `the_third_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`.
- [ ] **G1.07** `crates/edm-net/src/error.rs` lines 565-649 → `blood/edm-core/net/error.blood`. Write: `readable`, `file_error`. Tests: `a_file_error_is_said_without_its_system_number` in `crates/edm-net/src/tests.rs`, `a_status_and_a_file_error_are_said_in_words` in `crates/edm-net/src/error_tests.rs`, `an_error_page_is_read_down_to_its_sentence` in `crates/edm-net/src/tests.rs`.
- [ ] **G1.08** `crates/edm-net/src/redirects.rs` lines 1-120 → `blood/edm-core/net/redirects.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `execute`. Name already in Blood, compare: `send`. Uses: network. Tests: `a_redirect_edm_does_not_follow_is_no_file` in `crates/edm-net/src/error_tests.rs`, `after_a_response_began_distinguishes_body_and_probe_resets` in `crates/edm-net/src/error_tests.rs`, `a_secure_address_is_not_followed_to_a_plain_one` in `crates/edm-net/src/http_client.rs`.
- [ ] **G1.09** `crates/edm-net/src/redirects.rs` lines 121-167 → `blood/edm-core/net/redirects.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `execute`. Name already in Blood, compare: `send`. Uses: network. Tests: `a_redirect_edm_does_not_follow_is_no_file` in `crates/edm-net/src/error_tests.rs`, `after_a_response_began_distinguishes_body_and_probe_resets` in `crates/edm-net/src/error_tests.rs`, `a_secure_address_is_not_followed_to_a_plain_one` in `crates/edm-net/src/http_client.rs`.
- [ ] **G1.10** `crates/edm-net/src/redirects.rs` lines 168-246 → `blood/edm-core/net/redirects.blood`. Write: `referrer_for`, `sends_on`, `other_host`, `referer_across`, `inward`. Tests: `a_public_name_that_leads_inside_is_refused` in `crates/edm-net/src/dns/tests.rs`, `a_name_that_answers_public_then_inside_is_refused_when_it_turns` in `crates/edm-net/src/dns/tests.rs`, `an_address_a_public_document_names_inside_is_judged_inside` in `crates/edm-net/src/redirects/tests.rs`.
- [ ] **G1.11** `crates/edm-net/src/redirects.rs` lines 247-303 → `blood/edm-core/net/redirects.blood`. Write: `inside_ip`, `inside_v4`, `inside`, `named_inside`. Tests: `an_address_a_public_document_names_inside_is_judged_inside` in `crates/edm-net/src/redirects/tests.rs`, `a_name_is_looked_up_once_and_kept` in `crates/edm-net/src/dns/tests.rs`, `a_public_name_that_leads_inside_is_refused` in `crates/edm-net/src/dns/tests.rs`.
- [ ] **G1.12** `crates/edm-net/src/clock.rs` lines 1-78 → `blood/edm-core/net/clock.blood`. Write: `year`, `month`, `month0`, `day`. Name already in Blood, compare: `new`. Tests: `weekdays_months_and_the_written_date` in `crates/edm-net/src/clock/tests.rs`.
- [ ] **G1.13** `crates/edm-net/src/clock.rs` lines 79-130 → `blood/edm-core/net/clock.blood`. Write: `days_since_epoch`, `from_days_since_epoch`, `weekday_from_sunday`, `add_days`. Name already in Blood, compare: `days_from_ce`. Tests: `days_count_from_1970_and_from_the_first_day_as_chrono_counted` in `crates/edm-net/src/clock/tests.rs`, `weekdays_months_and_the_written_date` in `crates/edm-net/src/clock/tests.rs`, `a_day_that_is_not_one_is_refused` in `crates/edm-net/src/clock/tests.rs`.
- [ ] **G1.14** `crates/edm-net/src/clock.rs` lines 140-222 → `blood/edm-core/net/clock.blood`. Write: `days_in_month`, `minute_of_day`, `weekday_from_sunday`, `offset_text`. Name already in Blood, compare: `at`. Tests: `a_moment_reads_on_any_clock` in `crates/edm-net/src/clock/tests.rs`, `weekdays_months_and_the_written_date` in `crates/edm-net/src/clock/tests.rs`.
- [ ] **G1.15** `crates/edm-net/src/clock.rs` lines 223-253 → `blood/edm-core/net/clock.blood`. Write: `offset_at`, `system_offset_at`. Name already in Blood, compare: `at`. Tests: `this_computers_clock_answers` in `crates/edm-net/src/clock/tests.rs`.
- [ ] **G1.16** `crates/edm-net/src/clock.rs` lines 254-320 → `blood/edm-core/net/clock.blood`. Write: `unix_now`, `local_now`, `local_at`, `unix_millis`, `seconds_since`. Uses: clock. Tests: `a_certificate_trusted_beside_the_public_roots_is_answered` in `crates/edm-net/src/http_client.rs`, `this_computers_clock_answers` in `crates/edm-net/src/clock/tests.rs`, `a_leap_second_is_the_second_before_and_a_second_more` in `crates/edm-net/src/clock/parse_tests.rs`.
- [ ] **G1.17** `crates/edm-net/src/clock.rs` lines 321-341 → `blood/edm-core/net/clock.blood`. Write: `http_date`. Tests: `an_http_date_is_written_and_read_back` in `crates/edm-net/src/clock/tests.rs`.
- [ ] **G1.18** `crates/edm-net/src/clock/parse.rs` lines 1-120 → `blood/edm-core/net/clock_parse.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `ymd`, `iso_utc`, `rfc3339`, `rfc2822`. Name already in Blood, compare: `ymd_hm`. Tests: `a_leap_second_is_the_second_before_and_a_second_more` in `crates/edm-net/src/clock/parse_tests.rs`, `a_dash_time_with_no_zone_reads_as_chrono_read_it` in `crates/edm-net/src/clock/parse_tests.rs`, `a_schedule_date_reads_as_chrono_read_it` in `crates/edm-net/src/clock/parse_tests.rs`.
- [ ] **G1.19** `crates/edm-net/src/clock/parse.rs` lines 121-185 → `blood/edm-core/net/clock_parse.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `ymd`, `iso_utc`, `rfc3339`, `rfc2822`. Name already in Blood, compare: `ymd_hm`. Tests: `a_leap_second_is_the_second_before_and_a_second_more` in `crates/edm-net/src/clock/parse_tests.rs`, `a_dash_time_with_no_zone_reads_as_chrono_read_it` in `crates/edm-net/src/clock/parse_tests.rs`, `a_schedule_date_reads_as_chrono_read_it` in `crates/edm-net/src/clock/parse_tests.rs`.
- [ ] **G1.20** `crates/edm-net/src/clock/parse.rs` lines 186-294 → `blood/edm-core/net/clock_parse.blood`. Write: `stamp`, `fields`, `small`, `nanosecond`. Name already in Blood, compare: `number`. Tests: `a_networks_answer_time_follows_its_answers` in `crates/edm-net/src/second_path.rs`.
- [ ] **G1.21** `crates/edm-net/src/clock/parse.rs` lines 295-393 → `blood/edm-core/net/clock_parse.blood`. Write: `space`, `short_name`, `numeric_offset`, `zone_2822`, `comment`. Tests: `an_old_sentence_gives_the_kind_its_words_were_matched_for` in `crates/edm-net/src/error.rs`, `sources` in `crates/edm-net/src/http_client.rs`.
- [ ] **G1.22** `crates/edm-net/src/auth.rs` lines 1-144 → `blood/edm-core/net/auth.blood`. Write: `session`, `challenge`. Name already in Blood, compare: `named`, `name`. Uses: network. Tests: `every_switch_is_named_once_with_dms_prefix_and_says_what_it_is_for` in `crates/edm-net/src/env.rs`, `a_certificate_trusted_beside_the_public_roots_is_answered` in `crates/edm-net/src/http_client.rs`, `a_status_and_a_file_error_are_said_in_words` in `crates/edm-net/src/error_tests.rs`.
- [ ] **G1.23** `crates/edm-net/src/auth.rs` lines 145-234 → `blood/edm-core/net/auth.blood`. Write: `params`, `quoted`, `cnonce`. Uses: clock. Tests: `a_session_algorithm_hashes_the_login_once_more_with_both_nonces` in `crates/edm-net/src/auth/tests.rs`, `the_rfc_7616_example_is_answered_as_the_rfc_shows` in `crates/edm-net/src/auth/tests.rs`, `the_header_names_everything_the_server_needs` in `crates/edm-net/src/auth/tests.rs`.
- [ ] **G1.24** `crates/edm-net/src/auth.rs` lines 235-342 → `blood/edm-core/net/auth.blood`. Write: `authorization`, `server_of`, `login_in`, `remembered`. Name already in Blood, compare: `known`. Uses: network. Tests: `a_switch_in_the_table_is_known_and_one_outside_it_is_not` in `crates/edm-net/src/env.rs`, `an_error_says_its_kind_and_its_words_are_as_made` in `crates/edm-net/src/error.rs`, `the_header_names_everything_the_server_needs` in `crates/edm-net/src/auth/tests.rs`.
- [ ] **G1.25** `crates/edm-net/src/auth.rs` lines 343-458 → `blood/edm-core/net/auth.blood`. Write: `ntlm_servers`, `drain`. Name already in Blood, compare: `send`. Uses: network. Tests: `a_redirect_edm_does_not_follow_is_no_file` in `crates/edm-net/src/error_tests.rs`, `after_a_response_began_distinguishes_body_and_probe_resets` in `crates/edm-net/src/error_tests.rs`, `a_secure_address_is_not_followed_to_a_plain_one` in `crates/edm-net/src/http_client.rs`.
- [ ] **G1.26** `crates/edm-net/src/auth.rs` lines 459-524 → `blood/edm-core/net/auth.blood`. Write: `ntlm_sign_in`, `set_authorization`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **G1.27** `crates/edm-net/src/cookies.rs` lines 1-149 → `blood/edm-core/net/cookies.blood`. Write: `header_for`, `in_use`, `use_file`. Name already in Blood, compare: `parse`, `file`. Uses: files, network. Tests: `an_old_sentence_gives_the_kind_its_words_were_matched_for` in `crates/edm-net/src/error.rs`, `an_error_says_its_kind_and_its_words_are_as_made` in `crates/edm-net/src/error.rs`, `a_redirect_edm_does_not_follow_is_no_file` in `crates/edm-net/src/error_tests.rs`.
- [ ] **G1.28** `crates/edm-net/src/cookies.rs` lines 150-242 → `blood/edm-core/net/cookies.blood`. Write: `own_agent`. Name already in Blood, compare: `host_of`, `headers_from_text`, `headers_as_text`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **G1.29** `crates/edm-net/src/cookies.rs` lines 283-349 → `blood/edm-core/net/cookies.blood`. Write: `forwardable`, `agent_with`, `kept_headers`, `add_headers`. Name already in Blood, compare: `new`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **G1.30** `crates/edm-net/src/cookies.rs` lines 350-406 → `blood/edm-core/net/cookies.blood`. Write: `posting`, `post_for`, `with_headers`, `agent`, `headers_for`. Tests: `a_sign_ins_copies_share_one_cookie_buffer` in `crates/edm-net/src/cookies/tests.rs`.
- [ ] **G1.31** `crates/edm-net/src/cookies.rs` lines 407-455 → `blood/edm-core/net/cookies.blood`. Write: `for_url`, `netscape_lines`, `header_with`, `header`. Uses: clock. Tests: `a_redirect_edm_does_not_follow_is_no_file` in `crates/edm-net/src/error_tests.rs`, `a_certificate_trusted_beside_the_public_roots_is_answered` in `crates/edm-net/src/http_client.rs`, `a_sign_in_is_for_its_own_server_only` in `crates/edm-net/src/cookies/tests.rs`.
- [ ] **G1.32** `crates/edm-net/src/decode.rs` lines 1-126 → `blood/edm-core/net/decode.blood`. Write: `coding_of`, `feed`. Name already in Blood, compare: `new`, `finish`. Uses: network. Tests: `the_codings_edm_undoes_are_known_by_their_names` in `crates/edm-net/src/decode/tests.rs`, `deflate_and_brotli_bodies_are_undone` in `crates/edm-net/src/decode/tests.rs`, `a_large_body_is_handed_on_in_slices` in `crates/edm-net/src/decode/tests.rs`.
- [ ] **G1.33** `crates/edm-net/src/decode.rs` lines 127-229 → `blood/edm-core/net/decode.blood`. Write: `decoded`, `push`. Name already in Blood, compare: `stop`. Uses: network. Tests: `sources` in `crates/edm-net/src/http_client.rs`, `a_large_body_is_handed_on_in_slices` in `crates/edm-net/src/decode/tests.rs`, `deflate_and_brotli_bodies_are_undone` in `crates/edm-net/src/decode/tests.rs`.
- [ ] **G1.34** `crates/edm-net/src/body.rs` lines 1-53 → `blood/edm-core/net/body.blood`. Write: `at_most`. Uses: network. Tests: `a_body_with_no_length_is_cut_off_past_the_most` in `crates/edm-net/src/body.rs`, `a_stated_length_over_the_most_is_refused_unread` in `crates/edm-net/src/body.rs`, `a_body_within_the_most_is_read_whole` in `crates/edm-net/src/body.rs`.
- [ ] **G1.35** `crates/edm-net/src/limit.rs` lines 1-143 → `blood/edm-core/net/limit.blood`. Write: `unlimited`, `chained`, `is_limited`. Name already in Blood, compare: `split`, `new`. Uses: clock. Tests: `a_downloads_own_limit_holds_beside_the_shared_one` in `crates/edm-net/src/limit/tests.rs`, `outside_engines_and_dms_own_downloads_split_the_ceiling` in `crates/edm-net/src/limit/tests.rs`, `the_ceiling_is_shared_rather_than_per_caller` in `crates/edm-net/src/limit/tests.rs`.
- [ ] **G1.36** `crates/edm-net/src/limit.rs` lines 144-201 → `blood/edm-core/net/limit.blood`. Write: `share`, `own_running`, `set_rate`. Name already in Blood, compare: `rate`, `part`. Uses: clock. Tests: `a_range_is_counted_to_the_path_that_took_it_last` in `crates/edm-net/src/second_path.rs`, `a_helper_started_from_the_appimage_gets_none_of_its_folders` in `crates/edm-net/src/tests.rs`, `a_plain_refusal_stays_as_it_was_and_a_long_one_is_cut` in `crates/edm-net/src/tests.rs`.
- [ ] **G1.37** `crates/edm-net/src/limit.rs` lines 202-286 → `blood/edm-core/net/limit.blood`. Write: `take_here`, `take_counting`. Name already in Blood, compare: `take`. Uses: clock. Tests: `a_network_not_connected_is_refused_and_leaves_the_path_off` in `crates/edm-net/src/second_path.rs`, `the_fourth_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`, `connections_are_spread_over_every_network_chosen` in `crates/edm-net/src/second_path.rs`.
- [ ] **G1.38** `crates/edm-net/src/agents.rs` lines 1-70 → `blood/edm-core/net/agents.blood`. Write: `plain_hosts`, `bare_hosts`, `drop_made_up_referer`, `forget_dropped_referer`, `made_up_referer_refused`. No Rust test found: write one from what the code says.
- [ ] **G1.39** `crates/edm-net/src/agents.rs` lines 71-126 → `blood/edm-core/net/agents.blood`. Write: `ceilings`, `remember_ceiling`, `ceiling_for`, `server_of`, `set_identify_as_dm`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **G1.40** `crates/edm-net/src/agents.rs` lines 127-168 → `blood/edm-core/net/agents.blood`. Write: `first_agent`, `agent_for`, `prefer_agent`, `limited`. Tests: `the_second_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`, `the_third_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`, `the_fourth_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`.
- [ ] **G1.41** `crates/edm-net/src/control.rs` lines 1-104 → `blood/edm-core/net/control.blood`. Write: `is`. Name already in Blood, compare: `new`, `pause`, `resume`, `cancel`. Tests: `cancelling_is_final` in `crates/edm-net/src/control.rs`, `pausing_and_resuming_go_back_and_forth` in `crates/edm-net/src/control.rs`, `a_clone_speaks_for_the_same_download` in `crates/edm-net/src/control.rs`.
- [ ] **G1.42** `crates/edm-net/src/control.rs` lines 105-140 → `blood/edm-core/net/control.blood`. Write: `fetch_in_file_order`, `fetch_from`, `first_byte`, `in_file_order`. Name already in Blood, compare: `wanted`. Tests: `a_fresh_control_is_running` in `crates/edm-net/src/control.rs`, `pausing_and_resuming_go_back_and_forth` in `crates/edm-net/src/control.rs`, `cancelling_is_final` in `crates/edm-net/src/control.rs`.
- [ ] **G1.43** `crates/edm-net/src/control.rs` lines 141-155 → `blood/edm-core/net/control.blood`. Name already in Blood, compare: `check`. Tests: `a_request_is_a_download_unless_its_code_says_why` in `crates/edm-net/src/contacted.rs`, `the_roots_are_the_public_ones_alone` in `crates/edm-net/src/http_client.rs`, `a_wiped_string_is_empty_and_its_whole_room_is_zero` in `crates/edm-net/src/wipe.rs`.
- [ ] **G1.44** `crates/edm-net/src/log.rs` lines 1-70 → `blood/edm-core/net/log.blood`. Write: `write`. Name already in Blood, compare: `word`, `line`. Tests: `a_line_is_its_level_then_its_words` in `crates/edm-net/src/log.rs`, `a_reset_reads_as_a_refusal_before_any_answer` in `crates/edm-net/src/http_client.rs`, `sources` in `crates/edm-net/src/http_client.rs`.
- [ ] **G1.45** `crates/edm-net/src/contacted.rs` lines 1-122 → `blood/edm-core/net/contacted.blood`. Write: `because`, `reasons_of`, `recent`. Name already in Blood, compare: `name`, `note`. Uses: clock. Tests: `a_request_is_a_download_unless_its_code_says_why` in `crates/edm-net/src/contacted.rs`, `a_host_is_counted_by_name_and_no_path_is_kept` in `crates/edm-net/src/contacted.rs`, `every_switch_is_named_once_with_dms_prefix_and_says_what_it_is_for` in `crates/edm-net/src/env.rs`.
- [ ] **G1.46** `crates/edm-net/src/hex.rs` lines 1-34 → `blood/edm-core/text/hex.blood`. Name already in Blood, compare: `encode`, `decode`. Tests: `bytes_round_trip_through_text` in `crates/edm-net/src/hex.rs`, `either_case_is_read_and_bad_text_is_refused` in `crates/edm-net/src/hex.rs`.
- [ ] **G1.47** `crates/edm-net/src/processes.rs` lines 1-108 → `blood/edm-core/net/processes.blood`. Write: `no_window`, `no_window_async`, `appimage_env`, `without_appdir`. Tests: `a_helper_started_from_the_appimage_gets_none_of_its_folders` in `crates/edm-net/src/tests.rs`.
- [ ] **G1.48** `crates/edm-net/src/wipe.rs` lines 1-44 → `blood/edm-core/net/wipe.blood`. Write: `string`, `str`. Name already in Blood, compare: `bytes`. Uses: network, C. Tests: `a_wiped_string_is_empty_and_its_whole_room_is_zero` in `crates/edm-net/src/wipe.rs`, `a_wiped_str_is_zeros_of_its_length` in `crates/edm-net/src/wipe.rs`, `after_a_response_began_distinguishes_body_and_probe_resets` in `crates/edm-net/src/error_tests.rs`.
- [ ] **G1.49** `crates/edm-net/src/youtube.rs` lines 1-103 → `blood/edm-core/net/youtube.blood`. Write: `video_id`, `youtube_host`, `playlist_id`, `list_beside_video`. No Rust test found: write one from what the code says.
- [ ] **G1.50** `crates/edm-net/src/youtube.rs` lines 104-166 → `blood/edm-core/net/youtube.blood`. Write: `channel_of`, `is_list`, `origin`, `playlist_address`, `decoded`. Tests: `a_large_body_is_handed_on_in_slices` in `crates/edm-net/src/decode/tests.rs`, `an_error_of_the_connection_is_passed_on_and_ends_the_body` in `crates/edm-net/src/decode/tests.rs`, `a_redirect_to_a_name_that_resolves_inside_is_refused_and_typed_it_is_not` in `crates/edm-net/src/dns/tests.rs`.
- [ ] **G1.51** `crates/edm-net/src/env.rs` lines 1-120 → `blood/edm-core/net/env.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `get`, `get_os`, `names_set`. Name already in Blood, compare: `known`. Tests: `a_switch_in_the_table_is_known_and_one_outside_it_is_not` in `crates/edm-net/src/env.rs`, `an_error_says_its_kind_and_its_words_are_as_made` in `crates/edm-net/src/error.rs`.
- [ ] **G1.52** `crates/edm-net/src/env.rs` lines 121-235 → `blood/edm-core/net/env.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `get`, `get_os`, `names_set`. Name already in Blood, compare: `known`. Tests: `a_switch_in_the_table_is_known_and_one_outside_it_is_not` in `crates/edm-net/src/env.rs`, `an_error_says_its_kind_and_its_words_are_as_made` in `crates/edm-net/src/error.rs`.
- [ ] **G1.53** `crates/edm-net/src/lib.rs` lines 1-99 → `blood/edm-core/net/net.blood`. Write: `lock`. Tests: `a_network_not_connected_is_refused_and_leaves_the_path_off` in `crates/edm-net/src/second_path.rs`, `the_second_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`, `the_third_networks_limit_is_its_connections_alone` in `crates/edm-net/src/second_path.rs`.
- [ ] **G1.54** `crates/edm-net/src/platform/programs.rs` lines 1-42 → `blood/edm-core/net/programs.blood`. Write: `proxy_settings`, `hardware_ports`. Uses: a program. No Rust test found: write one from what the code says.

#### Steps of F1. One connection and names

- [ ] **F1.01** `crates/edm-core/src/download/fetch.rs` lines 1-111 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `fetch_reporting`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F1.02** `crates/edm-core/src/download/fetch.rs` lines 112-152 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `paired_or_page`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F1.03** `crates/edm-core/src/download/fetch.rs` lines 153-259 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `probe_file`. Uses: network, clock. No Rust test found: write one from what the code says.
- [ ] **F1.04** `crates/edm-core/src/download/fetch.rs` lines 260-368 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `elsewhere`, `page_answer`. Uses: network. Tests: `a_folder_is_copied_whole_with_what_is_inside_it` in `crates/edm-core/src/queue/folder_tests.rs`, `confined_work_reads_and_writes_what_it_was_given_and_no_more` in `crates/edm-core/src/sandbox/tests.rs`, `bytes_fetched_are_told_by_the_engines_ledgers` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`.
- [ ] **F1.05** `crates/edm-core/src/download/fetch.rs` lines 369-414 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `from_metalink`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F1.06** `crates/edm-core/src/download/fetch.rs` lines 415-562 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `fetch_found`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F1.07** `crates/edm-core/src/download/fetch.rs` lines 563-661 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `new_job`, `announce`. Tests: `ordinary_files_are_not` in `crates/edm-core/src/torrent/tests.rs`, `an_announce_asked_for_a_torrent_is_made_once` in `crates/edm-core/src/torrent/tests.rs`, `a_peer_that_takes_only_encrypted_connections_seeds_to_dm` in `crates/edm-core/tests/mse_interop.rs`.
- [ ] **F1.08** `crates/edm-core/src/download/fetch.rs` lines 662-761 → `blood/edm-engine/edm/engine/fetch.blood`. Write: `run_watched`, `on_one_connection`, `clear_parts`, `say_fetched_again`, `once_more`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F1.09** `crates/edm-core/src/download/http.rs` lines 1-112 → `blood/edm-engine/edm/engine/http.blood`. Write: `http_date`, `starts_as_html`. Name already in Blood, compare: `names_a_file`, `names_a_document`, `looks_like_html`. Uses: network. Tests: `only_a_known_file_type_makes_an_address_a_file` in `crates/edm-core/src/download/tests.rs`, `a_page_is_known_by_its_opening` in `crates/edm-core/src/download/tests.rs`, `an_http_date_edm_writes_reads_back` in `crates/edm-core/tests/fuzz.rs`.
- [ ] **F1.10** `crates/edm-core/src/download/http.rs` lines 113-191 → `blood/edm-engine/edm/engine/http.blood`. Write: `get`, `with_form`, `folder_referer`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F1.11** `crates/edm-core/src/download/http.rs` lines 192-291 → `blood/edm-engine/edm/engine/http.blood`. Write: `fetch_capped`, `text`, `fetch_metalink`. Uses: network. Tests: `a_page_where_a_videos_stream_should_be_is_that_streams_failure` in `crates/edm-core/src/download/tests.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_checksum_file_gives_the_digest_it_lists_for_this_file` in `crates/edm-core/src/checksum/tests.rs`.

#### Steps of F2. The real code against the model

- [ ] **F2.01** (written by hand) Run `conform` on the `*_model_tests.blood` files of the downloader (`blood guide testing`)

#### Steps of F3. The `staged` form

- [ ] **F3.01** `crates/edm-core/src/download/ranged/staged.rs` lines 1-148 → `blood/edm-engine/edm/engine/staged.blood`. Write: `discard_staged`, `forget_plan`, `zeros_ending_at`, `compare_tail`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F3.02** (written by hand) A test: a half download in the `staged` form, made by hand, goes on and gives the right SHA-256

#### Steps of F4. The disk

- [ ] **F4.01** `crates/edm-core/src/download/space.rs` lines 1-101 → `blood/edm-engine/edm/engine/space.blood`. Write: `outstanding`, `with_free_space`, `with_largest_file`, `largest_file`, `free_space`. Tests: `a_join_the_disk_cannot_hold_is_refused_before_it_starts_and_its_tracks_kept` in `crates/edm-core/src/download/dash/tests.rs`, `a_join_with_no_room_beside_its_tracks_is_written_into_the_picture` in `crates/edm-core/src/download/dash/tests/in_place.rs`, `a_stream_is_put_into_an_mp4_from_its_segments_by_the_room_there_is` in `crates/edm-core/src/download/hls/remux_tests.rs`.
- [ ] **F4.02** `crates/edm-core/src/download/space.rs` lines 110-211 → `blood/edm-engine/edm/engine/space.blood`. Write: `room_for`. No Rust test found: write one from what the code says.
- [ ] **F4.03** `crates/edm-core/src/download/space.rs` lines 212-315 → `blood/edm-engine/edm/engine/space.blood`. Write: `room_to_join`, `amount`, `same_disk`, `free_space`. Uses: files, C. Tests: `a_file_a_range_only_where_the_folder_is_on_another_disk` in `crates/edm-core/src/download/files/tests.rs`.
- [ ] **F4.04** `crates/edm-core/src/download/space.rs` lines 316-407 → `blood/edm-engine/edm/engine/space.blood`. Write: `largest_file`, `reported_free`. Uses: C. Tests: `a_file_system_that_reports_no_size_is_not_taken_as_full` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F4.05** `crates/edm-core/src/download/space.rs` lines 408-435 → `blood/edm-engine/edm/engine/space.blood`. Write: `free_space`. Uses: C. No Rust test found: write one from what the code says.
- [ ] **F4.06** `crates/edm-core/src/download/ranged/disk.rs` lines 1-120 → `blood/edm-engine/edm/engine/disk.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `begin`, `write`, `so_far`, `allow`. Name already in Blood, compare: `count`. Uses: clock. Tests: `a_second_of_the_name_is_apart` in `crates/edm-core/src/connectors/template/tests.rs`, `no_more_writers_write_at_once_than_the_limit_lets_in` in `crates/edm-core/src/download/ranged/disk/tests.rs`, `a_write_counts_while_it_is_under_way` in `crates/edm-core/src/download/ranged/disk/tests.rs`.
- [ ] **F4.07** `crates/edm-core/src/download/ranged/disk.rs` lines 121-167 → `blood/edm-engine/edm/engine/disk.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `begin`, `write`, `so_far`, `allow`. Name already in Blood, compare: `count`. Uses: clock. Tests: `a_second_of_the_name_is_apart` in `crates/edm-core/src/connectors/template/tests.rs`, `no_more_writers_write_at_once_than_the_limit_lets_in` in `crates/edm-core/src/download/ranged/disk/tests.rs`, `a_write_counts_while_it_is_under_way` in `crates/edm-core/src/download/ranged/disk/tests.rs`.
- [ ] **F4.08** `crates/edm-core/src/download/ranged/disk.rs` lines 168-264 → `blood/edm-engine/edm/engine/disk.blood`. Write: `govern`. Name already in Blood, compare: `limit`, `step`. Tests: `a_connection_near_its_peers_or_alone_or_in_a_trickle_is_kept` in `crates/edm-core/src/download/ranged/helping.rs`, `fewer_writers_that_did_not_help_are_given_back_and_not_tried_again_for_a_while` in `crates/edm-core/src/download/ranged/disk/tests.rs`, `writers_held_back_are_let_in_once_the_disk_is_idle_again` in `crates/edm-core/src/download/ranged/disk/tests.rs`.
- [ ] **F4.09** `crates/edm-core/src/download/ranged/disk.rs` lines 265-311 → `blood/edm-engine/edm/engine/disk.blood`. Write: `watch`. Uses: clock. Tests: `the_rows_cookies_stay_with_its_server_and_its_name_stays` in `crates/edm-core/src/connectors/fetch/tests.rs`, `writes_longer_than_a_window_are_still_held_back` in `crates/edm-core/src/download/ranged/disk/tests.rs`, `only_a_known_file_type_makes_an_address_a_file` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F4.10** `crates/edm-core/src/heap.rs` lines 1-48 → `blood/edm-engine/edm/engine/heap.blood`. Write: `malloc_zone_pressure_relief`. Name already in Blood, compare: `give_back`. Uses: clock, C. Tests: `giving_back_twice_is_harmless` in `crates/edm-core/src/heap.rs`.
- [ ] **F4.11** `crates/edm-core/src/memory.rs` lines 1-120 → `blood/edm-engine/edm/engine/memory.blood`. Write: `apart`, `map`, `unmap`, `alloc`. Name already in Blood, compare: `span`. Uses: C. Tests: `a_span_that_differs_is_described_for_the_trace` in `crates/edm-core/src/download/assemble/seams.rs`, `a_block_keeps_its_bytes_as_it_grows_and_shrinks_across_the_line` in `crates/edm-core/src/memory/tests.rs`, `covers_every_byte_when_the_size_does_not_divide_evenly` in `crates/edm-core/src/plan/tests.rs`.
- [ ] **F4.12** `crates/edm-core/src/memory.rs` lines 121-185 → `blood/edm-engine/edm/engine/memory.blood`. Write: `alloc_zeroed`, `dealloc`, `realloc`. Uses: C. Tests: `a_block_keeps_its_bytes_as_it_grows_and_shrinks_across_the_line` in `crates/edm-core/src/memory/tests.rs`, `zeroed_blocks_are_zero_on_both_sides` in `crates/edm-core/src/memory/tests.rs`, `a_large_block_is_given_back_when_freed` in `crates/edm-core/src/memory/tests.rs`.

#### Steps of F5. Small files

- [ ] **F5.01** `crates/edm-core/src/download/mirrors.rs` lines 1-86 → `blood/edm-engine/edm/engine/mirrors.blood`. Write: `planned_segments`. Uses: files. Tests: `a_file_a_range_only_where_the_folder_is_on_another_disk` in `crates/edm-core/src/download/files/tests.rs`.
- [ ] **F5.02** `crates/edm-core/src/download/mirrors.rs` lines 87-185 → `blood/edm-engine/edm/engine/mirrors.blood`. Write: `agreeing_mirrors`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F5.03** `crates/edm-core/src/download/sidecar.rs` lines 1-122 → `blood/edm-engine/edm/engine/sidecar.blood`. Write: `published_beside`, `ask_one`, `server_of`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F5.04** `crates/edm-core/src/download/sidecar.rs` lines 123-226 → `blood/edm-engine/edm/engine/sidecar.blood`. Write: `fetch_small`, `checksum_beside`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F5.05** `crates/edm-core/src/download/notes.rs` lines 1-115 → `blood/edm-engine/edm/engine/notes.blood`. Write: `checked_beside_note`. Name already in Blood, compare: `is_plain_internet`. Tests: `the_notes_are_named_once_each_in_order` in `crates/edm-core/src/download/notes.rs`, `only_http_to_the_internet_is_plain` in `crates/edm-core/src/download/notes.rs`.
- [ ] **F5.06** `crates/edm-core/src/download/page_stream.rs` lines 1-140 → `blood/edm-engine/edm/engine/page_stream.blood`. Write: `onto`, `stream_headers`, `download_video_stream_with`, `download_numbered_stream_with`. Name already in Blood, compare: `of`. Uses: network. Tests: `a_page_where_a_videos_stream_should_be_is_that_streams_failure` in `crates/edm-core/src/download/tests.rs`, `a_paused_capped_download_resumes_byte_exact` in `crates/edm-core/src/download/tests/capped.rs`, `a_handed_over_sign_in_is_its_downloads_alone_and_for_its_server_alone` in `crates/edm-core/tests/cookies.rs`.
- [ ] **F5.07** `crates/edm-core/src/download/page_stream.rs` lines 141-145 → `blood/edm-engine/edm/engine/page_stream.blood`. Write: `is_stream`. No Rust test found: write one from what the code says.
- [ ] **F5.08** `crates/edm-core/src/download/in_place.rs` lines 1-123 → `blood/edm-engine/edm/engine/in_place.blood`. Write: `drop_spoiled`, `tracks_in_place`, `parts_in_place`, `into_largest`. Uses: files. Tests: `a_track_a_join_in_place_was_cut_short_in_is_fetched_again` in `crates/edm-core/src/download/dash/tests/in_place.rs`.
- [ ] **F5.09** `crates/edm-core/src/download/same.rs` lines 1-118 → `blood/edm-engine/edm/engine/same.blood`. Write: `agree`, `digests_agree`, `file_of`, `already_here`. Uses: files. Tests: `the_same_name_size_and_etag_as_a_finished_file_is_asked_about` in `crates/edm-core/src/download/same/tests.rs`, `another_size_or_etag_is_not_asked_about` in `crates/edm-core/src/download/same/tests.rs`, `a_file_already_in_the_folder_is_asked_about` in `crates/edm-core/src/download/same/tests.rs`.
- [ ] **F5.10** `crates/edm-core/src/download/per_site.rs` lines 1-84 → `blood/edm-engine/edm/engine/per_site.blood`. Write: `refuses_unrouted`, `tries`, `proxy_for`, `no_route_through_system_proxy`, `connections_for`. Tests: `under_the_computers_proxy_only_a_proxy_in_force_with_no_address_refuses` in `crates/edm-core/src/download/tests.rs`, `a_cap_beats_a_server_that_throttles_every_response` in `crates/edm-core/src/download/tests/capped.rs`, `a_dropped_connection_is_asked_again_at_once_then_within_two_seconds` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **F5.11** `crates/edm-core/src/download/per_site.rs` lines 85-110 → `blood/edm-engine/edm/engine/per_site.blood`. Write: `connections_ceiling_for`, `site_limits`. Tests: `automatic_connections_raise_the_ceiling_but_not_past_a_sites_limit` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F5.12** `crates/edm-core/src/download/unwritten.rs` lines 1-53 → `blood/edm-engine/edm/engine/unwritten.blood`. Write: `left_unwritten_in_rust`, `read_not_written`. Name already in Blood, compare: `count`, `left_unwritten`. Tests: `an_attempt_counts_what_it_read_and_did_not_write` in `crates/edm-core/src/download/unwritten.rs`, `counted_bytes_add_to_the_total` in `crates/edm-core/src/download/unwritten.rs`, `two_files_finishing_at_once_never_share_a_name` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F5.13** `crates/edm-core/src/download.rs` lines 1-120 → `blood/edm-engine/edm/engine/download.blood`. Part 1 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `came`, `left`, `staged`. Name already in Blood, compare: `time_left`, `held`. Uses: files. Tests: `a_turn_waits_for_one_given_back` in `crates/edm-core/src/heavy.rs`, `what_is_used_survives_a_restart` in `crates/edm-core/src/quota.rs`, `a_period_begun_in_the_future_is_stale_and_a_corrupt_one_is_harmless` in `crates/edm-core/src/quota.rs`.
- [ ] **F5.14** `crates/edm-core/src/download.rs` lines 121-240 → `blood/edm-engine/edm/engine/download.blood`. Part 2 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `came`, `left`, `staged`. Name already in Blood, compare: `time_left`, `held`. Uses: files. Tests: `a_turn_waits_for_one_given_back` in `crates/edm-core/src/heavy.rs`, `what_is_used_survives_a_restart` in `crates/edm-core/src/quota.rs`, `a_period_begun_in_the_future_is_stale_and_a_corrupt_one_is_harmless` in `crates/edm-core/src/quota.rs`.
- [ ] **F5.15** `crates/edm-core/src/download.rs` lines 241-360 → `blood/edm-engine/edm/engine/download.blood`. Part 3 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `came`, `left`, `staged`. Name already in Blood, compare: `time_left`, `held`. Uses: files. Tests: `a_turn_waits_for_one_given_back` in `crates/edm-core/src/heavy.rs`, `what_is_used_survives_a_restart` in `crates/edm-core/src/quota.rs`, `a_period_begun_in_the_future_is_stale_and_a_corrupt_one_is_harmless` in `crates/edm-core/src/quota.rs`.
- [ ] **F5.16** `crates/edm-core/src/download.rs` lines 361-474 → `blood/edm-engine/edm/engine/download.blood`. Part 4 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `came`, `left`, `staged`. Name already in Blood, compare: `time_left`, `held`. Uses: files. Tests: `a_turn_waits_for_one_given_back` in `crates/edm-core/src/heavy.rs`, `what_is_used_survives_a_restart` in `crates/edm-core/src/quota.rs`, `a_period_begun_in_the_future_is_stale_and_a_corrupt_one_is_harmless` in `crates/edm-core/src/quota.rs`.
- [ ] **F5.17** `crates/edm-core/src/download.rs` lines 475-536 → `blood/edm-engine/edm/engine/download.blood`. Write: `note_first_byte`, `split_worth`, `ledger`, `open_ledger`, `source`. Uses: files. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_login_in_a_webdav_address_goes_on_with_it` in `crates/edm-core/src/webdav.rs`, `a_file_a_range_only_where_the_folder_is_on_another_disk` in `crates/edm-core/src/download/files/tests.rs`.
- [ ] **F5.18** `crates/edm-core/src/download.rs` lines 537-656 → `blood/edm-engine/edm/engine/download.blood`. Write: `download`, `download_reporting`. Name already in Blood, compare: `fetched`. Uses: network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_alike_periods_of_a_stream_play_through_in_order_in_one_file` in `crates/edm-core/src/download/dash/tests.rs`, `a_stream_being_joined_names_its_row_and_reports_its_bytes` in `crates/edm-core/src/download/dash/tests/listed.rs`.
- [ ] **F5.19** `crates/edm-core/src/download.rs` lines 657-700 → `blood/edm-engine/edm/engine/download.blood`. Write: `fetched_once_more_if_changed`, `html_name`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F5.20** `crates/edm-core/src/download/assemble.rs` lines 1-114 → `blood/edm-engine/edm/engine/assemble.blood`. Write: `join_parts`. Uses: files. Tests: `each_part_is_joined_no_further_than_its_span` in `crates/edm-core/src/download/assemble.rs`, `a_part_taken_away_fails_the_join_rather_than_shortening_the_file` in `crates/edm-core/src/download/tests.rs`, `a_cancel_stops_a_join_part_way` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F5.21** `crates/edm-core/src/download/assemble.rs` lines 115-201 → `blood/edm-engine/edm/engine/assemble.blood`. Write: `sync_after`, `copy_parts`, `copy_pieces`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F5.22** `crates/edm-core/src/download/assemble.rs` lines 202-252 → `blood/edm-engine/edm/engine/assemble.blood`. Write: `copy_parts_blocking`. Uses: files. Tests: `each_part_is_joined_no_further_than_its_span` in `crates/edm-core/src/download/assemble.rs`.
- [ ] **F5.23** `crates/edm-core/src/download/assemble.rs` lines 253-368 → `blood/edm-engine/edm/engine/assemble.blood`. Write: `assemble`. Uses: files. Tests: `a_changed_connection_setting_does_not_corrupt_a_resumed_download` in `crates/edm-core/tests/download.rs`.
- [ ] **F5.24** `crates/edm-core/src/download/assemble.rs` lines 369-383 → `blood/edm-engine/edm/engine/assemble.blood`. Name already in Blood, compare: `finish`. Tests: `a_cancelled_download_is_not_assembled` in `crates/edm-core/src/download/tests.rs`, `a_stream_is_named_after_the_pages_title_not_its_playlists_folder` in `crates/edm-core/src/stream/tests.rs`, `a_message_reads_back_by_field_number` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **F5.25** `crates/edm-core/src/download/assemble.rs` lines 384-490 → `blood/edm-engine/edm/engine/assemble.blood`. Write: `finish_held`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F5.26** `crates/edm-core/src/download/assemble/across.rs` lines 1-86 → `blood/edm-engine/edm/engine/assemble_across.blood`. Write: `copy_across`, `system_copy`. Uses: files. Tests: `a_copy_to_another_drive_is_held_to_its_span_and_stops_part_way_on_a_cancel` in `crates/edm-core/src/download/assemble/across.rs`, `a_move_across_disks_is_whole_or_absent_and_a_leftover_is_only_noted` in `crates/edm-core/src/torrent/tests.rs`.
- [ ] **F5.27** `crates/edm-core/src/download/assemble/across.rs` lines 87-153 → `blood/edm-engine/edm/engine/assemble_across.blood`. Write: `progress`. Uses: files, C. Tests: `a_row_taken_in_touches_no_file_here` in `crates/edm-core/src/queue/adopt.rs`, `a_row_forgets_its_sign_in` in `crates/edm-core/src/queue/preview_tests.rs`, `rows_with_nothing_rare_share_one_block_and_are_saved_as_before` in `crates/edm-core/src/queue/rare.rs`.
- [ ] **F5.28** `crates/edm-core/src/download/assemble/seams.rs` lines 1-140 → `blood/edm-engine/edm/engine/assemble_seams.blood`. Write: `hand_on`, `check_seams`, `begin`, `done`, `ask_handed`. Uses: network. Tests: `the_ranges_under_a_span_are_named` in `crates/edm-core/src/download/assemble/seams.rs`, `a_power_cut_that_lost_more_than_the_checked_end_is_repaired_whole` in `crates/edm-core/tests/download.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **F5.29** `crates/edm-core/src/download/assemble/seams.rs` lines 141-256 → `blood/edm-engine/edm/engine/assemble_seams.blood`. Write: `ask_left`, `ask`, `ask_all`. Name already in Blood, compare: `claim`. Uses: network. Tests: `two_files_finishing_at_once_never_share_a_name` in `crates/edm-core/src/download/tests.rs`, `a_server_that_holds_each_connection_down_gets_more_than_eight` in `crates/edm-core/tests/grow.rs`, `an_unknown_total_or_eta_is_null_rather_than_zero` in `crates/edm-core/tests/wire.rs`.
- [ ] **F5.30** `crates/edm-core/src/download/assemble/seams.rs` lines 257-372 → `blood/edm-engine/edm/engine/assemble_seams.blood`. Write: `span_agrees`. Uses: network, clock. No Rust test found: write one from what the code says.
- [ ] **F5.31** `crates/edm-core/src/download/assemble/seams.rs` lines 373-464 → `blood/edm-engine/edm/engine/assemble_seams.blood`. Write: `difference`, `shifted`, `ranges_under`, `bytes_at`. Tests: `a_span_that_differs_is_described_for_the_trace` in `crates/edm-core/src/download/assemble/seams.rs`, `the_ranges_under_a_span_are_named` in `crates/edm-core/src/download/assemble/seams.rs`, `a_power_cut_that_lost_a_block_before_written_ones_is_repaired_not_restarted` in `crates/edm-core/tests/download.rs`.
- [ ] **F5.32** `crates/edm-core/src/download/assemble/seams.rs` lines 465-516 → `blood/edm-engine/edm/engine/assemble_seams.blood`. Write: `leads_on_disk`, `span_on_disk`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F5.33** `crates/edm-core/src/download/files.rs` lines 1-106 → `blood/edm-engine/edm/engine/files.blood`. Write: `part_path`, `staged_path`, `stage_by_range`, `sparse`. Name already in Blood, compare: `range_path`. Uses: files, C. Tests: `a_part_taken_away_fails_the_join_rather_than_shortening_the_file` in `crates/edm-core/src/download/tests.rs`, `a_cancelled_download_is_not_assembled` in `crates/edm-core/src/download/tests.rs`, `a_cancel_stops_a_join_part_way` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F5.34** `crates/edm-core/src/download/files.rs` lines 107-160 → `blood/edm-engine/edm/engine/files.blood`. Write: `slow_part_writes_to`, `thrashing_part_writes_at`, `most_part_writes_at_once`, `as_slow_as_the_disk`. Name already in Blood, compare: `ledger_path`. Uses: clock. Tests: `a_disk_that_slows_with_more_writers_is_given_fewer` in `crates/edm-core/tests/thrashing_disk.rs`, `a_slow_disk_slows_the_download_and_does_not_grow_its_memory` in `crates/edm-core/tests/slow_disk.rs`.
- [ ] **F5.35** `crates/edm-core/src/download/files.rs` lines 161-198 → `blood/edm-engine/edm/engine/files.blood`. Write: `ledger_text`, `ledger_text_in_rust`, `ledger_done`, `ledger_done_in_rust`. Name already in Blood, compare: `put`. Uses: files. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **F5.36** `crates/edm-core/src/download/files.rs` lines 199-258 → `blood/edm-engine/edm/engine/files.blood`. Name already in Blood, compare: `read_ledger`, `synced_path`, `read_synced`, `mark_synced`, `settled`. Uses: files. Tests: `a_stop_s_sync_is_waited_for_and_writes_its_mark` in `crates/edm-core/src/download/files/tests.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_spike_moves_the_figure_without_becoming_it` in `crates/edm-core/src/progress/tests.rs`.
- [ ] **F5.37** `crates/edm-core/src/download/files.rs` lines 265-363 → `blood/edm-engine/edm/engine/files.blood`. Write: `sync_and_mark`, `forget_synced`, `staged_index`, `adopt_part`, `writable`. Uses: files. Tests: `a_range_files_name_gives_its_index` in `crates/edm-core/src/download/files/tests.rs`, `a_stop_s_sync_is_waited_for_and_writes_its_mark` in `crates/edm-core/src/download/files/tests.rs`.
- [ ] **F5.38** `crates/edm-core/src/download/files.rs` lines 364-414 → `blood/edm-engine/edm/engine/files.blood`. Write: `candidates`, `free_name`, `nth_free_name`, `nth_free_name_with`, `all_taken`. Uses: files. Tests: `the_free_name_is_the_one_a_claim_takes` in `crates/edm-core/src/download/tests.rs`, `a_sound_language_asked_for_picks_its_dub_or_else_the_main_sound` in `crates/edm-core/src/dash/tests.rs`, `equal_renditions_are_taken_in_the_order_the_playlist_lists_them` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F5.39** `crates/edm-core/src/download/files.rs` lines 415-470 → `blood/edm-engine/edm/engine/files.blood`. Write: `claim_dir`, `claim_path`, `set_server_date`. Uses: files. Tests: `two_files_finishing_at_once_never_share_a_name` in `crates/edm-core/src/download/tests.rs`, `the_free_name_is_the_one_a_claim_takes` in `crates/edm-core/src/download/tests.rs`, `a_folder_already_there_is_not_moved_onto` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F5.40** `crates/edm-core/src/download/ranged.rs` lines 1-120 → `blood/edm-engine/edm/engine/ranged.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `watch`, `watch_estimating`, `adopt_staged`. Uses: network, clock. Tests: `only_a_known_file_type_makes_an_address_a_file` in `crates/edm-core/src/download/tests.rs`, `the_rows_cookies_stay_with_its_server_and_its_name_stays` in `crates/edm-core/src/connectors/fetch/tests.rs`, `writes_longer_than_a_window_are_still_held_back` in `crates/edm-core/src/download/ranged/disk/tests.rs`.
- [ ] **F5.41** `crates/edm-core/src/download/ranged.rs` lines 121-179 → `blood/edm-engine/edm/engine/ranged.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `watch`, `watch_estimating`, `adopt_staged`. Uses: network, clock. Tests: `only_a_known_file_type_makes_an_address_a_file` in `crates/edm-core/src/download/tests.rs`, `the_rows_cookies_stay_with_its_server_and_its_name_stays` in `crates/edm-core/src/connectors/fetch/tests.rs`, `writes_longer_than_a_window_are_still_held_back` in `crates/edm-core/src/download/ranged/disk/tests.rs`.
- [ ] **F5.42** `crates/edm-core/src/download/ranged.rs` lines 180-275 → `blood/edm-engine/edm/engine/ranged.blood`. Write: `adopt_ranges`, `adopt_into_staged`, `preallocate`, `release_staged`. Uses: files. Tests: `a_staged_file_takes_its_room_only_as_bytes_land` in `crates/edm-core/src/download/files/tests.rs`.
- [ ] **F5.43** `crates/edm-core/src/download/ranged.rs` lines 276-428 → `blood/edm-engine/edm/engine/ranged.blood`. Name already in Blood, compare: `run`. Uses: network, clock. No Rust test found: write one from what the code says.
- [ ] **F5.44** `crates/edm-core/src/download/ranged.rs` lines 429-539 → `blood/edm-engine/edm/engine/ranged.blood`. Write: `ended`, `fetch_left`, `in_order`. Name already in Blood, compare: `take`. Uses: network, clock. Tests: `an_idle_one_is_ended` in `crates/edm-core/tests/connectors.rs`, `trying_downloads_nothing` in `crates/edm-core/tests/connectors.rs`, `a_mirror_that_limits_connections_and_requests_is_fetched_faster_than_one_connection` in `crates/edm-core/tests/limits.rs`.
- [ ] **F5.45** `crates/edm-core/src/download/ranged.rs` lines 540-638 → `blood/edm-engine/edm/engine/ranged.blood`. Write: `first_from`, `limited_work`, `fetch_chain`, `stopped_synced`. Name already in Blood, compare: `give_back`. Uses: files, network, clock. Tests: `giving_back_twice_is_harmless` in `crates/edm-core/src/heap.rs`.
- [ ] **F5.46** `crates/edm-core/src/download/ranged.rs` lines 639-759 → `blood/edm-engine/edm/engine/ranged.blood`. Write: `fetch_segment`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F5.47** `crates/edm-core/src/download/ranged/attempt.rs` lines 1-120 → `blood/edm-engine/edm/engine/attempt.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `attempt_segment`. Uses: files, network, clock. No Rust test found: write one from what the code says.
- [ ] **F5.48** `crates/edm-core/src/download/ranged/attempt.rs` lines 121-240 → `blood/edm-engine/edm/engine/attempt.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `attempt_segment`. Uses: files, network, clock. No Rust test found: write one from what the code says.
- [ ] **F5.49** `crates/edm-core/src/download/ranged/attempt.rs` lines 241-241 → `blood/edm-engine/edm/engine/attempt.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `attempt_segment`. Uses: files, network, clock. No Rust test found: write one from what the code says.
- [ ] **F5.50** `crates/edm-core/src/download/ranged/attempt.rs` lines 242-386 → `blood/edm-engine/edm/engine/attempt.blood`. Write: `plan_attempt`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **F5.51** `crates/edm-core/src/download/ranged/attempt.rs` lines 387-457 → `blood/edm-engine/edm/engine/attempt.blood`. Write: `open_answer`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F5.52** `crates/edm-core/src/download/ranged/attempt.rs` lines 458-525 → `blood/edm-engine/edm/engine/attempt.blood`. Write: `send_range`. Uses: network, clock. No Rust test found: write one from what the code says.
- [ ] **F5.53** `crates/edm-core/src/download/ranged/attempt.rs` lines 526-603 → `blood/edm-engine/edm/engine/attempt.blood`. Write: `check_answer`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F5.54** `crates/edm-core/src/download/ranged/attempt.rs` lines 604-729 → `blood/edm-engine/edm/engine/attempt.blood`. Write: `tail_checked`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F5.55** `crates/edm-core/src/download/ranged/attempt/reading.rs` lines 1-116 → `blood/edm-engine/edm/engine/attempt_reading.blood`. Write: `read`, `drain`. Tests: `a_download_added_while_others_run_is_picked_up_by_the_running_scheduler` in `crates/edm-core/tests/queue.rs`.
- [ ] **F5.56** `crates/edm-core/src/download/ranged/attempt/reading.rs` lines 117-225 → `blood/edm-engine/edm/engine/attempt_reading.blood`. Write: `judge_window`, `next_chunk`. Uses: network, clock. No Rust test found: write one from what the code says.
- [ ] **F5.57** `crates/edm-core/src/download/ranged/attempt/reading.rs` lines 226-346 → `blood/edm-engine/edm/engine/attempt_reading.blood`. Write: `keep_lead`, `checked`, `put_chunk`. Uses: clock. Tests: `a_checksum_file_gives_the_digest_it_lists_for_this_file` in `crates/edm-core/src/checksum/tests.rs`, `how_much_and_from_whom` in `crates/edm-core/src/connectors/resolved/tests.rs`, `a_file_comes_over_tls_asked_for_or_from_the_first_byte` in `crates/edm-core/src/ftp/tls_tests.rs`.
- [ ] **F5.58** `crates/edm-core/src/download/ranged/attempt/reading.rs` lines 347-425 → `blood/edm-engine/edm/engine/attempt_reading.blood`. Write: `pass_limit`, `count_unwritten`. Name already in Blood, compare: `finish`. Uses: clock. Tests: `a_cancelled_download_is_not_assembled` in `crates/edm-core/src/download/tests.rs`, `a_stream_is_named_after_the_pages_title_not_its_playlists_folder` in `crates/edm-core/src/stream/tests.rs`, `a_message_reads_back_by_field_number` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **F5.59** `crates/edm-core/src/download/ranged/attempt/reading.rs` lines 426-513 → `blood/edm-engine/edm/engine/attempt_reading.blood`. Write: `end`. No Rust test found: write one from what the code says.
- [ ] **F5.60** `crates/edm-core/src/download/ranged/connection.rs` lines 1-120 → `blood/edm-engine/edm/engine/connection.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Name already in Blood, compare: `work`. Uses: network, clock. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_folder_name_windows_cannot_make_is_refused_everywhere` in `crates/edm-core/src/category/tests.rs`, `seams_that_differ_when_asked_for_again_restart_the_file_on_one_connection` in `crates/edm-core/tests/seam_check.rs`.
- [ ] **F5.61** `crates/edm-core/src/download/ranged/connection.rs` lines 121-173 → `blood/edm-engine/edm/engine/connection.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Name already in Blood, compare: `work`. Uses: network, clock. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_folder_name_windows_cannot_make_is_refused_everywhere` in `crates/edm-core/src/category/tests.rs`, `seams_that_differ_when_asked_for_again_restart_the_file_on_one_connection` in `crates/edm-core/tests/seam_check.rs`.
- [ ] **F5.62** `crates/edm-core/src/download/ranged/connection.rs` lines 174-290 → `blood/edm-engine/edm/engine/connection.blood`. Write: `wait_for_range`. Name already in Blood, compare: `next_range`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **F5.63** `crates/edm-core/src/download/ranged/connection.rs` lines 291-352 → `blood/edm-engine/edm/engine/connection.blood`. Name already in Blood, compare: `fetched`. Tests: `a_join_the_disk_cannot_hold_is_refused_before_it_starts_and_its_tracks_kept` in `crates/edm-core/src/download/dash/tests.rs`, `the_alike_periods_of_a_stream_play_through_in_order_in_one_file` in `crates/edm-core/src/download/dash/tests.rs`, `a_join_with_no_room_beside_its_tracks_is_written_into_the_picture` in `crates/edm-core/src/download/dash/tests/in_place.rs`.
- [ ] **F5.64** `crates/edm-core/src/download/ranged/halving.rs` lines 1-34 → `blood/edm-engine/edm/engine/halving.blood`. Write: `first_to_halve`. Tests: `the_slowest_is_halved_first_or_in_file_order_the_nearest_the_start` in `crates/edm-core/src/download/ranged/halving.rs`.
- [ ] **F5.65** `crates/edm-core/src/download/ranged/halving.rs` lines 35-144 → `blood/edm-engine/edm/engine/halving.blood`. Name already in Blood, compare: `split_largest`. Uses: files, clock. No Rust test found: write one from what the code says.
- [ ] **F5.66** `crates/edm-core/src/download/ranged/helping.rs` lines 1-135 → `blood/edm-engine/edm/engine/helping.blood`. Write: `slow_enough_to_help`, `grow`. Uses: clock. Tests: `an_hls_transport_stream_picture_and_packed_aac_sound_are_joined_into_one_mp4` in `crates/edm-core/src/download/dash/tests/hls_pairs.rs`, `waiting_grows_with_each_attempt_and_stops_growing` in `crates/edm-core/src/retry/tests.rs`, `a_live_pair_that_cannot_be_joined_keeps_the_picture` in `crates/edm-core/tests/hls_cover.rs`.
- [ ] **F5.67** `crates/edm-core/src/download/ranged/helping.rs` lines 136-227 → `blood/edm-engine/edm/engine/helping.blood`. Write: `growing`, `raised`, `rate_over`, `ends`. Name already in Blood, compare: `open`. Uses: clock. Tests: `a_connection_is_kept_only_where_it_raised_the_whole` in `crates/edm-core/src/download/ranged/helping.rs`, `a_staged_file_takes_its_room_only_as_bytes_land` in `crates/edm-core/src/download/files/tests.rs`, `a_server_that_refuses_extra_connections_still_gets_the_file_whole` in `crates/edm-core/tests/speed.rs`.
- [ ] **F5.68** `crates/edm-core/src/download/ranged/helping.rs` lines 228-291 → `blood/edm-engine/edm/engine/helping.blood`. Write: `over`, `stalled`, `holds_the_end`, `fetching`, `still_to_come`. Uses: clock. Tests: `a_connection_near_its_peers_or_alone_or_in_a_trickle_is_kept` in `crates/edm-core/src/download/ranged/helping.rs`, `a_range_of_no_stated_end_still_has_bytes_to_come` in `crates/edm-core/src/download/ranged/helping.rs`, `a_range_whose_answer_is_on_its_way_is_not_halved_for_it` in `crates/edm-core/tests/halving.rs`.
- [ ] **F5.69** `crates/edm-core/src/download/ranged/helping.rs` lines 292-313 → `blood/edm-engine/edm/engine/helping.blood`. Write: `behind`. Tests: `a_connection_far_behind_its_peers_is_dropped_however_many_there_are` in `crates/edm-core/src/download/ranged/helping.rs`, `a_connection_near_its_peers_or_alone_or_in_a_trickle_is_kept` in `crates/edm-core/src/download/ranged/helping.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **F5.70** `crates/edm-core/src/download/ranged/limits.rs` lines 1-120 → `blood/edm-engine/edm/engine/limits.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `limited`, `found`, `turned_away`, `wait_left`. Name already in Blood, compare: `sent`. Uses: clock. Tests: `only_a_limit_on_how_often_holds_the_next_request_back` in `crates/edm-core/src/download/ranged/limits.rs`, `refusals_of_requests_sent_together_do_not_lengthen_the_wait` in `crates/edm-core/src/download/ranged/limits.rs`, `connections_a_server_holds_unanswered_step_aside_for_the_served` in `crates/edm-core/src/download/tests/capped.rs`.
- [ ] **F5.71** `crates/edm-core/src/download/ranged/limits.rs` lines 121-170 → `blood/edm-engine/edm/engine/limits.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `limited`, `found`, `turned_away`, `wait_left`. Name already in Blood, compare: `sent`. Uses: clock. Tests: `only_a_limit_on_how_often_holds_the_next_request_back` in `crates/edm-core/src/download/ranged/limits.rs`, `refusals_of_requests_sent_together_do_not_lengthen_the_wait` in `crates/edm-core/src/download/ranged/limits.rs`, `connections_a_server_holds_unanswered_step_aside_for_the_served` in `crates/edm-core/src/download/tests/capped.rs`.
- [ ] **F5.72** `crates/edm-core/src/download/ranged/limits.rs` lines 171-245 → `blood/edm-engine/edm/engine/limits.blood`. Write: `ready`, `check_later`, `take_due`, `rejoin`, `reach_from`. Uses: clock. Tests: `no_mirror_agreeing_with_the_document_is_refused` in `crates/edm-core/tests/metalink.rs`.
- [ ] **F5.73** `crates/edm-core/src/download/ranged/limits.rs` lines 246-364 → `blood/edm-engine/edm/engine/limits.blood`. Write: `continue_into`, `free`, `runs_of`. Uses: clock. Tests: `a_join_with_no_room_beside_its_tracks_is_written_into_the_picture` in `crates/edm-core/src/download/dash/tests/in_place.rs`, `automatic_connections_raise_the_ceiling_but_not_past_a_sites_limit` in `crates/edm-core/src/download/tests.rs`, `a_download_never_needs_twice_its_own_size_on_disk` in `crates/edm-core/tests/download.rs`.
- [ ] **F5.74** `crates/edm-core/src/download/ranged/limits.rs` lines 365-493 → `blood/edm-engine/edm/engine/limits.blood`. Write: `pick_limited`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **F5.75** `crates/edm-core/src/download/ranged/limits.rs` lines 494-563 → `blood/edm-engine/edm/engine/limits.blood`. Name already in Blood, compare: `cut`. Uses: files, clock. No Rust test found: write one from what the code says.
- [ ] **F5.76** `crates/edm-core/src/download/ranged/segment.rs` lines 1-113 → `blood/edm-engine/edm/engine/segment.blood`. Write: `steps_aside`, `paced_wait`. Name already in Blood, compare: `settled`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_stop_s_sync_is_waited_for_and_writes_its_mark` in `crates/edm-core/src/download/files/tests.rs`, `a_spike_moves_the_figure_without_becoming_it` in `crates/edm-core/src/progress/tests.rs`.
- [ ] **F5.77** `crates/edm-core/src/download/types.rs` lines 1-112 → `blood/edm-engine/edm/engine/types.blood`. Write: its types and constants. No Rust test found: write one from what the code says.

#### Steps of F6. Video in pieces: HLS and DASH

- [ ] **F6.01** `crates/edm-core/src/download/hls_text.rs` lines 1-136 → `blood/edm-engine/edm/engine/hls_text.blood`. Write: `is_empty`, `timed`, `timed_on`, `of_hls`. Name already in Blood, compare: `near`. Tests: `only_http_to_the_internet_is_plain` in `crates/edm-core/src/download/notes.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_segment_after_a_discontinuity_is_moved_as_the_pictures_stretch_was` in `crates/edm-core/src/download/hls_text/tests.rs`.
- [ ] **F6.02** `crates/edm-core/src/download/hls_text.rs` lines 137-239 → `blood/edm-engine/edm/engine/hls_text.blood`. Write: `timed`, `timed_across`, `timestamp_map`, `segment_of`, `stretches_of`. Tests: `a_segments_timestamp_map_is_read_from_its_header_alone` in `crates/edm-core/src/download/hls_text/tests.rs`, `a_manifests_huge_numbers_are_no_panic` in `crates/edm-core/src/dash/tests.rs`, `a_manifests_size_is_exact_from_its_ranges_else_about` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **F6.03** `crates/edm-core/src/download/hls_text.rs` lines 240-347 → `blood/edm-engine/edm/engine/hls_text.blood`. Write: `fetch`, `rendition`, `piece`. Uses: network. Tests: `a_part_taken_away_fails_the_join_rather_than_shortening_the_file` in `crates/edm-core/src/download/tests.rs`, `the_table_of_agents_is_bounded` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `a_stream_served_only_to_its_page_downloads_with_the_referrer` in `crates/edm-core/tests/hls.rs`.
- [ ] **F6.04** `crates/edm-core/src/download/hls_sealed.rs` lines 1-101 → `blood/edm-engine/edm/engine/hls_sealed.blood`. Name already in Blood, compare: `clear`. Uses: files. Tests: `the_queue_and_its_secrets_stay_bare_lists_and_read_back_the_same_rows` in `crates/edm-core/src/queue/journal/tests.rs`, `rows_with_nothing_rare_share_one_block_and_are_saved_as_before` in `crates/edm-core/src/queue/rare.rs`, `a_key_is_followed_switched_off_or_refused_by_its_method` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.05** `crates/edm-core/src/download/hls.rs` lines 1-127 → `blood/edm-engine/edm/engine/hls.blood`. Write: `download_stream`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.06** `crates/edm-core/src/download/hls.rs` lines 128-215 → `blood/edm-engine/edm/engine/hls.blood`. Write: `first_segment_is`, `or_stop`. Uses: files, network, clock. No Rust test found: write one from what the code says.
- [ ] **F6.07** `crates/edm-core/src/download/hls.rs` lines 216-305 → `blood/edm-engine/edm/engine/hls.blood`. Write: `next_or_stop`, `next`, `remux_ts`. Name already in Blood, compare: `new`. Uses: clock. Tests: `segments_that_cannot_be_gathered_are_left_for_the_ordinary_join` in `crates/edm-core/src/download/hls/coverage_tests.rs`, `a_stream_is_put_into_an_mp4_from_its_segments_by_the_room_there_is` in `crates/edm-core/src/download/hls/remux_tests.rs`.
- [ ] **F6.08** `crates/edm-core/src/download/hls.rs` lines 306-420 → `blood/edm-engine/edm/engine/hls.blood`. Write: `remux_ts_with`, `kept_as_ts`, `room_to_free`, `every_one_is_there`, `remux_wanted`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F6.09** `crates/edm-core/src/download/hls.rs` lines 421-537 → `blood/edm-engine/edm/engine/hls.blood`. Write: `ts_stem`, `resolve_stream`. Uses: network. Tests: `a_ts_name_loses_its_extension_in_any_case` in `crates/edm-core/src/download/tests.rs`.
- [ ] **F6.10** `crates/edm-core/src/download/hls.rs` lines 538-658 → `blood/edm-engine/edm/engine/hls.blood`. Write: `live_pair_beyond`, `sealed_pair_beyond`, `resolve_pair`, `joinable`, `live_sound`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F6.11** `crates/edm-core/src/download/hls.rs` lines 659-723 → `blood/edm-engine/edm/engine/hls.blood`. Write: `fetch_playlist`, `keep_only_parts_of`. Uses: files, network, clock. No Rust test found: write one from what the code says.
- [ ] **F6.12** `crates/edm-core/src/download/hls/live.rs` lines 1-120 → `blood/edm-engine/edm/engine/hls_live.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `record_live`. Uses: files, network, clock. No Rust test found: write one from what the code says.
- [ ] **F6.13** `crates/edm-core/src/download/hls/live.rs` lines 121-188 → `blood/edm-engine/edm/engine/hls_live.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `record_live`. Uses: files, network, clock. No Rust test found: write one from what the code says.
- [ ] **F6.14** `crates/edm-core/src/download/hls/live.rs` lines 189-207 → `blood/edm-engine/edm/engine/hls_live.blood`. Name already in Blood, compare: `open`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F6.15** `crates/edm-core/src/download/hls/live.rs` lines 208-323 → `blood/edm-engine/edm/engine/hls_live.blood`. Write: `round`. Uses: network. Tests: `a_link_is_left_out` in `crates/edm-core/src/connectors/install/tests.rs`, `a_cue_is_timed_from_the_files_first_time_by_its_segments_map` in `crates/edm-core/src/download/hls_text/tests.rs`, `connections_failing_together_ask_apart_once_the_waits_are_long` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **F6.16** `crates/edm-core/src/download/hls/live.rs` lines 324-366 → `blood/edm-engine/edm/engine/hls_live.blood`. Write: `join_live`, `media_stem`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F6.17** `crates/edm-core/src/download/hls/live_sealed.rs` lines 1-123 → `blood/edm-engine/edm/engine/hls_live_sealed.blood`. Write: `clear_in_place`. Name already in Blood, compare: `place`. Uses: files. Tests: `a_made_category_comes_before_the_built_in_kinds_and_stays_one_folder` in `crates/edm-core/src/category/tests.rs`, `a_new_one_answers_a_link` in `crates/edm-core/src/connectors/template/tests.rs`, `a_join_with_no_room_beside_its_tracks_is_written_into_the_picture` in `crates/edm-core/src/download/dash/tests/in_place.rs`.
- [ ] **F6.18** `crates/edm-core/src/download/hls/segments.rs` lines 1-127 → `blood/edm-engine/edm/engine/hls_segments.blood`. Write: `fetch_segments`, `fetch_one_segment`, `fetch_segment_range`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.19** `crates/edm-core/src/download/hls/segments.rs` lines 128-245 → `blood/edm-engine/edm/engine/hls_segments.blood`. Write: `fetch_segment_to`, `open_segment`, `read_segment`, `cut_fragments`. Name already in Blood, compare: `put`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.20** `crates/edm-core/src/download/hls/segments.rs` lines 246-293 → `blood/edm-engine/edm/engine/hls_segments.blood`. Write: `cut_fragments_with`, `join_parts_copy`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F6.21** `crates/edm-core/src/download/hls/steps.rs` lines 1-102 → `blood/edm-engine/edm/engine/hls_steps.blood`. Write: `fetch_keys`, `remuxed_before`, `carried_texts`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.22** `crates/edm-core/src/download/hls/steps.rs` lines 103-199 → `blood/edm-engine/edm/engine/hls_steps.blood`. Write: `gathered_or_fetched`, `cut_or_joined`, `kept_or_cleared`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.23** `crates/edm-core/src/download/hls/steps.rs` lines 200-246 → `blood/edm-engine/edm/engine/hls_steps.blood`. Write: `place_live`. No Rust test found: write one from what the code says.
- [ ] **F6.24** `crates/edm-core/src/dash.rs` lines 1-155 → `blood/edm-engine/edm/engine/dash.blood`. Name already in Blood, compare: `playing_time`. Tests: `a_manifests_huge_numbers_are_no_panic` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **F6.25** `crates/edm-core/src/dash.rs` lines 156-194 → `blood/edm-engine/edm/engine/dash.blood`. Write: `attr`, `num`, `child`, `children`. Name already in Blood, compare: `signature`. Tests: `a_youtube_page_is_read_and_fetched_by_edm_with_no_video_helper` in `crates/edm-core/tests/youtube_own.rs`, `a_track_is_known_by_its_height_or_codec_and_subtitles_are_left_out` in `crates/edm-core/src/dash/tests.rs`, `a_row_that_failed_at_its_very_first_request_takes_the_fresh_address_of_the_same_path` in `crates/edm-core/tests/fresh_link.rs`.
- [ ] **F6.26** `crates/edm-core/src/dash.rs` lines 195-295 → `blood/edm-engine/edm/engine/dash.blood`. Write: `local`, `node_of`, `entity_text`. Name already in Blood, compare: `parse`, `iso_seconds`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_mark_names_the_internet_zone_and_no_sign_in` in `crates/edm-core/src/motw.rs`, `a_webdav_address_is_fetched_over_http_or_https` in `crates/edm-core/src/webdav.rs`.
- [ ] **F6.27** `crates/edm-core/src/dash.rs` lines 296-379 → `blood/edm-engine/edm/engine/dash.blood`. Write: `iso_seconds_in_rust`, `inherited`. Name already in Blood, compare: `join`, `fill`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_finished_file_is_read_from_its_first_bytes` in `crates/edm-core/src/disguise.rs`, `a_chosen_certificate_is_checked_before_it_is_kept` in `crates/edm-core/src/engine_config.rs`.
- [ ] **F6.28** `crates/edm-core/src/dash.rs` lines 380-480 → `blood/edm-engine/edm/engine/dash.blood`. Write: `fill_in_rust`, `byte_range_in_rust`, `pieces_of`, `indexed_of`. Name already in Blood, compare: `byte_range`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_manifests_huge_numbers_are_no_panic` in `crates/edm-core/src/dash/tests.rs`, `a_file_is_cut_into_whole_ranges_with_no_gap_or_overlap` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **F6.29** `crates/edm-core/src/dash.rs` lines 481-588 → `blood/edm-engine/edm/engine/dash.blood`. Write: `mime_of`, `medium_of`. Name already in Blood, compare: `cut`, `base_of`. Tests: `a_queue_file_and_journal_from_before_the_numbers_read_as_they_did` in `crates/edm-core/src/queue/journal/tests.rs`.
- [ ] **F6.30** `crates/edm-core/src/dash.rs` lines 589-695 → `blood/edm-engine/edm/engine/dash.blood`. Write: `candidates`. Tests: `a_sound_language_asked_for_picks_its_dub_or_else_the_main_sound` in `crates/edm-core/src/dash/tests.rs`, `equal_renditions_are_taken_in_the_order_the_playlist_lists_them` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.31** `crates/edm-core/src/dash.rs` lines 696-796 → `blood/edm-engine/edm/engine/dash.blood`. Write: `pick_video`, `pick_audio`. Name already in Blood, compare: `choose`, `plan`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `an_honest_host_is_shown_as_written` in `crates/edm-core/src/lookalike.rs`, `a_sound_language_asked_for_picks_its_dub_or_else_the_main_sound` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **F6.32** `crates/edm-core/src/dash.rs` lines 797-835 → `blood/edm-engine/edm/engine/dash.blood`. Write: `protected_tallest`. No Rust test found: write one from what the code says.
- [ ] **F6.33** `crates/edm-core/src/dash/codecs.rs` lines 1-113 → `blood/edm-engine/edm/engine/dash_codecs.blood`. Write: `fits_in_rust`, `with_a_partner`. Name already in Blood, compare: `fits`, `fits_one`, `joins`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `hashing_reads_more_than_one_buffer` in `crates/edm-core/src/checksum/tests.rs`, `what_each_codec_fits_is_read_from_its_name` in `crates/edm-core/src/dash/codecs/tests.rs`.
- [ ] **F6.34** `crates/edm-core/src/dash/codecs.rs` lines 114-137 → `blood/edm-engine/edm/engine/dash_codecs.blood`. Write: `kept_or_all`. Name already in Blood, compare: `beside`. Tests: `a_webm_picture_no_mp4_holds_is_taken_only_beside_a_sound_matroska_holds` in `crates/edm-core/src/dash/codecs/tests.rs`, `numbered_pieces_are_asked_by_number_and_counted_from_the_first` in `crates/edm-core/src/download/dash/tests.rs`, `a_sound_that_claims_a_length_past_any_real_one_is_refused` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **F6.35** `crates/edm-core/src/dash/periods.rs` lines 1-144 → `blood/edm-engine/edm/engine/dash_periods.blood`. Write: `periods_of`, `unix_seconds`, `live_window_in_rust`. Name already in Blood, compare: `live_window`, `key_of`. Tests: `a_dates_seconds_since_1970_are_read_with_or_without_a_zone` in `crates/edm-core/src/dash/tests.rs`, `a_live_window_holds_the_whole_pieces_the_server_keeps` in `crates/edm-core/src/dash/tests.rs`, `a_sound_language_asked_for_picks_its_dub_or_else_the_main_sound` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **F6.36** `crates/edm-core/src/dash/periods.rs` lines 145-207 → `blood/edm-engine/edm/engine/dash_periods.blood`. Write: `weight`, `append`. Name already in Blood, compare: `heaviest`. Tests: `the_heaviest_group_of_alike_items_wins_the_earliest_among_equals` in `crates/edm-core/src/dash/tests.rs`, `hashing_reads_more_than_one_buffer` in `crates/edm-core/src/checksum/tests.rs`, `one_just_written_is_started_when_it_is_let_go` in `crates/edm-core/tests/connectors.rs`.
- [ ] **F6.37** `crates/edm-core/src/dash/periods.rs` lines 208-269 → `blood/edm-engine/edm/engine/dash_periods.blood`. Name already in Blood, compare: `joined`. Tests: `a_webm_picture_no_mp4_holds_is_taken_only_beside_a_sound_matroska_holds` in `crates/edm-core/src/dash/codecs/tests.rs`, `each_part_is_joined_no_further_than_its_span` in `crates/edm-core/src/download/assemble.rs`, `a_join_the_disk_cannot_hold_is_refused_before_it_starts_and_its_tracks_kept` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **F6.38** `crates/edm-core/src/dash/periods.rs` lines 270-348 → `blood/edm-engine/edm/engine/dash_periods.blood`. Name already in Blood, compare: `keep_periods`, `is_live`. Tests: `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`, `a_joined_track_is_cut_to_the_periods_kept` in `crates/edm-core/src/dash/tests.rs`, `streams_edm_cannot_assemble_itself_are_named` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.39** `crates/edm-core/src/dash/periods.rs` lines 349-414 → `blood/edm-engine/edm/engine/dash_periods.blood`. Write: `live`, `live_track`. Tests: `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`, `a_live_window_holds_the_whole_pieces_the_server_keeps` in `crates/edm-core/src/dash/tests.rs`, `a_live_manifest_lists_the_numbered_pieces_the_clock_says_are_made` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **F6.40** `crates/edm-core/src/dash/pieces.rs` lines 1-113 → `blood/edm-engine/edm/engine/dash_pieces.blood`. Write: `template_pieces`. Name already in Blood, compare: `unreadable`. Tests: `the_queue_companions_sit_beside_the_queue_file_under_their_old_names` in `crates/edm-core/src/paths.rs`, `a_move_across_disks_is_whole_or_absent_and_a_leftover_is_only_noted` in `crates/edm-core/src/torrent/tests.rs`, `a_response_with_unreadable_headers_is_not_retried` in `crates/edm-core/tests/errors.rs`.
- [ ] **F6.41** `crates/edm-core/src/dash/pieces.rs` lines 114-192 → `blood/edm-engine/edm/engine/dash_pieces.blood`. Write: `timeline_pieces`, `range_in`. No Rust test found: write one from what the code says.
- [ ] **F6.42** `crates/edm-core/src/dash/pieces.rs` lines 193-245 → `blood/edm-engine/edm/engine/dash_pieces.blood`. Write: `list_pieces`. No Rust test found: write one from what the code says.
- [ ] **F6.43** `crates/edm-core/src/dash/texts.rs` lines 1-109 → `blood/edm-engine/edm/engine/dash_texts.blood`. Write: `texts_of`, `text_of`. No Rust test found: write one from what the code says.
- [ ] **F6.44** `crates/edm-core/src/download/dash.rs` lines 1-88 → `blood/edm-engine/edm/engine/dash.blood`. Write: `download_dash`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F6.45** `crates/edm-core/src/download/dash.rs` lines 89-167 → `blood/edm-engine/edm/engine/dash.blood`. Write: `check_seams`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F6.46** `crates/edm-core/src/download/dash.rs` lines 168-231 → `blood/edm-engine/edm/engine/dash.blood`. Write: `download_pair`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F6.47** `crates/edm-core/src/download/dash.rs` lines 232-297 → `blood/edm-engine/edm/engine/dash.blood`. Write: `download_media_pair`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F6.48** `crates/edm-core/src/download/dash.rs` lines 298-401 → `blood/edm-engine/edm/engine/dash.blood`. Write: `download_numbered`, `numbered_unread`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.49** `crates/edm-core/src/download/dash.rs` lines 402-485 → `blood/edm-engine/edm/engine/dash.blood`. Write: `any_numbered_piece`, `numbered_address`, `segment_count`, `query_of`, `pieces_of`. Uses: files. Tests: `numbered_pieces_are_asked_by_number_and_counted_from_the_first` in `crates/edm-core/src/download/dash/tests.rs`, `a_file_is_cut_into_whole_ranges_with_no_gap_or_overlap` in `crates/edm-core/src/download/dash/tests.rs`, `a_query_parameter_is_read_by_name` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **F6.50** `crates/edm-core/src/download/dash.rs` lines 486-525 → `blood/edm-engine/edm/engine/dash.blood`. Write: `total_of`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **F6.51** `crates/edm-core/src/download/dash.rs` lines 526-639 → `blood/edm-engine/edm/engine/dash.blood`. Write: `join_tracks`, `join_mp4`, `join_mkv`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.52** `crates/edm-core/src/download/dash.rs` lines 640-667 → `blood/edm-engine/edm/engine/dash.blood`. Write: `size_of_tracks`. Tests: `a_manifests_size_is_exact_from_its_ranges_else_about` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **F6.53** `crates/edm-core/src/download/dash/fetching.rs` lines 1-113 → `blood/edm-engine/edm/engine/dash_fetching.blood`. Write: `fetch_tracks`, `whole_file_in_pieces`, `fetch_track`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.54** `crates/edm-core/src/download/dash/fetching.rs` lines 114-155 → `blood/edm-engine/edm/engine/dash_fetching.blood`. Write: `fetch_piece`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.55** `crates/edm-core/src/download/dash/joins.rs` lines 1-77 → `blood/edm-engine/edm/engine/dash_joins.blood`. Write: `fetch_tracks_shown`, `join_beside`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **F6.56** `crates/edm-core/src/download/dash/joins.rs` lines 78-156 → `blood/edm-engine/edm/engine/dash_joins.blood`. Write: `join_files`. No Rust test found: write one from what the code says.
- [ ] **F6.57** `crates/edm-core/src/download/dash/sealed.rs` lines 1-124 → `blood/edm-engine/edm/engine/dash_sealed.blood`. Write: `hls_track`, `lock_of`, `sealed_locks`, `clear_gathered`, `locks_beside`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F6.58** `crates/edm-core/src/download/dash/sealed.rs` lines 125-176 → `blood/edm-engine/edm/engine/dash_sealed.blood`. Write: `locks_path`. Name already in Blood, compare: `encode`, `decode`. Tests: `locks_read_back_as_they_were_written` in `crates/edm-core/src/download/dash/sealed.rs`, `a_sealed_text_opens_with_its_passphrase_alone` in `crates/edm-core/src/secretstore/passphrase.rs`, `a_changed_ciphertext_is_refused` in `crates/edm-core/src/secretstore/tests.rs`.
- [ ] **F6.59** `crates/edm-core/src/download/dash/text.rs` lines 1-102 → `blood/edm-engine/edm/engine/dash_text.blood`. Write: `fetch`, `timed`, `rendition`. Uses: network. Tests: `a_manifests_size_is_exact_from_its_ranges_else_about` in `crates/edm-core/src/download/dash/tests.rs`, `a_stream_served_only_to_its_page_downloads_with_the_referrer` in `crates/edm-core/tests/hls.rs`, `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **F6.60** `crates/edm-core/src/download/dash_live.rs` lines 1-138 → `blood/edm-engine/edm/engine/dash_live.blood`. Write: `shape_of`, `track_in`, `admits`. Name already in Blood, compare: `key_of`, `take`. Uses: files, network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `hashing_reads_more_than_one_buffer` in `crates/edm-core/src/checksum/tests.rs`, `a_file_comes_over_tls_asked_for_or_from_the_first_byte` in `crates/edm-core/src/ftp/tls_tests.rs`.
- [ ] **F6.61** `crates/edm-core/src/download/dash_live.rs` lines 139-188 → `blood/edm-engine/edm/engine/dash_live.blood`. Write: `pass_over_older`, `remember`, `extension_for`. No Rust test found: write one from what the code says.
- [ ] **F6.62** `crates/edm-core/src/download/dash_live.rs` lines 189-328 → `blood/edm-engine/edm/engine/dash_live.blood`. Write: `record`. Uses: files, network, clock. Tests: `a_recorded_plan_reads_back_as_it_was_written` in `crates/edm-core/src/plan/tests.rs`, `a_record_reads_back_as_written_and_is_always_as_long` in `crates/edm-core/src/youtube/framed/record.rs`, `a_file_is_taken_up_only_where_its_record_agrees` in `crates/edm-core/src/youtube/framed/record.rs`.
- [ ] **F6.63** `crates/edm-core/src/download/dash_live.rs` lines 329-442 → `blood/edm-engine/edm/engine/dash_live.blood`. Write: `begin`, `take_periods`. Uses: files, network. Tests: `a_new_one_answers_a_link` in `crates/edm-core/src/connectors/template/tests.rs`, `a_second_of_the_name_is_apart` in `crates/edm-core/src/connectors/template/tests.rs`, `what_is_no_site_is_refused` in `crates/edm-core/src/connectors/template/tests.rs`.
- [ ] **F6.64** `crates/edm-core/src/download/dash_live.rs` lines 443-497 → `blood/edm-engine/edm/engine/dash_live.blood`. Write: `join_recorded`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **F6.65** `crates/edm-core/src/stream.rs` lines 1-147 → `blood/edm-engine/edm/engine/stream.blood`. Write: `kind_of_in_rust`. Name already in Blood, compare: `kind_of`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_url_or_a_content_type_says_which_kind_of_manifest` in `crates/edm-core/src/stream/tests.rs`, `a_playlist_of_anything_is_read_or_refused` in `crates/edm-core/tests/fuzz.rs`.
- [ ] **F6.66** `crates/edm-core/src/stream.rs` lines 148-255 → `blood/edm-engine/edm/engine/stream.blood`. Name already in Blood, compare: `join`, `attributes`, `attribute`, `lines`, `beyond_dm`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_finished_file_is_read_from_its_first_bytes` in `crates/edm-core/src/disguise.rs`, `a_chosen_certificate_is_checked_before_it_is_kept` in `crates/edm-core/src/engine_config.rs`.
- [ ] **F6.67** `crates/edm-core/src/stream.rs` lines 256-309 → `blood/edm-engine/edm/engine/stream.blood`. Write: `changes_map`, `sample_scrambled`, `last_byte`. Name already in Blood, compare: `byte_range`. Tests: `streams_edm_cannot_assemble_itself_are_named` in `crates/edm-core/src/stream/tests.rs`, `a_manifests_huge_numbers_are_no_panic` in `crates/edm-core/src/dash/tests.rs`, `a_second_initialisation_segment_leads_the_segments_after_it` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.68** `crates/edm-core/src/stream.rs` lines 310-453 → `blood/edm-engine/edm/engine/stream.blood`. Write: `media_playlist`. Tests: `sound_alone_is_named_for_what_its_segments_are` in `crates/edm-core/src/stream/tests.rs`, `a_second_initialisation_segment_leads_the_segments_after_it` in `crates/edm-core/src/stream/tests.rs`, `a_media_playlist_becomes_an_ordered_list_of_segments` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.69** `crates/edm-core/src/stream.rs` lines 454-558 → `blood/edm-engine/edm/engine/stream.blood`. Write: `container_of_head_in_rust`, `found_to_be`. Name already in Blood, compare: `container_of_head`, `name_for`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_stream_is_renamed_for_what_its_segments_turn_out_to_be` in `crates/edm-core/src/stream/tests.rs`, `segments_are_told_apart_by_their_first_bytes` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.70** `crates/edm-core/src/stream.rs` lines 559-628 → `blood/edm-engine/edm/engine/stream.blood`. Write: `titled`, `is_live_in_rust`. Name already in Blood, compare: `iv_for`, `is_live`, `target_duration`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`, `streams_edm_cannot_assemble_itself_are_named` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.71** `crates/edm-core/src/stream.rs` lines 629-691 → `blood/edm-engine/edm/engine/stream.blood`. Write: `target_duration_in_rust`, `protected_key_in_rust`, `decrypt`. Name already in Blood, compare: `protected_key`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_rights_system_key_is_refused_as_copy_protection` in `crates/edm-core/src/stream/tests.rs`, `a_segment_survives_being_encrypted_and_decrypted` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.72** `crates/edm-core/src/stream/master.rs` lines 1-62 → `blood/edm-engine/edm/engine/stream_master.blood`. Write: `audio_playlist`, `audio_uri_in_rust`, `ungrouped_audio_playlist`. Name already in Blood, compare: `describes_video`, `audio_uri`. Tests: `a_silent_rendition_naming_no_group_plays_with_the_masters_sound` in `crates/edm-core/src/stream/reddit_tests.rs`, `a_reddit_rendition_is_picked_with_its_sound_rendition` in `crates/edm-core/src/stream/reddit_tests.rs`, `a_sound_language_asked_for_picks_its_rendition_or_else_the_default` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.73** `crates/edm-core/src/stream/master.rs` lines 63-119 → `blood/edm-engine/edm/engine/stream_master.blood`. Write: `ungrouped_audio_uri_in_rust`, `picture_only_in_rust`. Name already in Blood, compare: `ungrouped_audio_uri`, `sound_track`, `picture_only`. Tests: `a_silent_rendition_naming_no_group_plays_with_the_masters_sound` in `crates/edm-core/src/stream/reddit_tests.rs`, `codecs_of_a_picture_alone_are_told_from_ones_with_a_sound` in `crates/edm-core/src/stream/reddit_tests.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **F6.74** `crates/edm-core/src/stream/master.rs` lines 120-223 → `blood/edm-engine/edm/engine/stream_master.blood`. Write: `subtitle_renditions`, `variants`. Name already in Blood, compare: `chosen_uri`. Tests: `a_variants_subtitle_group_lists_one_rendition_a_language` in `crates/edm-core/src/stream/tests.rs`, `a_reddit_rendition_is_picked_with_its_sound_rendition` in `crates/edm-core/src/stream/reddit_tests.rs`, `a_silent_rendition_naming_no_group_plays_with_the_masters_sound` in `crates/edm-core/src/stream/reddit_tests.rs`.
- [ ] **F6.75** `crates/edm-core/src/stream/master.rs` lines 224-270 → `blood/edm-engine/edm/engine/stream_master.blood`. Name already in Blood, compare: `pick`. Tests: `a_reddit_rendition_is_picked_with_its_sound_rendition` in `crates/edm-core/src/stream/reddit_tests.rs`, `a_silent_rendition_naming_no_group_plays_with_the_masters_sound` in `crates/edm-core/src/stream/reddit_tests.rs`, `best_takes_the_tallest` in `crates/edm-core/src/stream/tests.rs`.
- [ ] **F6.76** `crates/edm-core/src/stream/tags.rs` lines 1-101 → `blood/edm-engine/edm/engine/stream_tags.blood`. Write: `map_range`, `container_of`. Name already in Blood, compare: `key_of`. Tests: `a_quality_is_worded_as_it_is_read_back` in `crates/edm-core/src/videopage/provider/tests.rs`, `the_list_offers_mp4_where_there_is_one_as_youtube_lists_webm_bigger` in `crates/edm-core/src/videopage/tests.rs`, `a_pages_formats_become_one_choice_per_height_and_the_sound_alone` in `crates/edm-core/src/videopage/tests.rs`.

#### Steps of H1. Actions and the runner

- [ ] **H1.01** `crates/edm-core/src/queue.rs` lines 1-119 → `blood/edm-engine/edm/engine/queue.blood`. Write: `now_millis`, `now_seconds`, `settled_in_rust`. Name already in Blood, compare: `settled`, `clearable`. Uses: clock. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_stop_s_sync_is_waited_for_and_writes_its_mark` in `crates/edm-core/src/download/files/tests.rs`, `a_spike_moves_the_figure_without_becoming_it` in `crates/edm-core/src/progress/tests.rs`.
- [ ] **H1.02** `crates/edm-core/src/queue.rs` lines 120-280 → `blood/edm-engine/edm/engine/queue.blood`. Write: `clearable_in_rust`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **H1.03** `crates/edm-core/src/queue.rs` lines 281-330 → `blood/edm-engine/edm/engine/queue.blood`. Write: `is_zero_network`, `forget_sign_in`, `failed_as`. Name already in Blood, compare: `has_sign_in`, `delete_due_in`. Tests: `a_row_forgets_its_sign_in` in `crates/edm-core/src/queue/preview_tests.rs`, `a_new_row_reads_back_equal_and_keeps_the_state_an_older_edm_reads` in `crates/edm-core/tests/fail_kind.rs`, `a_row_keeps_when_its_file_is_to_be_deleted` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.04** `crates/edm-core/src/queue.rs` lines 331-350 → `blood/edm-engine/edm/engine/queue.blood`. Name already in Blood, compare: `redacted`. Tests: `a_redacted_row_carries_no_secret_and_keeps_the_rest` in `crates/edm-core/src/queue/redacted_tests.rs`.
- [ ] **H1.05** `crates/edm-core/src/queue.rs` lines 351-463 → `blood/edm-engine/edm/engine/queue.blood`. Write: `entry_mut`. Name already in Blood, compare: `shown_url`. Tests: `a_redacted_row_carries_no_secret_and_keeps_the_rest` in `crates/edm-core/src/queue/redacted_tests.rs`, `a_file_just_checked_is_not_read_again_for_its_digest` in `crates/edm-core/src/queue/runner/finish.rs`.
- [ ] **H1.06** `crates/edm-core/src/queue.rs` lines 464-506 → `blood/edm-engine/edm/engine/queue.blood`. Write: `stopped_moving`, `still_stopping`, `hold`, `wait_for_connector`, `has_its_connector`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `writers_held_back_are_let_in_once_the_disk_is_idle_again` in `crates/edm-core/src/download/ranged/disk/tests.rs`, `a_certificate_that_is_not_trusted_is_refused` in `crates/edm-core/src/ftp/tls_tests.rs`.
- [ ] **H1.07** `crates/edm-core/src/queue.rs` lines 507-514 → `blood/edm-engine/edm/engine/queue.blood`. Write: `now_a_persons`. No Rust test found: write one from what the code says.
- [ ] **H1.08** `crates/edm-core/src/queue.rs` lines 515-673 → `blood/edm-engine/edm/engine/queue.blood`. Write: `requeue`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **H1.09** `crates/edm-core/src/queue.rs` lines 674-714 → `blood/edm-engine/edm/engine/queue.blood`. Write: `accepted`. Tests: `nonsense_is_not_a_checksum` in `crates/edm-core/src/checksum/tests.rs`, `a_range_longer_than_asked_for_is_refused_rather_than_trimmed` in `crates/edm-core/tests/download.rs`, `the_queue_takes_ftp_addresses` in `crates/edm-core/tests/ftp.rs`.
- [ ] **H1.10** `crates/edm-core/src/queue/actions.rs` lines 1-62 → `blood/edm-engine/edm/engine/queue_actions.blood`. Write: `relocate`. Uses: files. Tests: `a_full_disk_pauses_and_another_folder_finishes_it` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.11** `crates/edm-core/src/queue/actions.rs` lines 63-138 → `blood/edm-engine/edm/engine/queue_actions.blood`. Write: `settle_early`. Uses: clock. Tests: `a_download_begun_while_asked_is_placed_where_the_person_chose` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.12** `crates/edm-core/src/queue/actions.rs` lines 139-249 → `blood/edm-engine/edm/engine/queue_actions.blood`. Write: `place_unfinished`, `set_checksum`, `clear_finished`. Name already in Blood, compare: `pause`. Tests: `clearing_the_history_keeps_what_has_not_finished` in `crates/edm-core/tests/queue.rs`, `nonsense_is_not_a_checksum` in `crates/edm-core/src/checksum/tests.rs`, `a_cancel_stops_the_digest_of_a_large_file` in `crates/edm-core/src/checksum/tests.rs`.
- [ ] **H1.13** `crates/edm-core/src/queue/actions.rs` lines 250-369 → `blood/edm-engine/edm/engine/queue_actions.blood`. Write: `shut_down`, `start_outside_schedule`. Name already in Blood, compare: `resume`. Uses: clock. Tests: `a_resume_while_the_stopped_run_is_still_being_recorded_is_not_undone_by_it` in `crates/edm-core/tests/resumed_at_once.rs`, `quitting_with_twenty_downloads_running_stops_them_within_two_seconds_and_they_resume_whole` in `crates/edm-core/tests/shutdown.rs`, `a_staged_file_takes_its_room_only_as_bytes_land` in `crates/edm-core/src/download/files/tests.rs`.
- [ ] **H1.14** `crates/edm-core/src/queue/actions.rs` lines 370-479 → `blood/edm-engine/edm/engine/queue_actions.blood`. Write: `pause_all`, `resume_all`. Name already in Blood, compare: `retry`, `cancel`. Tests: `pausing_everything_leaves_nothing_running_and_starting_it_puts_it_back` in `crates/edm-core/tests/queue.rs`, `a_row_resumed_while_retrying_starts_its_new_run_without_the_old_retry` in `crates/edm-core/tests/queue.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **H1.15** `crates/edm-core/src/queue/actions.rs` lines 480-568 → `blood/edm-engine/edm/engine/queue_actions.blood`. Write: `take_slot`, `finished_rows`, `clearable_rows`, `put_back`, `remove`. Tests: `a_finished_download_taken_off_the_list_by_mistake_is_put_back_where_it_was` in `crates/edm-core/tests/queue.rs`, `one_is_added_from_a_folder_and_taken_away` in `crates/edm-core/src/connectors/install/tests.rs`, `a_public_link_does_not_lead_into_the_home_network` in `crates/edm-core/src/connectors/resolved/tests.rs`.
- [ ] **H1.16** `crates/edm-core/src/queue/actions.rs` lines 569-607 → `blood/edm-engine/edm/engine/queue_actions.blood`. Write: `remove_many`. Tests: `removing_many_rows_writes_the_queue_once` in `crates/edm-core/tests/rows.rs`.
- [ ] **H1.17** `crates/edm-core/src/queue/adopt.rs` lines 1-77 → `blood/edm-engine/edm/engine/queue_adopt.blood`. Name already in Blood, compare: `adopt`, `adopted`. Tests: `a_row_taken_in_touches_no_file_here` in `crates/edm-core/src/queue/adopt.rs`.
- [ ] **H1.18** `crates/edm-core/src/queue/edit.rs` lines 1-136 → `blood/edm-engine/edm/engine/queue_edit.blood`. Write: `add_with`, `adopt_fresh_link`, `take_hand_over`, `add_each`. Tests: `a_download_that_keeps_no_record_leaves_no_row_and_nothing_of_itself_in_dms_home` in `crates/edm-core/tests/no_record.rs`, `a_resumed_one_is_resolved_again_and_keeps_its_bytes` in `crates/edm-core/tests/connectors.rs`, `the_picked_choice_is_asked_for` in `crates/edm-core/tests/connectors.rs`.
- [ ] **H1.19** `crates/edm-core/src/queue/edit.rs` lines 137-249 → `blood/edm-engine/edm/engine/queue_edit.blood`. Write: `add_unsaved`, `add_beside`, `edit`, `set_description`. Tests: `a_folder_name_cannot_escape_the_download_folder` in `crates/edm-core/src/category/tests.rs`, `a_stream_resumes_from_the_segments_it_already_has` in `crates/edm-core/tests/hls.rs`, `a_slow_write_of_the_queue_holds_back_no_read_no_download_and_no_change` in `crates/edm-core/tests/locks.rs`.
- [ ] **H1.20** `crates/edm-core/src/queue/edit.rs` lines 250-349 → `blood/edm-engine/edm/engine/queue_edit.blood`. Write: `set_headers`, `set_delete_after`, `set_said`, `announce_again`, `add_trackers`. Tests: `trackers_typed_for_a_torrent_are_kept_on_its_row` in `crates/edm-core/tests/torrent_features.rs`, `a_user_agent_and_headers_of_the_persons_own_go_on_every_request` in `crates/edm-core/tests/headers.rs`, `a_row_keeps_when_its_file_is_to_be_deleted` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.21** `crates/edm-core/src/queue/edit.rs` lines 350-443 → `blood/edm-engine/edm/engine/queue_edit.blood`. Write: `set_magnet`, `set_queue`, `set_torrent_files`, `set_torrent_priorities`. Tests: `the_synchronization_queue_fetches_again_only_what_changed_on_the_server` in `crates/edm-core/tests/queue.rs`, `the_recheck_queue_asks_again_on_its_own_timer_and_only_then` in `crates/edm-core/tests/queue.rs`, `two_rechecks_at_once_do_not_both_fetch_again` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.22** `crates/edm-core/src/queue/edit.rs` lines 444-535 → `blood/edm-engine/edm/engine/queue_edit.blood`. Write: `set_url`, `redownload`, `fetch_again`, `shift`. Tests: `resuming_the_third_fetches_the_third` in `crates/edm-core/tests/connectors.rs`, `a_handed_over_sign_in_is_its_downloads_alone_and_for_its_server_alone` in `crates/edm-core/tests/cookies.rs`, `a_rows_sign_in_stays_with_it_for_redownload_and_recheck_until_it_is_deleted` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.23** `crates/edm-core/src/queue/family.rs` lines 1-97 → `blood/edm-engine/edm/engine/queue_family.blood`. Name already in Blood, compare: `same_family`, `same_path`, `family`. Uses: network. Tests: `two_customers_of_a_shared_host_are_not_one_family` in `crates/edm-core/src/queue/family.rs`, `servers_of_one_site_are_a_family_and_other_sites_are_not` in `crates/edm-core/src/queue/family.rs`.
- [ ] **H1.24** `crates/edm-core/src/queue/files.rs` lines 1-111 → `blood/edm-engine/edm/engine/queue_files.blood`. Write: `out_of_room`, `move_dir`, `copy_dir`, `rename_free`. Uses: files. Tests: `a_folder_is_copied_whole_with_what_is_inside_it` in `crates/edm-core/src/queue/folder_tests.rs`, `a_full_disk_or_a_folder_that_cannot_be_reached_is_said_and_nothing_else_is` in `crates/edm-core/src/queue/folder_tests.rs`, `a_rename_to_no_name_is_refused_and_one_of_case_only_is_done_in_place` in `crates/edm-core/src/queue/folder_tests.rs`.
- [ ] **H1.25** `crates/edm-core/src/queue/files.rs` lines 112-208 → `blood/edm-engine/edm/engine/queue_files.blood`. Write: `rename_case_only`, `staged_bytes`, `torrent_file_in`, `ours`. Name already in Blood, compare: `differs`. Uses: files, clock. Tests: `a_rename_to_no_name_is_refused_and_one_of_case_only_is_done_in_place` in `crates/edm-core/src/queue/folder_tests.rs`, `a_range_file_is_counted_by_its_ledger_alone` in `crates/edm-core/src/queue/preview_tests.rs`, `a_pair_no_mp4_holds_is_saved_as_an_mkv` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **H1.26** `crates/edm-core/src/queue/files.rs` lines 209-275 → `blood/edm-engine/edm/engine/queue_files.blood`. Write: `walk`, `preview_of`. Uses: files. Tests: `a_preview_is_what_is_fetched_under_the_files_own_ending` in `crates/edm-core/src/queue/preview_tests.rs`, `the_preview_of_a_download_with_a_file_a_range_is_its_first_range` in `crates/edm-core/src/queue/preview_tests.rs`, `the_preview_of_a_torrent_is_its_largest_file_under_its_own_ending` in `crates/edm-core/src/queue/preview_tests.rs`.
- [ ] **H1.27** `crates/edm-core/src/queue/forget.rs` lines 1-116 → `blood/edm-engine/edm/engine/queue_forget.blood`. Write: `forget_if_no_record`, `forget_whole_no_record`, `set_keep_no_record`, `forget_finished_older_than`, `stop_sharing`. Tests: `finished_downloads_older_than_the_days_set_are_forgotten_and_their_files_stay` in `crates/edm-core/tests/no_record.rs`, `a_finished_torrent_kept_shared_serves_another_peer_and_stops_at_its_ratio` in `crates/edm-core/tests/torrent_features.rs`, `a_shared_torrent_announces_again_when_the_network_changes_and_waits_out_a_hold` in `crates/edm-core/tests/torrent_network.rs`.
- [ ] **H1.28** `crates/edm-core/src/queue/forget.rs` lines 117-125 → `blood/edm-engine/edm/engine/queue_forget.blood`. Name already in Blood, compare: `forgettable`. No Rust test found: write one from what the code says.
- [ ] **H1.29** `crates/edm-core/src/queue/inspect.rs` lines 1-82 → `blood/edm-engine/edm/engine/queue_inspect.blood`. Write: `connections`, `preview`, `fetch_from`, `resumable`. Uses: files. Tests: `a_preview_is_what_is_fetched_under_the_files_own_ending` in `crates/edm-core/src/queue/preview_tests.rs`, `the_preview_of_a_download_with_a_file_a_range_is_its_first_range` in `crates/edm-core/src/queue/preview_tests.rs`, `the_preview_of_a_torrent_is_its_largest_file_under_its_own_ending` in `crates/edm-core/src/queue/preview_tests.rs`.
- [ ] **H1.30** `crates/edm-core/src/queue/journal.rs` lines 1-120 → `blood/edm-engine/edm/engine/queue_journal.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `journal_file`, `write`, `changes`. Name already in Blood, compare: `base_of`, `whole`. Uses: files. Tests: `a_rename_to_no_name_is_refused_and_one_of_case_only_is_done_in_place` in `crates/edm-core/src/queue/folder_tests.rs`, `a_long_list_writes_what_changed_and_reads_back_the_same` in `crates/edm-core/src/queue/journal/tests.rs`, `a_queue_file_and_journal_from_before_the_numbers_read_as_they_did` in `crates/edm-core/src/queue/journal/tests.rs`.
- [ ] **H1.31** `crates/edm-core/src/queue/journal.rs` lines 121-183 → `blood/edm-engine/edm/engine/queue_journal.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `journal_file`, `write`, `changes`. Name already in Blood, compare: `base_of`, `whole`. Uses: files. Tests: `a_rename_to_no_name_is_refused_and_one_of_case_only_is_done_in_place` in `crates/edm-core/src/queue/folder_tests.rs`, `a_long_list_writes_what_changed_and_reads_back_the_same` in `crates/edm-core/src/queue/journal/tests.rs`, `a_queue_file_and_journal_from_before_the_numbers_read_as_they_did` in `crates/edm-core/src/queue/journal/tests.rs`.
- [ ] **H1.32** `crates/edm-core/src/queue/journal.rs` lines 184-279 → `blood/edm-engine/edm/engine/queue_journal.blood`. Write: `append`, `write_secrets`. Uses: files. Tests: `hashing_reads_more_than_one_buffer` in `crates/edm-core/src/checksum/tests.rs`, `one_just_written_is_started_when_it_is_let_go` in `crates/edm-core/tests/connectors.rs`, `a_download_that_keeps_no_record_leaves_no_row_and_nothing_of_itself_in_dms_home` in `crates/edm-core/tests/no_record.rs`.
- [ ] **H1.33** `crates/edm-core/src/queue/journal.rs` lines 280-324 → `blood/edm-engine/edm/engine/queue_journal.blood`. Name already in Blood, compare: `replayed`. Uses: files. Tests: `a_journal_over_an_older_file_or_cut_short_is_not_taken_past_what_holds` in `crates/edm-core/src/queue/journal/tests.rs`.
- [ ] **H1.34** `crates/edm-core/src/queue/list.rs` lines 1-105 → `blood/edm-engine/edm/engine/queue_list.blood`. Write: `parts_dir_of`, `store_path`, `scheduling`. Name already in Blood, compare: `new`, `add`. Uses: network, clock. Tests: `a_download_added_while_others_run_is_picked_up_by_the_running_scheduler` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.35** `crates/edm-core/src/queue/list.rs` lines 106-193 → `blood/edm-engine/edm/engine/queue_list.blood`. Write: `add_all`, `insert`, `recheck_file`. Name already in Blood, compare: `slot`, `put`. Tests: `two_files_finishing_at_once_never_share_a_name` in `crates/edm-core/src/download/tests.rs`, `a_first_part_is_read_from_a_content_range_that_names_a_total` in `crates/edm-core/src/probe/tests.rs`, `a_cancel_is_not_waited_out` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **H1.36** `crates/edm-core/src/queue/persist.rs` lines 1-59 → `blood/edm-engine/edm/engine/queue_persist.blood`. Write: `persist_to`. Uses: files. Tests: `an_old_queue_file_reads_the_same` in `crates/edm-core/tests/connectors.rs`, `an_old_queue_file_gives_each_failure_its_kind_as_it_is_read` in `crates/edm-core/tests/fail_kind.rs`, `the_wait_is_saved_with_the_row_and_survives_a_restart` in `crates/edm-core/tests/fresh_link.rs`.
- [ ] **H1.37** `crates/edm-core/src/queue/persist.rs` lines 60-212 → `blood/edm-engine/edm/engine/queue_persist.blood`. Name already in Blood, compare: `restore`. Uses: files. Tests: `what_is_used_survives_a_restart` in `crates/edm-core/src/quota.rs`, `a_period_begun_in_the_future_is_stale_and_a_corrupt_one_is_harmless` in `crates/edm-core/src/quota.rs`, `a_server_back_after_a_short_outage_is_reached_quickly` in `crates/edm-core/tests/errors.rs`.
- [ ] **H1.38** `crates/edm-core/src/queue/persist.rs` lines 213-303 → `blood/edm-engine/edm/engine/queue_persist.blood`. Write: `save`, `save_every`, `flush`. Uses: clock. Tests: `a_slow_write_of_the_queue_holds_back_no_read_no_download_and_no_change` in `crates/edm-core/tests/locks.rs`, `a_login_and_cookies_stay_out_of_the_queue_file_and_come_back` in `crates/edm-core/tests/queue.rs`, `saves_at_the_same_time_do_not_report_a_failure_that_did_not_happen` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.39** `crates/edm-core/src/queue/persist.rs` lines 304-382 → `blood/edm-engine/edm/engine/queue_persist.blood`. Write: `write_held`, `note_each`, `slow_writes_by`. Uses: clock. Tests: `a_slow_write_of_the_queue_holds_back_no_read_no_download_and_no_change` in `crates/edm-core/tests/locks.rs`.
- [ ] **H1.40** `crates/edm-core/src/queue/persist.rs` lines 383-501 → `blood/edm-engine/edm/engine/queue_persist.blood`. Write: `read_secrets`, `save_quota_now_and_then`, `problems`, `discard_parts`. Name already in Blood, compare: `note`. Uses: files, clock. Tests: `a_pair_no_mp4_holds_is_saved_as_an_mkv` in `crates/edm-core/src/download/dash/tests.rs`, `the_alike_periods_of_a_stream_play_through_in_order_in_one_file` in `crates/edm-core/src/download/dash/tests.rs`, `a_live_recording_stopped_keeps_what_it_has` in `crates/edm-core/src/download/dash_live/tests.rs`.
- [ ] **H1.41** `crates/edm-core/src/queue/persist.rs` lines 502-604 → `blood/edm-engine/edm/engine/queue_persist.blood`. Write: `discard_parts_at`, `saves_written`, `taken_from`, `given_back`, `kept_aside`. Uses: files. Tests: `a_slow_write_of_the_queue_holds_back_no_read_no_download_and_no_change` in `crates/edm-core/tests/locks.rs`, `removing_many_rows_writes_the_queue_once` in `crates/edm-core/tests/rows.rs`, `flushes_made_at_once_write_one_change_once` in `crates/edm-core/tests/rows.rs`.
- [ ] **H1.42** `crates/edm-core/src/queue/persist.rs` lines 605-624 → `blood/edm-engine/edm/engine/queue_persist.blood`. Write: `secrets_file`, `saved_rows`. Uses: files. Tests: `a_secret_stays_out_of_the_journal_and_comes_back` in `crates/edm-core/src/queue/journal/tests.rs`, `the_queue_and_its_secrets_stay_bare_lists_and_read_back_the_same_rows` in `crates/edm-core/src/queue/journal/tests.rs`.
- [ ] **H1.43** `crates/edm-core/src/queue/query.rs` lines 1-91 → `blood/edm-engine/edm/engine/queue_query.blood`. Write: `follow_republished`, `swarms`, `retrying`. Name already in Blood, compare: `moved_to`, `list`. Tests: `a_finished_row_follows_its_files_to_where_the_phone_put_them` in `crates/edm-core/src/queue/query.rs`, `a_shared_list_hands_back_an_unchanged_row_as_the_same_row` in `crates/edm-core/tests/queue.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **H1.44** `crates/edm-core/src/queue/query.rs` lines 92-144 → `blood/edm-engine/edm/engine/queue_query.blood`. Write: `list_shared`, `read_shared`, `get`. Tests: `a_row_resumed_while_retrying_starts_its_new_run_without_the_old_retry` in `crates/edm-core/tests/queue.rs`, `a_shared_list_hands_back_an_unchanged_row_as_the_same_row` in `crates/edm-core/tests/queue.rs`, `a_slow_write_of_the_queue_holds_back_no_read_no_download_and_no_change` in `crates/edm-core/tests/locks.rs`.
- [ ] **H1.45** `crates/edm-core/src/queue/queues.rs` lines 1-78 → `blood/edm-engine/edm/engine/queues.blood`. Write: `start_queue`, `stop_queue`, `accept_page`, `ask_about_same_files`, `accept_same`. Tests: `a_second_address_of_a_finished_file_waits_to_be_asked_about` in `crates/edm-core/tests/same_file.rs`, `nobody_to_ask_or_the_control_port_fetches_it_as_before` in `crates/edm-core/tests/same_file.rs`, `numbered_pieces_are_asked_by_number_and_counted_from_the_first` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **H1.46** `crates/edm-core/src/queue/queues.rs` lines 79-181 → `blood/edm-engine/edm/engine/queues.blood`. Write: `rename`, `move_to`, `queues`. Name already in Blood, compare: `queue_names`. Uses: files. Tests: `a_rename_to_no_name_is_refused_and_one_of_case_only_is_done_in_place` in `crates/edm-core/src/queue/folder_tests.rs`, `a_bad_folder_does_not_hide_the_others` in `crates/edm-core/src/connectors/found/tests.rs`, `each_part_is_joined_no_further_than_its_span` in `crates/edm-core/src/download/assemble.rs`.
- [ ] **H1.47** `crates/edm-core/src/queue/rare.rs` lines 1-146 → `blood/edm-engine/edm/engine/queue_rare.blood`. Write: `is_zero`, `no_files`, `none`, `shared`, `share`. Tests: `rows_with_nothing_rare_share_one_block_and_are_saved_as_before` in `crates/edm-core/src/queue/rare.rs`, `a_pause_while_helpers_are_still_waiting_is_honoured` in `crates/edm-core/tests/download.rs`, `a_finished_torrent_kept_shared_serves_another_peer_and_stops_at_its_ratio` in `crates/edm-core/tests/torrent_features.rs`.
- [ ] **H1.48** `crates/edm-core/src/queue/recheck.rs` lines 1-86 → `blood/edm-engine/edm/engine/queue_recheck.blood`. Write: `synchronize`, `synchronize_now`. Tests: `the_synchronization_queue_fetches_again_only_what_changed_on_the_server` in `crates/edm-core/tests/queue.rs`, `two_rechecks_at_once_do_not_both_fetch_again` in `crates/edm-core/tests/queue.rs`, `a_recheck_that_cannot_fetch_the_new_version_keeps_the_old_file` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.49** `crates/edm-core/src/queue/recheck.rs` lines 87-197 → `blood/edm-engine/edm/engine/queue_recheck.blood`. Write: `compare`, `set_recheck_every`, `recheck_if_due`. Uses: files, network. Tests: `the_recheck_queue_asks_again_on_its_own_timer_and_only_then` in `crates/edm-core/tests/queue.rs`, `the_recheck_queue_remembers_when_it_last_ran_across_a_restart` in `crates/edm-core/tests/queue.rs`, `a_recheck_time_in_the_future_is_stale_not_waited_out` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.50** `crates/edm-core/src/queue/runner.rs` lines 1-71 → `blood/edm-engine/edm/engine/queue_runner.blood`. Write: `kick`, `busy`, `has_work`. Name already in Blood, compare: `run`. Uses: clock. Tests: `a_paused_download_holds_its_place_and_can_be_resumed` in `crates/edm-core/tests/queue.rs`, `a_cancel_while_the_stopped_run_is_still_being_recorded_is_not_undone_by_it` in `crates/edm-core/tests/cancelled_at_once.rs`, `off_pauses_and_on_goes_on` in `crates/edm-core/tests/connectors.rs`.
- [ ] **H1.51** `crates/edm-core/src/queue/runner.rs` lines 72-205 → `blood/edm-engine/edm/engine/queue_runner.blood`. Name already in Blood, compare: `tick`. Tests: `a_finished_download_taken_off_the_list_by_mistake_is_put_back_where_it_was` in `crates/edm-core/tests/queue.rs`, `a_finished_download_hands_its_place_to_the_next_at_once` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.52** `crates/edm-core/src/queue/runner.rs` lines 206-287 → `blood/edm-engine/edm/engine/queue_runner.blood`. Write: `look_at_connectors`, `hold_for_schedule`, `release_from_schedule`. No Rust test found: write one from what the code says.
- [ ] **H1.53** `crates/edm-core/src/queue/runner.rs` lines 288-389 → `blood/edm-engine/edm/engine/queue_runner.blood`. Name already in Blood, compare: `start`. No Rust test found: write one from what the code says.
- [ ] **H1.54** `crates/edm-core/src/queue/runner.rs` lines 390-419 → `blood/edm-engine/edm/engine/queue_runner.blood`. Write: `same_files_for`. No Rust test found: write one from what the code says.
- [ ] **H1.55** `crates/edm-core/src/queue/runner.rs` lines 420-516 → `blood/edm-engine/edm/engine/queue_runner.blood`. Write: `options_from_row`. No Rust test found: write one from what the code says.
- [ ] **H1.56** `crates/edm-core/src/queue/runner.rs` lines 517-629 → `blood/edm-engine/edm/engine/queue_runner.blood`. Write: `watch_run`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **H1.57** `crates/edm-core/src/queue/runner.rs` lines 630-679 → `blood/edm-engine/edm/engine/queue_runner.blood`. Write: `network_first`, `guarded`. Name already in Blood, compare: `sent`. Tests: `hashing_reads_more_than_one_buffer` in `crates/edm-core/src/checksum/tests.rs`, `encrypted_links_are_read_with_the_key_the_page_sent` in `crates/edm-core/src/clicknload/tests.rs`, `a_plus_a_form_read_as_a_space_is_put_back` in `crates/edm-core/src/clicknload/tests.rs`.
- [ ] **H1.58** `crates/edm-core/src/queue/runner/finish.rs` lines 1-123 → `blood/edm-engine/edm/engine/queue_runner_finish.blood`. Write: `finish_run`. Uses: files, clock. No Rust test found: write one from what the code says.
- [ ] **H1.59** `crates/edm-core/src/queue/runner/finish.rs` lines 124-156 → `blood/edm-engine/edm/engine/queue_runner_finish.blood`. Write: `keep_digest_later`. Tests: `a_file_just_checked_is_not_read_again_for_its_digest` in `crates/edm-core/src/queue/runner/finish.rs`.
- [ ] **H1.60** `crates/edm-core/src/queue/runner/finish.rs` lines 157-254 → `blood/edm-engine/edm/engine/queue_runner_finish.blood`. Write: `place_finished`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **H1.61** `crates/edm-core/src/queue/runner/finish.rs` lines 255-327 → `blood/edm-engine/edm/engine/queue_runner_finish.blood`. Write: `publish_finished`, `discard_cancelled`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **H1.62** `crates/edm-core/src/queue/runner/finish.rs` lines 328-431 → `blood/edm-engine/edm/engine/queue_runner_finish.blood`. Write: `record_outcome`. No Rust test found: write one from what the code says.
- [ ] **H1.63** `crates/edm-core/src/queue/settings.rs` lines 1-58 → `blood/edm-engine/edm/engine/queue_settings.blood`. Write: `on_change`, `concurrency`, `set_queue_starts`, `starts_due`, `set_queue_limits`. Tests: `a_queue_starts_on_its_own_once_a_day_at_its_time` in `crates/edm-core/tests/queue.rs`, `a_change_to_the_queue_is_told` in `crates/edm-core/tests/queue.rs`, `downloads_run_together_but_not_all_at_once` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.64** `crates/edm-core/src/queue/settings.rs` lines 59-105 → `blood/edm-engine/edm/engine/queue_settings.blood`. Write: `queue_limits`, `set_concurrency`, `set_options`, `speed_limit`. Name already in Blood, compare: `options`. Tests: `a_finished_file_is_sorted_into_its_category_folder` in `crates/edm-core/tests/queue.rs`, `a_metalink_is_fetched_from_every_mirror_that_agrees` in `crates/edm-core/tests/queue.rs`, `a_mirror_that_disagrees_about_the_file_is_left_out` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.65** `crates/edm-core/src/queue/settings.rs` lines 106-140 → `blood/edm-engine/edm/engine/queue_settings.blood`. Write: `set_speed_limit`, `window_open`, `window_open_for`, `has_queue_schedules`. Name already in Blood, compare: `schedule`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `the_next_start_is_the_window_or_a_queue_whichever_comes_first` in `crates/edm-core/src/schedule/tests.rs`, `no_schedule_means_any_time` in `crates/edm-core/src/schedule/tests.rs`.
- [ ] **H1.66** `crates/edm-core/src/queue/settings.rs` lines 141-176 → `blood/edm-engine/edm/engine/queue_settings.blood`. Write: `set_queue_schedules`, `set_connectors`, `connectors`, `waits_for_connector`, `set_schedule`. Tests: `a_resolved_link_is_downloaded` in `crates/edm-core/tests/connectors.rs`, `a_resumed_one_is_resolved_again_and_keeps_its_bytes` in `crates/edm-core/tests/connectors.rs`, `resuming_the_third_fetches_the_third` in `crates/edm-core/tests/connectors.rs`.
- [ ] **H1.67** `crates/edm-core/src/queue/settings.rs` lines 177-221 → `blood/edm-engine/edm/engine/queue_settings.blood`. Write: `set_allowance`, `may_run`, `allowance_spent`, `set_client`. Name already in Blood, compare: `held`. Uses: clock. Tests: `a_spent_download_limit_holds_the_queue_until_its_period_rolls_over` in `crates/edm-core/tests/queue.rs`, `a_network_whose_allowance_is_spent_takes_no_connections_until_its_period_ends` in `crates/edm-core/src/network_allowance/tests.rs`, `a_download_waits_while_the_connection_is_metered_and_goes_on_after` in `crates/edm-core/tests/held_by.rs`.
- [ ] **H1.68** `crates/edm-core/src/queue/settings.rs` lines 222-305 → `blood/edm-engine/edm/engine/queue_settings.blood`. Write: `client_built_with`, `client_now`, `restart_for_network`, `set_own_limit`. Uses: network. Tests: `a_downloads_own_limit_slows_it_alone_and_is_kept` in `crates/edm-core/tests/queue.rs`.
- [ ] **H1.69** `crates/edm-core/src/queue/slots.rs` lines 1-35 → `blood/edm-engine/edm/engine/queue_slots.blood`. Write: `any_waits`. No Rust test found: write one from what the code says.
- [ ] **H1.70** `crates/edm-core/src/queue/waits.rs` lines 1-75 → `blood/edm-engine/edm/engine/queue_waits.blood`. Write: `hold_for`, `held_by`. Name already in Blood, compare: `said`. Tests: `a_full_disk_or_a_folder_that_cannot_be_reached_is_said_and_nothing_else_is` in `crates/edm-core/src/queue/folder_tests.rs`, `a_redacted_row_carries_no_secret_and_keeps_the_rest` in `crates/edm-core/src/queue/redacted_tests.rs`, `a_download_waits_while_the_connection_is_metered_and_goes_on_after` in `crates/edm-core/tests/held_by.rs`.
- [ ] **H1.71** (written by hand) `conform` with the queue's `*_model_tests.blood`

#### Steps of G2. `https://`

- [ ] **G2.01** `crates/edm-net/src/http_client.rs` lines 1-127 → `blood/edm-net/edm/net/http_client.blood`. Write: `builder`, `with_tls`, `builder_with`, `http2_client`. Uses: network. Tests: `the_roots_are_the_public_ones_alone` in `crates/edm-net/src/http_client.rs`, `sources` in `crates/edm-net/src/http_client.rs`, `a_certificate_trusted_beside_the_public_roots_is_answered` in `crates/edm-net/src/http_client.rs`.
- [ ] **G2.02** `crates/edm-net/src/http_client.rs` lines 128-212 → `blood/edm-net/edm/net/http_client.blood`. Write: `refuses_http1`, `is_reset`, `client`, `share_one_client`, `fresh_client`. Uses: network. Tests: `a_reset_reads_as_a_refusal_before_any_answer` in `crates/edm-net/src/http_client.rs`, `a_505_is_a_refusal_and_an_address_with_505_in_it_is_not` in `crates/edm-net/src/http_client.rs`, `a_secure_address_is_not_followed_to_a_plain_one` in `crates/edm-net/src/http_client.rs`.
- [ ] **G2.03** `crates/edm-net/src/http_client.rs` lines 213-226 → `blood/edm-net/edm/net/http_client.blood`. Write: `reqwest_defaults`. Uses: network. Tests: `an_error_of_the_connection_is_passed_on_and_ends_the_body` in `crates/edm-net/src/decode/tests.rs`.
- [ ] **G2.04** `crates/edm-net/src/trust.rs` lines 1-70 → `blood/edm-net/edm/net/trust.blood`. Write: `seal`, `trust_also`, `sealed_roots`, `check_pem`. Name already in Blood, compare: `add`. Tests: `certificates_are_added_until_the_set_up_is_made_and_refused_after` in `crates/edm-net/src/trust.rs`, `text_with_no_certificate_or_a_broken_one_is_refused_and_adds_nothing` in `crates/edm-net/src/trust.rs`, `a_certificate_trusted_beside_the_public_roots_is_answered` in `crates/edm-net/src/http_client.rs`.
- [ ] **G2.05** `crates/edm-net/src/trust.rs` lines 71-90 → `blood/edm-net/edm/net/trust.blood`. Write: `certificates`. Tests: `the_roots_are_the_public_ones_alone` in `crates/edm-net/src/http_client.rs`, `a_certificate_trusted_beside_the_public_roots_is_answered` in `crates/edm-net/src/http_client.rs`.
- [ ] **G2.06** (written by hand) Let `may_fetch` in `engine_run.blood` say yes to `https://`, with `tls.awslc`
- [ ] **G2.07** (written by hand) Test: a wrong, an expired and a self-made certificate are each refused. There is no "go on anyway"
- [ ] **G2.08** (written by hand) Let `may_fetch` say yes to the internet, **in the same way the released EDM warns** about `http://`

#### Steps of G3. Names of sites

- [ ] **G3.01** `crates/edm-net/src/dns.rs` lines 1-143 → `blood/edm-net/edm/net/dns.blood`. Write: `must_be_public`, `hold`, `leads_inside`, `judged`, `refused_inside`. Uses: network, clock. Tests: `a_public_name_that_leads_inside_is_refused` in `crates/edm-net/src/dns/tests.rs`, `the_refusal_is_said_as_an_inward_redirect` in `crates/edm-net/src/dns/tests.rs`, `a_name_that_cannot_be_held_is_not_let_through` in `crates/edm-net/src/dns/tests.rs`.
- [ ] **G3.02** `crates/edm-net/src/dns.rs` lines 144-232 → `blood/edm-net/edm/net/dns.blood`. Write: `resolver`, `resolve`, `addresses`. Name already in Blood, compare: `kept`, `keep`. Uses: network, clock. Tests: `connections_are_spread_over_four_networks` in `crates/edm-net/src/second_path.rs`, `an_error_page_that_only_restates_the_status_is_not_repeated` in `crates/edm-net/src/tests.rs`, `a_name_is_looked_up_once_and_kept` in `crates/edm-net/src/dns/tests.rs`.
- [ ] **G3.03** `crates/edm-net/src/dns.rs` lines 233-257 → `blood/edm-net/edm/net/dns.blood`. Write: `look_up`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **G3.04** `crates/edm-net/src/dns/ask.rs` lines 1-88 → `blood/edm-net/edm/net/dns_ask.blood`. Write: `ask_test_names_of`, `server_for`, `under_test`, `ask`, `ask_from`. Uses: network. Tests: `only_names_under_test_are_asked_of_the_server` in `crates/edm-net/src/dns/ask.rs`, `a_question_is_sent_from_the_address_given` in `crates/edm-net/src/dns/held.rs`.
- [ ] **G3.05** `crates/edm-net/src/dns/ask.rs` lines 89-189 → `blood/edm-net/edm/net/dns_ask.blood`. Write: `question_id`, `addresses`, `past_name`. Name already in Blood, compare: `failed`, `question`. Uses: clock. Tests: `an_answer_gives_its_addresses_and_a_wrong_one_none` in `crates/edm-net/src/dns/ask.rs`, `the_question_asks_for_the_names_ipv4_addresses` in `crates/edm-net/src/dns/ask.rs`, `a_name_is_asked_of_the_server_and_its_answer_taken` in `crates/edm-net/src/dns/ask.rs`.
- [ ] **G3.06** `crates/edm-net/src/dns/held.rs` lines 1-77 → `blood/edm-net/edm/net/dns_held.blood`. Write: `asks_from`, `look_up`, `name_servers`, `servers_in`. Uses: files. Tests: `a_resolv_confs_ipv4_name_servers_are_read` in `crates/edm-net/src/dns/held.rs`.
- [ ] **G3.07** `crates/edm-core/src/lookalike.rs` lines 1-113 → `blood/edm-net/edm/net/lookalike.blood`. Write: `script`, `lookalike_host`, `written_host_in_rust`. Name already in Blood, compare: `label_disguised`, `written_host`. Tests: `a_lookalike_host_is_shown_in_its_xn_form` in `crates/edm-core/src/lookalike.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_program_named_as_a_picture_or_document_is_found` in `crates/edm-core/src/disguise.rs`.
- [ ] **G3.08** `crates/edm-core/src/lookalike.rs` lines 114-123 → `blood/edm-net/edm/net/lookalike.blood`. Write: `honest`. Tests: `a_lookalike_host_is_shown_in_its_xn_form` in `crates/edm-core/src/lookalike.rs`, `an_honest_host_is_shown_as_written` in `crates/edm-core/src/lookalike.rs`, `stopping_is_not_something_to_retry` in `crates/edm-core/tests/download.rs`.

#### Steps of G4. Proxies and sign-ins

- [ ] **G4.01** `crates/edm-net/src/proxy.rs` lines 1-130 → `blood/edm-net/edm/net/proxy.blood`. Write: `scheme`, `default_kind`, `url`. Uses: network. Tests: `a_proxy_per_scheme_is_used_for_its_scheme_and_the_main_one_for_the_rest` in `crates/edm-net/src/proxy/tests.rs`.
- [ ] **G4.02** `crates/edm-net/src/proxy.rs` lines 147-239 → `blood/edm-net/edm/net/proxy.blood`. Write: `url`, `url_for_tools`, `route_for`, `script`, `bypasses`. Uses: network. Tests: `a_script_is_read_from_the_web_or_a_file_and_one_that_is_none_is_refused` in `crates/edm-net/src/pac/tests.rs`, `a_tool_gets_the_credentials_inline_and_encoded` in `crates/edm-net/src/proxy/tests.rs`, `a_script_that_imports_or_hides_its_words_is_refused_before_it_runs` in `crates/edm-net/src/pac/tests.rs`.
- [ ] **G4.03** `crates/edm-net/src/proxy.rs` lines 240-331 → `blood/edm-net/edm/net/proxy.blood`. Write: `no_proxy`, `system_proxy_url`, `system_proxy_in_force`, `system_settings`, `read_scutil`. Uses: network. Tests: `the_mac_network_settings_are_read_for_a_proxy` in `crates/edm-net/src/proxy/tests.rs`.
- [ ] **G4.04** `crates/edm-net/src/proxy.rs` lines 332-442 → `blood/edm-net/edm/net/proxy.blood`. Write: `client_with`, `client_with_timeout`. Uses: network. Tests: `a_password_with_punctuation_in_it_does_not_change_the_host` in `crates/edm-net/src/proxy/tests.rs`, `a_client_is_still_built_when_no_proxy_is_set` in `crates/edm-net/src/proxy/tests.rs`, `the_systems_proxy_names_no_address_of_dms_own_and_builds` in `crates/edm-net/src/proxy/tests.rs`.
- [ ] **G4.05** `crates/edm-net/src/ntlm.rs` lines 1-106 → `blood/edm-net/edm/net/ntlm.blood`. Write: `negotiate`, `u16_at`, `u32_at`, `field`, `challenge`. Tests: `a_challenge_is_read_and_answered` in `crates/edm-net/src/ntlm.rs`, `a_short_or_foreign_message_is_not_a_challenge` in `crates/edm-net/src/ntlm.rs`, `the_scheme_is_told_apart` in `crates/edm-net/src/ntlm.rs`.
- [ ] **G4.06** `crates/edm-net/src/ntlm.rs` lines 107-169 → `blood/edm-net/edm/net/ntlm.blood`. Write: `timestamp_in`, `filetime_now`, `utf16`, `hmac_md5`, `ntowf_v2`. Uses: clock. Tests: `the_specifications_example_is_answered_as_it_says` in `crates/edm-net/src/ntlm.rs`, `a_challenge_is_read_and_answered` in `crates/edm-net/src/ntlm.rs`.
- [ ] **G4.07** `crates/edm-net/src/ntlm.rs` lines 170-287 → `blood/edm-net/edm/net/ntlm.blood`. Write: `responses`, `split_user`, `authenticate`, `challenge_in`, `offered`. Tests: `the_scheme_is_told_apart` in `crates/edm-net/src/ntlm.rs`, `the_specifications_example_is_answered_as_it_says` in `crates/edm-net/src/ntlm.rs`, `a_challenge_is_read_and_answered` in `crates/edm-net/src/ntlm.rs`.
- [ ] **G4.08** `crates/edm-net/src/only_through.rs` lines 1-136 → `blood/edm-net/edm/net/only_through.blood`. Write: `waiting_words`, `refused_words`, `adapters`, `address_of`, `set_only_through`. Uses: clock. Tests: `none_chosen_binds_nothing_and_waits_for_nothing` in `crates/edm-net/tests/only_through.rs`, `an_adapter_never_seen_binds_to_an_address_no_computer_has` in `crates/edm-net/tests/only_through.rs`, `a_gone_adapter_keeps_its_last_address_and_stops_what_runs` in `crates/edm-net/tests/only_through.rs`.
- [ ] **G4.09** `crates/edm-net/src/only_through.rs` lines 137-192 → `blood/edm-net/edm/net/only_through.blood`. Write: `set_lister`, `network_changed`, `woke`, `slept`, `watch_sleep`. Uses: clock. Tests: `a_wait_the_wall_clock_overran_by_far_was_a_sleep` in `crates/edm-net/src/only_through.rs`, `an_adapter_never_seen_binds_to_an_address_no_computer_has` in `crates/edm-net/tests/only_through.rs`, `a_gone_adapter_keeps_its_last_address_and_stops_what_runs` in `crates/edm-net/tests/only_through.rs`.
- [ ] **G4.10** `crates/edm-net/src/only_through.rs` lines 193-247 → `blood/edm-net/edm/net/only_through.blood`. Write: `only_through`, `generation`, `restarts`, `bound_to`. Name already in Blood, compare: `moves`. Uses: clock. Tests: `connections_are_spread_over_four_networks` in `crates/edm-net/src/second_path.rs`, `a_gone_adapter_keeps_its_last_address_and_stops_what_runs` in `crates/edm-net/tests/only_through.rs`, `none_chosen_binds_nothing_and_waits_for_nothing` in `crates/edm-net/tests/only_through.rs`.
- [ ] **G4.11** `crates/edm-net/src/only_through.rs` lines 248-336 → `blood/edm-net/edm/net/only_through.blood`. Write: `bind`, `before_download`, `connect_tcp`. Name already in Blood, compare: `look`. Uses: network, clock. Tests: `a_redirect_edm_does_not_follow_is_no_file` in `crates/edm-net/src/error_tests.rs`, `after_a_response_began_distinguishes_body_and_probe_resets` in `crates/edm-net/src/error_tests.rs`, `a_reset_reads_as_a_refusal_before_any_answer` in `crates/edm-net/src/http_client.rs`.
- [ ] **G4.12** `crates/edm-net/src/second_path.rs` lines 1-101 → `blood/edm-net/edm/net/second_path.blood`. Write: `answered_in`, `answer_time`, `set_off`, `set_off_for`, `is_off`. Uses: network, clock. Tests: `a_network_switched_off_takes_no_connections_until_its_minute_is_up` in `crates/edm-net/src/second_path.rs`, `a_networks_answer_time_follows_its_answers` in `crates/edm-net/src/second_path.rs`.
- [ ] **G4.13** `crates/edm-net/src/second_path.rs` lines 102-159 → `blood/edm-net/edm/net/second_path.blood`. Write: `is_off_at`, `fetched_by`, `client_for_piece`, `extra_networks`, `network_for`. Uses: network. Tests: `a_network_switched_off_takes_no_connections_until_its_minute_is_up` in `crates/edm-net/src/second_path.rs`, `connections_are_spread_over_four_networks` in `crates/edm-net/src/second_path.rs`, `a_range_is_counted_to_the_path_that_took_it_last` in `crates/edm-net/src/second_path.rs`.
- [ ] **G4.14** `crates/edm-net/src/second_path.rs` lines 160-219 → `blood/edm-net/edm/net/second_path.blood`. Write: `set_third_path`, `set_extra_paths`, `bound_client`, `on_second`, `networks_of`. Uses: network. Tests: `connections_are_spread_over_four_networks` in `crates/edm-net/src/second_path.rs`, `a_range_is_counted_to_the_path_that_took_it_last` in `crates/edm-net/src/second_path.rs`, `a_network_switched_off_takes_no_connections_until_its_minute_is_up` in `crates/edm-net/src/second_path.rs`.
- [ ] **G4.15** `crates/edm-net/src/second_path.rs` lines 220-304 → `blood/edm-net/edm/net/second_path.blood`. Write: `interfaces`, `system_name`, `set_second_path`, `set_second_client`. Name already in Blood, compare: `put`. Uses: network. Tests: `windows_lists_its_adapters_by_name` in `crates/edm-net/src/second_path.rs`, `the_listed_interfaces_are_up_and_not_the_loopback` in `crates/edm-net/src/second_path.rs`, `a_network_not_connected_is_refused_and_leaves_the_path_off` in `crates/edm-net/src/second_path.rs`.
- [ ] **G4.16** `crates/edm-net/src/second_path.rs` lines 305-310 → `blood/edm-net/edm/net/second_path.blood`. Write: `second_client`. Uses: network. Tests: `a_network_not_connected_is_refused_and_leaves_the_path_off` in `crates/edm-net/src/second_path.rs`.
- [ ] **G4.17** `crates/edm-net/src/second_path/macos.rs` lines 1-48 → `blood/edm-net/edm/net/second_path_macos.blood`. Write: `system_name`, `ports_of`. Uses: clock. Tests: `a_device_is_named_by_its_hardware_port` in `crates/edm-net/src/second_path.rs`.
- [ ] **G4.18** (written by hand) Passwords and cookies in a real download

#### Steps of G5. FTP and WebDAV

- [ ] **G5.01** `crates/edm-core/src/ftp/transport.rs` lines 1-95 → `blood/edm-net/edm/net/ftp_transport.blood`. Write: `poll_read`, `poll_write`, `poll_flush`, `poll_shutdown`. No Rust test found: write one from what the code says.
- [ ] **G5.02** `crates/edm-core/src/ftp/session.rs` lines 1-136 → `blood/edm-net/edm/net/ftp_session.blood`. Write: `reply`. Name already in Blood, compare: `open`. Tests: `socks5_asks_for_a_name_the_proxy_looks_up_and_reads_the_whole_answer` in `crates/edm-core/src/ftp/socks/tests.rs`, `an_ftp_address_is_read_as_a_file_from_the_login_folder` in `crates/edm-core/src/ftp/target/tests.rs`, `a_server_that_refuses_any_referer_gives_the_file_on_every_piece` in `crates/edm-core/tests/errors.rs`.
- [ ] **G5.03** `crates/edm-core/src/ftp/session.rs` lines 137-227 → `blood/edm-net/edm/net/ftp_session.blood`. Write: `reply_unbounded_in_time`, `command`, `data`, `secure`, `retrieve`. Uses: network. Tests: `an_ftp_address_is_read_into_its_parts` in `crates/edm-core/src/ftp/tests.rs`, `a_file_comes_over_tls_asked_for_or_from_the_first_byte` in `crates/edm-core/src/ftp/tls_tests.rs`, `closing_its_input_ends_it` in `crates/edm-core/tests/connectors.rs`.
- [ ] **G5.04** `crates/edm-core/src/ftp/session.rs` lines 228-238 → `blood/edm-net/edm/net/ftp_session.blood`. Write: `handshake`. Tests: `never` in `crates/edm-core/tests/download.rs`, `a_peer_that_takes_only_encrypted_connections_seeds_to_dm` in `crates/edm-core/tests/mse_interop.rs`, `a_torrents_high_file_is_whole_before_its_low_one_starts` in `crates/edm-core/tests/torrent_features.rs`.
- [ ] **G5.05** `crates/edm-core/src/ftp/transfer.rs` lines 1-139 → `blood/edm-net/edm/net/ftp_transfer.blood`. Write: `download_ftp`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **G5.06** `crates/edm-core/src/ftp/transfer.rs` lines 140-248 → `blood/edm-net/edm/net/ftp_transfer.blood`. Write: `placed_empty`, `fetch_ranges`, `planned`, `part_path`. Uses: files. Tests: `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`, `a_cancelled_download_is_not_assembled` in `crates/edm-core/src/download/tests.rs`, `a_part_taken_away_fails_the_join_rather_than_shortening_the_file` in `crates/edm-core/src/download/tests.rs`.
- [ ] **G5.07** `crates/edm-core/src/ftp/transfer.rs` lines 249-311 → `blood/edm-net/edm/net/ftp_transfer.blood`. Write: `repair_torn_part`, `agreed_end`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **G5.08** `crates/edm-core/src/ftp/transfer.rs` lines 312-429 → `blood/edm-net/edm/net/ftp_transfer.blood`. Write: `fetch_range`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **G5.09** **Needs G4.** `crates/edm-core/src/ftp/socks.rs` lines 1-34 → `blood/edm-net/edm/net/ftp_socks.blood`. Write: `io`. Name already in Blood, compare: `named`. Tests: `a_file_comes_over_tls_asked_for_or_from_the_first_byte` in `crates/edm-core/src/ftp/tls_tests.rs`, `the_computers_proxy_settings_are_the_environments` in `crates/edm-core/tests/proxy.rs`, `a_download_begun_while_asked_is_placed_where_the_person_chose` in `crates/edm-core/tests/queue.rs`.
- [ ] **G5.10** **Needs G4.** `crates/edm-core/src/ftp/socks.rs` lines 35-142 → `blood/edm-net/edm/net/ftp_socks.blood`. Write: `socks5`. Tests: `socks5_asks_for_a_name_the_proxy_looks_up_and_reads_the_whole_answer` in `crates/edm-core/src/ftp/socks/tests.rs`, `socks5_names_an_address_by_its_kind_and_signs_in_when_asked` in `crates/edm-core/src/ftp/socks/tests.rs`, `socks5_says_what_the_proxy_refused` in `crates/edm-core/src/ftp/socks/tests.rs`.
- [ ] **G5.11** **Needs G4.** `crates/edm-core/src/ftp/socks.rs` lines 143-192 → `blood/edm-net/edm/net/ftp_socks.blood`. Write: `socks4`. Tests: `socks4_sends_an_address_or_asks_for_a_name_the_4a_way` in `crates/edm-core/src/ftp/socks/tests.rs`, `socks4_says_what_the_proxy_refused_and_has_no_way_to_name_a_v6_address` in `crates/edm-core/src/ftp/socks/tests.rs`, `a_proxy_ftp_can_go_through_is_read_and_any_other_refused` in `crates/edm-core/src/ftp/target/tests.rs`.
- [ ] **G5.12** `crates/edm-core/src/webdav.rs` lines 1-63 → `blood/edm-net/edm/net/webdav.blood`. Write: `is_webdav_in_rust`, `as_web_in_rust`. Name already in Blood, compare: `scheme_of`, `is_webdav`, `as_web`. Tests: `a_webdav_address_is_fetched_over_http_or_https` in `crates/edm-core/src/webdav.rs`, `a_login_in_a_webdav_address_goes_on_with_it` in `crates/edm-core/src/webdav.rs`, `anything_else_is_left_alone` in `crates/edm-core/src/webdav.rs`.
- [ ] **G5.13** `crates/edm-core/src/ftp.rs` lines 1-88 → `blood/edm-net/edm/net/ftp.blood`. Write: `is_ftp_in_rust`. Name already in Blood, compare: `is_ftp`. Uses: files, network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `an_ftp_address_is_read_into_its_parts` in `crates/edm-core/src/ftp/tests.rs`.
- [ ] **G5.14** `crates/edm-core/src/ftp/listing.rs` lines 1-125 → `blood/edm-net/edm/net/ftp_listing.blood`. Write: `describe`, `describe_keeping`, `parse_mlsd_in_rust`. Name already in Blood, compare: `parse_mlsd`, `parse_list`. Tests: `folder_listings_are_read_in_both_forms` in `crates/edm-core/src/ftp/tests.rs`, `a_file_comes_over_tls_asked_for_or_from_the_first_byte` in `crates/edm-core/src/ftp/tls_tests.rs`, `a_real_ftps_server_when_one_is_named` in `crates/edm-core/src/ftp/tls_tests.rs`.
- [ ] **G5.15** `crates/edm-core/src/ftp/listing.rs` lines 126-209 → `blood/edm-net/edm/net/ftp_listing.blood`. Write: `parse_list_in_rust`. Name already in Blood, compare: `list`. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_checksum_file_gives_the_digest_it_lists_for_this_file` in `crates/edm-core/src/checksum/tests.rs`, `a_segment_list_names_its_files_and_how_long_each_plays` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **G5.16** `crates/edm-core/src/ftp/reply.rs` lines 1-62 → `blood/edm-net/edm/net/ftp_reply.blood`. Write: `reply_code_in_rust`, `epsv_port_in_rust`. Name already in Blood, compare: `reply_code`, `epsv_port`, `pasv_port`. Tests: `replies_are_read_as_ftp_writes_them` in `crates/edm-core/src/ftp/tests.rs`, `no_reply_crashes_the_reader` in `crates/edm-core/src/ftp/tests.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **G5.17** `crates/edm-core/src/ftp/reply.rs` lines 63-107 → `blood/edm-net/edm/net/ftp_reply.blood`. Write: `pasv_port_in_rust`, `number_in_in_rust`, `dropped`, `timed`. Name already in Blood, compare: `number_in`. Tests: `replies_are_read_as_ftp_writes_them` in `crates/edm-core/src/ftp/tests.rs`, `no_reply_crashes_the_reader` in `crates/edm-core/src/ftp/tests.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **G5.18** `crates/edm-core/src/ftp/reply.rs` lines 108-136 → `blood/edm-net/edm/net/ftp_reply.blood`. Write: `or_stop`, `refusal`. Uses: clock. Tests: `only_a_limit_on_how_often_holds_the_next_request_back` in `crates/edm-core/src/download/ranged/limits.rs`, `a_cancel_is_not_waited_out` in `crates/edm-core/src/retry/tests.rs`, `a_sha_256_digest_and_a_nonce_that_expires_are_answered` in `crates/edm-core/tests/auth.rs`.
- [ ] **G5.19** `crates/edm-core/src/ftp/target.rs` lines 1-82 → `blood/edm-net/edm/net/ftp_target.blood`. Name already in Blood, compare: `parse`. Tests: `an_ftp_address_is_read_into_its_parts` in `crates/edm-core/src/ftp/tests.rs`, `no_reply_crashes_the_reader` in `crates/edm-core/src/ftp/tests.rs`, `an_ftps_address_is_implicit_on_990_and_asked_for_elsewhere` in `crates/edm-core/src/ftp/tls_tests.rs`.
- [ ] **G5.20** `crates/edm-core/src/ftp/target.rs` lines 83-177 → `blood/edm-net/edm/net/ftp_target.blood`. Write: `connect`, `parse_folder`. Name already in Blood, compare: `parse`. Uses: network. Tests: `an_ftp_address_is_read_into_its_parts` in `crates/edm-core/src/ftp/tests.rs`, `no_reply_crashes_the_reader` in `crates/edm-core/src/ftp/tests.rs`, `an_ftps_address_is_implicit_on_990_and_asked_for_elsewhere` in `crates/edm-core/src/ftp/tls_tests.rs`.
- [ ] **G5.21** `crates/edm-core/src/ftp/target.rs` lines 178-236 → `blood/edm-net/edm/net/ftp_target.blood`. Write: `parse_as`. No Rust test found: write one from what the code says.
- [ ] **G5.22** (written by hand) FTPS

#### Steps of K1. Starting a connector and talking to it

- [ ] **K1.01** The package `blood/edm-host`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **K1.02** `crates/edm-core/src/connectors.rs` lines 1-40 → `blood/edm-host/edm/host/connectors.blood`. Write: `data_folder`. Tests: `one_is_added_from_a_folder_and_taken_away` in `crates/edm-core/src/connectors/install/tests.rs`.
- [ ] **K1.03** `crates/edm-core/src/connectors/command.rs` lines 1-160 → `blood/edm-host/edm/host/command.blood`. Write: `wait`, `command_for`, `own_command`, `settle`. Name already in Blood, compare: `start`. Uses: files, clock, a program. Tests: `a_live_manifest_lists_the_numbered_pieces_the_clock_says_are_made` in `crates/edm-core/src/dash/tests.rs`, `closing_its_input_ends_it` in `crates/edm-core/tests/connectors.rs`, `a_server_that_refuses_any_referer_gives_the_file_on_every_piece` in `crates/edm-core/tests/errors.rs`.
- [ ] **K1.04** `crates/edm-core/src/connectors/command.rs` lines 161-242 → `blood/edm-host/edm/host/command.blood`. Write: `read_lines`, `keep_log`, `hide`. Name already in Blood, compare: `find`. Uses: files. Tests: `a_segments_timestamp_map_is_read_from_its_header_alone` in `crates/edm-core/src/download/hls_text/tests.rs`, `waiting_grows_with_each_attempt_and_stops_growing` in `crates/edm-core/src/retry/tests.rs`, `the_line_that_keeps_a_secret_is_one_security_reads` in `crates/edm-core/src/secretstore/tools/tests.rs`.
- [ ] **K1.05** `crates/edm-core/src/connectors/fetch.rs` lines 1-134 → `blood/edm-host/edm/host/fetch.blood`. Write: `taker`, `resolved`, `telling`. Name already in Blood, compare: `runs`, `note`. Tests: `a_socks5_proxy_carries_the_download_and_resolves_its_name` in `crates/edm-core/tests/proxy.rs`, `a_pair_no_mp4_holds_is_saved_as_an_mkv` in `crates/edm-core/src/download/dash/tests.rs`, `the_alike_periods_of_a_stream_play_through_in_order_in_one_file` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **K1.06** `crates/edm-core/src/connectors/fetch.rs` lines 135-175 → `blood/edm-host/edm/host/fetch.blood`. Write: `instead`. Tests: `a_targets_headers_go_to_its_own_server` in `crates/edm-core/src/connectors/fetch/tests.rs`, `the_rows_cookies_stay_with_its_server_and_its_name_stays` in `crates/edm-core/src/connectors/fetch/tests.rs`, `a_file_a_range_only_where_the_folder_is_on_another_disk` in `crates/edm-core/src/download/files/tests.rs`.
- [ ] **K1.07** `crates/edm-core/src/connectors/found.rs` lines 1-90 → `blood/edm-host/edm/host/found.blood`. Write: `found`, `read`, `text`. Uses: files. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `off_a_page_is_a_page` in `crates/edm-core/tests/pages.rs`, `a_checksum_file_gives_the_digest_it_lists_for_this_file` in `crates/edm-core/src/checksum/tests.rs`.
- [ ] **K1.08** `crates/edm-core/src/connectors/install.rs` lines 1-89 → `blood/edm-host/edm/host/install.blood`. Write: `install`, `uninstall`, `aside`. Name already in Blood, compare: `check`, `file`. Uses: files. Tests: `quitting_with_twenty_downloads_running_stops_them_within_two_seconds_and_they_resume_whole` in `crates/edm-core/tests/shutdown.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_bin_file_is_other_unless_its_name_says_it_installs` in `crates/edm-core/src/category/tests.rs`.
- [ ] **K1.09** `crates/edm-core/src/connectors/install.rs` lines 90-122 → `blood/edm-host/edm/host/install.blood`. Write: `copy`. Name already in Blood, compare: `bytes`, `say`. Uses: files. Tests: `a_copy_to_another_drive_is_held_to_its_span_and_stops_part_way_on_a_cancel` in `crates/edm-core/src/download/assemble/across.rs`, `a_finished_download_is_told_to_those_allowed` in `crates/edm-core/tests/connectors.rs`, `a_paused_download_stops_and_keeps_what_it_had` in `crates/edm-core/tests/download.rs`.
- [ ] **K1.10** `crates/edm-core/src/connectors/linked.rs` lines 1-71 → `blood/edm-host/edm/host/linked.blood`. Write: `set_linked`, `set_linked_engine`, `linked_engine`, `start_engine`, `linked`. Tests: `off_a_page_is_a_page` in `crates/edm-core/tests/pages.rs`, `a_youtube_page_is_read_and_fetched_by_edm_with_no_video_helper` in `crates/edm-core/tests/youtube_own.rs`, `a_premiere_is_waited_for_then_recorded_as_a_live_stream` in `crates/edm-core/tests/youtube_premiere.rs`.
- [ ] **K1.11** `crates/edm-core/src/connectors/linked.rs` lines 72-110 → `blood/edm-host/edm/host/linked.blood`. Write: `ask_linked`, `ask`. No Rust test found: write one from what the code says.
- [ ] **K1.12** `crates/edm-core/src/connectors/once.rs` lines 1-76 → `blood/edm-host/edm/host/once.blood`. Write: `ask_once`, `tell_once`. Tests: `closing_its_input_ends_it` in `crates/edm-core/tests/connectors.rs`, `one_just_written_is_started_when_it_is_let_go` in `crates/edm-core/tests/connectors.rs`.
- [ ] **K1.13** `crates/edm-core/src/connectors/process.rs` lines 1-151 → `blood/edm-host/edm/host/process.blood`. Write: `linked`, `over`, `end`. Name already in Blood, compare: `words`, `start`. Tests: `an_unfinished_download_given_another_folder_and_name_lands_there` in `crates/edm-core/tests/queue.rs`, `a_youtube_page_is_read_and_fetched_by_edm_with_no_video_helper` in `crates/edm-core/tests/youtube_own.rs`, `a_premiere_is_waited_for_then_recorded_as_a_live_stream` in `crates/edm-core/tests/youtube_premiere.rs`.
- [ ] **K1.14** `crates/edm-core/src/connectors/process.rs` lines 152-190 → `blood/edm-host/edm/host/process.blood`. Write: `ended`, `rested`, `ask`. Name already in Blood, compare: `tell`, `send`. Tests: `an_idle_one_is_ended` in `crates/edm-core/tests/connectors.rs`, `a_streams_retry_is_passed_on_and_its_name_is_not` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `a_request_names_the_formats_what_is_held_and_the_config` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **K1.15** `crates/edm-core/src/connectors/process.rs` lines 191-244 → `blood/edm-host/edm/host/process.blood`. Write: `follow`. Name already in Blood, compare: `run`. Uses: clock. Tests: `a_torn_end_after_a_files_own_zeros_is_not_followed_back_through_them` in `crates/edm-core/tests/download.rs`, `alike_periods_are_joined_in_order_each_later_ones_first_boxes_kept_at_its_seam` in `crates/edm-core/src/dash/tests.rs`, `an_announce_asked_for_a_torrent_is_made_once` in `crates/edm-core/src/torrent/tests.rs`.
- [ ] **K1.16** `crates/edm-core/src/connectors/process.rs` lines 245-361 → `blood/edm-host/edm/host/process.blood`. Write: `talk`, `welcomed`. Name already in Blood, compare: `step`, `asked`. Uses: clock. Tests: `connections_a_server_holds_unanswered_step_aside_for_the_served` in `crates/edm-core/src/download/tests/capped.rs`, `a_preview_is_what_is_fetched_under_the_files_own_ending` in `crates/edm-core/src/queue/preview_tests.rs`, `a_torn_end_after_a_files_own_zeros_is_not_followed_back_through_them` in `crates/edm-core/tests/download.rs`.
- [ ] **K1.17** `crates/edm-core/src/connectors/process.rs` lines 362-457 → `blood/edm-host/edm/host/process.blood`. Write: `send_waiting`, `answered`, `late`. Name already in Blood, compare: `heard`, `cancel`. Uses: clock. Tests: `connections_a_server_turns_away_step_aside_at_once` in `crates/edm-core/tests/limits.rs`, `seams_that_differ_when_asked_for_again_restart_the_file_on_one_connection` in `crates/edm-core/tests/seam_check.rs`, `a_range_whole_takes_its_next_work_without_waiting_for_its_checks` in `crates/edm-core/tests/seam_check.rs`.
- [ ] **K1.18** `crates/edm-core/src/connectors/registry.rs` lines 1-105 → `blood/edm-host/edm/host/registry.blood`. Write: `standing`, `is_told`, `ended`, `end`. Name already in Blood, compare: `new`. Uses: clock. Tests: `closing_its_input_ends_it` in `crates/edm-core/tests/connectors.rs`, `one_that_stays_is_started_when_asked_and_afresh_when_changed` in `crates/edm-core/tests/connectors.rs`, `trying_downloads_nothing` in `crates/edm-core/tests/connectors.rs`.
- [ ] **K1.19** `crates/edm-core/src/connectors/registry.rs` lines 106-188 → `blood/edm-host/edm/host/registry.blood`. Write: `with_own_program`, `put_in_force`, `in_force`. Name already in Blood, compare: `look`, `new`. Tests: `the_first_interval_that_brought_bytes_is_replaced_not_averaged` in `crates/edm-core/src/progress/tests.rs`, `off_says_so_in_words` in `crates/edm-core/src/videopage/provider/tests.rs`, `a_changed_connection_setting_does_not_corrupt_a_resumed_download` in `crates/edm-core/tests/download.rs`.
- [ ] **K1.20** `crates/edm-core/src/connectors/registry.rs` lines 189-248 → `blood/edm-host/edm/host/registry.blood`. Write: `greet`, `end`, `route`. Name already in Blood, compare: `set`, `close`. Tests: `a_server_back_after_a_short_outage_is_reached_quickly` in `crates/edm-core/tests/errors.rs`, `one_that_stays_is_started_when_asked_and_afresh_when_changed` in `crates/edm-core/tests/connectors.rs`, `trying_downloads_nothing` in `crates/edm-core/tests/connectors.rs`.
- [ ] **K1.21** `crates/edm-core/src/connectors/registry.rs` lines 249-294 → `blood/edm-host/edm/host/registry.blood`. Write: `standing`, `try_again`, `call`. Name already in Blood, compare: `name`, `runs`. Tests: `a_youtube_page_is_read_and_fetched_by_edm_with_no_video_helper` in `crates/edm-core/tests/youtube_own.rs`, `three_ends_in_a_minute_is_broken` in `crates/edm-core/src/connectors/registry/tests.rs`, `a_new_one_answers_a_link` in `crates/edm-core/src/connectors/template/tests.rs`.
- [ ] **K1.22** `crates/edm-core/src/connectors/registry.rs` lines 295-405 → `blood/edm-host/edm/host/registry.blood`. Write: `try_link`, `log`, `count_end`. Name already in Blood, compare: `answer`. Uses: files, clock. Tests: `trying_downloads_nothing` in `crates/edm-core/tests/connectors.rs`, `a_full_standard_error_stops_nothing` in `crates/edm-core/tests/connectors.rs`, `another_id_or_no_program_is_refused` in `crates/edm-core/tests/connectors.rs`.
- [ ] **K1.23** `crates/edm-core/src/connectors/registry.rs` lines 406-498 → `blood/edm-host/edm/host/registry.blood`. Write: `told_of_finished`, `tell_finished`. Name already in Blood, compare: `tell`, `start`. Tests: `a_finished_download_is_told_to_those_allowed` in `crates/edm-core/tests/connectors.rs`, `a_range_is_judged_at_the_pace_of_its_last_window` in `crates/edm-core/src/download/tests.rs`, `a_range_that_waited_a_second_for_its_answer_or_its_next_bytes_is_stuck` in `crates/edm-core/src/download/tests.rs`.
- [ ] **K1.24** `crates/edm-core/src/connectors/registry.rs` lines 499-580 → `blood/edm-host/edm/host/registry.blood`. Write: `slots`, `json`, `secret`. Name already in Blood, compare: `way`. Tests: `a_forms_answer_keeps_its_form_off_disk_and_says_so_after_a_restart` in `crates/edm-core/tests/queue.rs`, `a_link_is_left_out` in `crates/edm-core/src/connectors/install/tests.rs`, `cookies_go_only_where_they_are_asked_for_and_allowed` in `crates/edm-core/src/connectors/registry/tests.rs`.
- [ ] **K1.25** `crates/edm-core/src/connectors/resolved.rs` lines 1-78 → `blood/edm-host/edm/host/resolved.blood`. Write: `checked`, `is_fetched`. Name already in Blood, compare: `check`. Tests: `what_is_not_a_url_is_refused_at_the_one_door` in `crates/edm-core/tests/queue.rs`, `a_recheck_leaves_alone_a_row_made_from_a_web_page` in `crates/edm-core/tests/queue.rs`, `a_checksum_file_gives_the_digest_it_lists_for_this_file` in `crates/edm-core/src/checksum/tests.rs`.
- [ ] **K1.26** `crates/edm-core/src/connectors/row.rs` lines 1-84 → `blood/edm-host/edm/host/row.blood`. Write: `ask`. Name already in Blood, compare: `start`, `number`, `status`, `tell`. Uses: clock. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `a_premiere_is_waited_for_then_recorded_as_a_live_stream` in `crates/edm-core/tests/youtube_premiere.rs`, `a_manifests_huge_numbers_are_no_panic` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **K1.27** `crates/edm-core/src/connectors/template.rs` lines 1-95 → `blood/edm-host/edm/host/template.blood`. Write: `begin`, `plain_host`, `new_folder`, `id_of`. Uses: files. Tests: `a_new_one_answers_a_link` in `crates/edm-core/src/connectors/template/tests.rs`, `a_second_of_the_name_is_apart` in `crates/edm-core/src/connectors/template/tests.rs`, `what_is_no_site_is_refused` in `crates/edm-core/src/connectors/template/tests.rs`.
- [ ] **K1.28** `crates/edm-connector/src/rpc.rs` lines 1-120 → `blood/edm-host/edm/host/rpc.blood`. Part 1 of 6 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_short`, `read_short`, `write_line`, `read_line`. Tests: `a_line_has_a_longest` in `crates/edm-connector/src/rpc/tests.rs`, `the_readmes_prompt_says_what_edm_reads` in `crates/edm-connector/src/manifest/tests.rs`, `a_crawl_and_a_copy_are_asked_by_name` in `crates/edm-connector/src/rpc/tests.rs`.
- [ ] **K1.29** `crates/edm-connector/src/rpc.rs` lines 121-240 → `blood/edm-host/edm/host/rpc.blood`. Part 2 of 6 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_short`, `read_short`, `write_line`, `read_line`. Tests: `a_line_has_a_longest` in `crates/edm-connector/src/rpc/tests.rs`, `the_readmes_prompt_says_what_edm_reads` in `crates/edm-connector/src/manifest/tests.rs`, `a_crawl_and_a_copy_are_asked_by_name` in `crates/edm-connector/src/rpc/tests.rs`.
- [ ] **K1.30** `crates/edm-connector/src/rpc.rs` lines 241-360 → `blood/edm-host/edm/host/rpc.blood`. Part 3 of 6 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_short`, `read_short`, `write_line`, `read_line`. Tests: `a_line_has_a_longest` in `crates/edm-connector/src/rpc/tests.rs`, `the_readmes_prompt_says_what_edm_reads` in `crates/edm-connector/src/manifest/tests.rs`, `a_crawl_and_a_copy_are_asked_by_name` in `crates/edm-connector/src/rpc/tests.rs`.
- [ ] **K1.31** `crates/edm-connector/src/rpc.rs` lines 361-480 → `blood/edm-host/edm/host/rpc.blood`. Part 4 of 6 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_short`, `read_short`, `write_line`, `read_line`. Tests: `a_line_has_a_longest` in `crates/edm-connector/src/rpc/tests.rs`, `the_readmes_prompt_says_what_edm_reads` in `crates/edm-connector/src/manifest/tests.rs`, `a_crawl_and_a_copy_are_asked_by_name` in `crates/edm-connector/src/rpc/tests.rs`.
- [ ] **K1.32** `crates/edm-connector/src/rpc.rs` lines 481-600 → `blood/edm-host/edm/host/rpc.blood`. Part 5 of 6 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_short`, `read_short`, `write_line`, `read_line`. Tests: `a_line_has_a_longest` in `crates/edm-connector/src/rpc/tests.rs`, `the_readmes_prompt_says_what_edm_reads` in `crates/edm-connector/src/manifest/tests.rs`, `a_crawl_and_a_copy_are_asked_by_name` in `crates/edm-connector/src/rpc/tests.rs`.
- [ ] **K1.33** `crates/edm-connector/src/rpc.rs` lines 601-667 → `blood/edm-host/edm/host/rpc.blood`. Part 6 of 6 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_short`, `read_short`, `write_line`, `read_line`. Tests: `a_line_has_a_longest` in `crates/edm-connector/src/rpc/tests.rs`, `the_readmes_prompt_says_what_edm_reads` in `crates/edm-connector/src/manifest/tests.rs`, `a_crawl_and_a_copy_are_asked_by_name` in `crates/edm-connector/src/rpc/tests.rs`.
- [ ] **K1.34** `crates/edm-connector/src/rpc.rs` lines 668-685 → `blood/edm-host/edm/host/rpc.blood`. Write: `call`, `shape`. No Rust test found: write one from what the code says.
- [ ] **K1.35** `crates/edm-connector/src/router.rs` lines 1-112 → `blood/edm-host/edm/host/router.blood`. Write: `route_url`. Name already in Blood, compare: `matches`, `host_of`, `is_under`, `pick`. Tests: `one_that_is_off_or_does_not_match_is_passed_over` in `crates/edm-connector/src/router.rs`, `a_tie_goes_to_the_earlier_id` in `crates/edm-connector/src/router.rs`, `a_link_goes_where_it_should` in `crates/edm-connector/src/router.rs`.
- [ ] **K1.36** `crates/edm-connector/src/router.rs` lines 113-156 → `blood/edm-host/edm/host/router.blood`. Write: `is_right_pick`, `verify_pick`. No Rust test found: write one from what the code says.
- [ ] **K1.37** `crates/edm-connector/src/reading.rs` lines 1-115 → `blood/edm-host/edm/host/reading.blood`. Write: `url`. No Rust test found: write one from what the code says.

#### Steps of M2. Settings, passwords, lists, backup

- [ ] **M2.01** `crates/edm-shell/src/settings/file.rs` lines 1-71 → `blood/edm-engine/edm/engine/settings_file.blood`. Write: `load`, `trusted_root_at_start`, `trusted_root_in`, `load_from`. Name already in Blood, compare: `path`. Uses: files. Tests: `a_settings_file_with_a_byte_order_mark_is_read` in `crates/edm-shell/src/settings/tests.rs`, `the_text_size_is_one_of_its_stops_kept_and_stepped` in `crates/edm-shell/src/settings/tests.rs`, `a_settings_file_that_cannot_be_read_is_kept_and_said` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.02** `crates/edm-shell/src/settings/file.rs` lines 72-153 → `blood/edm-engine/edm/engine/settings_file.blood`. Write: `read_only`, `load_file`. Name already in Blood, compare: `parse`. Uses: files. Tests: `read_only_keeps_the_rest_of_a_file_with_one_odd_field_and_leaves_it_alone` in `crates/edm-shell/src/settings/tests.rs`, `a_full_settings_file_reads_into_the_pages_and_is_written_back_the_same` in `crates/edm-shell/src/settings/tests.rs`, `a_bad_value_on_a_page_is_named_by_its_key_and_costs_only_itself` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.03** `crates/edm-shell/src/settings/file.rs` lines 154-244 → `blood/edm-engine/edm/engine/settings_file.blood`. Write: `readable`, `save`, `save_to`, `save_with`, `join_notice`. Tests: `the_text_size_is_one_of_its_stops_kept_and_stepped` in `crates/edm-shell/src/settings/tests.rs`, `a_settings_file_that_cannot_be_read_is_kept_and_said` in `crates/edm-shell/src/settings/tests.rs`, `a_settings_file_with_a_byte_order_mark_is_read` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.04** `crates/edm-shell/src/settings/lenient.rs` lines 1-88 → `blood/edm-engine/edm/engine/settings_lenient.blood`. Write: `read_at`, `merged`. Name already in Blood, compare: `note`, `take`, `text_size`. Tests: `a_file_with_clear_passwords_is_moved_into_the_store_on_its_first_read` in `crates/edm-shell/src/settings/tests.rs`, `a_store_that_refuses_leaves_the_passwords_in_the_file_and_says_so` in `crates/edm-shell/src/settings/tests.rs`, `a_settings_file_that_cannot_be_moved_aside_is_said_and_left` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.05** `crates/edm-shell/src/settings/lenient.rs` lines 89-149 → `blood/edm-engine/edm/engine/settings_lenient.blood`. Write: `proxy`, `list_of`, `custom_categories`, `site_logins`. Name already in Blood, compare: `schedule`. Tests: `one_odd_entry_costs_that_entry_and_not_every_setting` in `crates/edm-shell/src/settings/tests.rs`, `the_settings_file_carries_its_format_and_reads_the_same_without_it` in `crates/edm-shell/src/settings/tests.rs`, `what_a_reader_inside_left_out_is_named_and_the_file_kept` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.06** `crates/edm-shell/src/settings/lenient.rs` lines 150-182 → `blood/edm-engine/edm/engine/settings_lenient.blood`. Write: `site_rules`, `queue_limits`, `host_limits`, `settings`. Tests: `the_settings_file_carries_its_format_and_reads_the_same_without_it` in `crates/edm-shell/src/settings/tests.rs`, `one_odd_entry_costs_that_entry_and_not_every_setting` in `crates/edm-shell/src/settings/tests.rs`, `what_a_reader_inside_left_out_is_named_and_the_file_kept` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.07** `crates/edm-shell/src/settings/limits.rs` lines 1-145 → `blood/edm-engine/edm/engine/settings_limits.blood`. Write: `clamped`. Tests: `a_settings_file_that_cannot_be_read_is_kept_and_said` in `crates/edm-shell/src/settings/tests.rs`, `one_odd_entry_costs_that_entry_and_not_every_setting` in `crates/edm-shell/src/settings/tests.rs`, `a_download_folder_from_home_is_expanded_and_a_relative_one_is_not_kept` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.08** `crates/edm-shell/src/settings/limits.rs` lines 146-239 → `blood/edm-engine/edm/engine/settings_limits.blood`. Write: `refusal`. Uses: files. Tests: `a_saved_category_that_works_here_is_kept_and_a_new_one_is_portable` in `crates/edm-shell/src/settings/tests.rs`, `a_change_that_cannot_work_is_refused_and_an_old_one_blocks_nothing` in `crates/edm-shell/src/settings/tests.rs`, `a_queue_start_must_be_a_time` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.09** `crates/edm-shell/src/settings/paths.rs` lines 1-110 → `blood/edm-engine/edm/engine/settings_paths.blood`. Write: `full_path`, `home_short`, `full_folder`, `portable_home_in`. Name already in Blood, compare: `home`. Tests: `a_folder_in_home_is_written_with_a_tilde_and_read_back` in `crates/edm-shell/src/settings/tests.rs`, `a_folder_for_one_download_is_made_full_or_refused` in `crates/edm-shell/src/settings/tests.rs`, `a_marker_beside_the_program_or_its_app_makes_it_portable` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.10** `crates/edm-shell/src/settings/paths.rs` lines 111-125 → `blood/edm-engine/edm/engine/settings_paths.blood`. Write: `enter_portable`. No Rust test found: write one from what the code says.
- [ ] **M2.11** `crates/edm-shell/src/settings/secrets.rs` lines 1-84 → `blood/edm-engine/edm/engine/settings_secrets.blood`. Write: `store`, `login_name`, `proxy_name`, `phone_name`, `move_passwords_to`. Tests: `the_phones_key_is_kept_in_the_store_and_forgotten_when_off` in `crates/edm-shell/src/settings/tests.rs`, `passwords_go_to_the_store_and_the_file_keeps_none` in `crates/edm-shell/src/settings/tests.rs`, `a_file_with_clear_passwords_is_moved_into_the_store_on_its_first_read` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.12** `crates/edm-shell/src/settings/secrets.rs` lines 85-138 → `blood/edm-engine/edm/engine/settings_secrets.blood`. Write: `take_passwords_from`. Tests: `the_phones_key_is_kept_in_the_store_and_forgotten_when_off` in `crates/edm-shell/src/settings/tests.rs`, `the_store_is_not_asked_for_a_proxy_without_a_user_name` in `crates/edm-shell/src/settings/tests.rs`, `passwords_go_to_the_store_and_the_file_keeps_none` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.13** `crates/edm-core/src/secretstore.rs` lines 1-59 → `blood/edm-engine/edm/engine/secretstore.blood`. Write: `get`, `delete`. Name already in Blood, compare: `put`. Tests: `a_secret_is_kept_read_replaced_and_forgotten_in_the_real_store` in `crates/edm-core/src/secretstore/credentials.rs`, `a_key_of_32_bytes_with_zeros_in_it_comes_back_whole` in `crates/edm-core/src/secretstore/credentials.rs`, `a_memory_store_keeps_replaces_and_forgets` in `crates/edm-core/src/secretstore/tests.rs`.
- [ ] **M2.14** `crates/edm-core/src/secretstore.rs` lines 60-176 → `blood/edm-engine/edm/engine/secretstore.blood`. Write: `delete`, `system`, `namespace`, `random`, `key_in`. Tests: `a_file_of_secrets_is_sealed_with_a_key_the_real_store_keeps` in `crates/edm-core/src/secretstore/tools/tests.rs`, `a_folder_name_is_judged_as_it_is_used` in `crates/edm-core/src/category/tests.rs`, `a_copy_to_another_drive_is_held_to_its_span_and_stops_part_way_on_a_cancel` in `crates/edm-core/src/download/assemble/across.rs`.
- [ ] **M2.15** `crates/edm-core/src/secretstore.rs` lines 177-265 → `blood/edm-engine/edm/engine/secretstore.blood`. Write: `seal_with`, `is_sealed`, `open_with`, `take_note`, `note_once`. Tests: `what_is_sealed_opens_again_and_shows_no_secret` in `crates/edm-core/src/secretstore/tests.rs`, `an_envelope_with_text_that_is_not_base64_or_a_short_nonce_is_not_readable` in `crates/edm-core/src/secretstore/tests.rs`, `a_file_of_secrets_is_sealed_with_a_key_the_real_store_keeps` in `crates/edm-core/src/secretstore/credentials.rs`.
- [ ] **M2.16** `crates/edm-core/src/secretstore.rs` lines 266-310 → `blood/edm-engine/edm/engine/secretstore.blood`. Write: `sealed`. Name already in Blood, compare: `opened`. Tests: `pbkdf2_gives_the_published_answers` in `crates/edm-core/src/secretstore/passphrase.rs`, `without_a_system_store_a_file_stays_as_it_was` in `crates/edm-core/src/secretstore/tests.rs`, `a_sealed_file_of_secrets_with_no_store_to_open_it_is_said_and_kept_aside` in `crates/edm-core/tests/queue.rs`.
- [ ] **M2.17** `crates/edm-core/src/secretstore/credentials.rs` lines 1-123 → `blood/edm-engine/edm/engine/secretstore_credentials.blood`. Write: `last_error`, `get`, `delete`. Name already in Blood, compare: `wide`, `put`. Uses: C. Tests: `a_secret_is_kept_read_replaced_and_forgotten_in_the_real_store` in `crates/edm-core/src/secretstore/credentials.rs`, `a_key_of_32_bytes_with_zeros_in_it_comes_back_whole` in `crates/edm-core/src/secretstore/credentials.rs`, `a_file_of_secrets_is_sealed_with_a_key_the_real_store_keeps` in `crates/edm-core/src/secretstore/credentials.rs`.
- [ ] **M2.18** `crates/edm-core/src/secretstore/passphrase.rs` lines 1-120 → `blood/edm-engine/edm/engine/secretstore_passphrase.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `seal`, `update`. Name already in Blood, compare: `open`, `key_of`, `new`. Tests: `a_sealed_text_opens_with_its_passphrase_alone` in `crates/edm-core/src/secretstore/passphrase.rs`, `pbkdf2_gives_the_published_answers` in `crates/edm-core/src/secretstore/passphrase.rs`, `an_unfinished_download_given_another_folder_and_name_lands_there` in `crates/edm-core/tests/queue.rs`.
- [ ] **M2.19** `crates/edm-core/src/secretstore/passphrase.rs` lines 121-174 → `blood/edm-engine/edm/engine/secretstore_passphrase.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `seal`, `update`. Name already in Blood, compare: `open`, `key_of`, `new`. Tests: `a_sealed_text_opens_with_its_passphrase_alone` in `crates/edm-core/src/secretstore/passphrase.rs`, `pbkdf2_gives_the_published_answers` in `crates/edm-core/src/secretstore/passphrase.rs`, `an_unfinished_download_given_another_folder_and_name_lands_there` in `crates/edm-core/tests/queue.rs`.
- [ ] **M2.20** `crates/edm-core/src/secretstore/passphrase.rs` lines 175-205 → `blood/edm-engine/edm/engine/secretstore_passphrase.blood`. Write: `pbkdf2_sha256`. Name already in Blood, compare: `finish`. Tests: `a_cancelled_download_is_not_assembled` in `crates/edm-core/src/download/tests.rs`, `a_stream_is_named_after_the_pages_title_not_its_playlists_folder` in `crates/edm-core/src/stream/tests.rs`, `a_message_reads_back_by_field_number` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **M2.21** `crates/edm-core/src/secretstore/tools.rs` lines 1-68 → `blood/edm-engine/edm/engine/secretstore_tools.blood`. Write: `present`, `in_keychain`, `lookup_args`, `add_line`. Tests: `the_line_that_keeps_a_secret_is_one_security_reads` in `crates/edm-core/src/secretstore/tools/tests.rs`, `clearing_the_history_keeps_a_failed_row_and_its_parts` in `crates/edm-core/tests/queue.rs`.
- [ ] **M2.22** `crates/edm-core/src/secretstore/tools.rs` lines 69-131 → `blood/edm-engine/edm/engine/secretstore_tools.blood`. Write: `keyed`, `get`. Name already in Blood, compare: `plain`, `run`, `said`. Tests: `a_file_of_secrets_is_sealed_with_a_key_the_real_store_keeps` in `crates/edm-core/src/secretstore/credentials.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `what_cannot_be_read_is_refused_with_why` in `crates/edm-core/src/clicknload/tests.rs`.
- [ ] **M2.23** `crates/edm-core/src/secretstore/tools.rs` lines 132-179 → `blood/edm-engine/edm/engine/secretstore_tools.blood`. Write: `delete`. Name already in Blood, compare: `put`. Tests: `a_secret_is_kept_read_replaced_and_forgotten_in_the_real_store` in `crates/edm-core/src/secretstore/credentials.rs`, `a_key_of_32_bytes_with_zeros_in_it_comes_back_whole` in `crates/edm-core/src/secretstore/credentials.rs`, `a_missing_or_wrong_key_is_refused_with_a_reason` in `crates/edm-core/src/secretstore/tests.rs`.
- [ ] **M2.24** `crates/edm-shell/src/lists.rs` lines 1-149 → `blood/edm-engine/edm/engine/lists.blood`. Write: `series`, `to_list`. Name already in Blood, compare: `english`. Tests: `each_series_error_says_its_sentence` in `crates/edm-shell/src/lists/more_tests.rs`, `the_numbered_series_holds_more_than_add_url` in `crates/edm-shell/src/app/commands/tests.rs`, `a_list_in_some_other_json_format_is_read_as_text` in `crates/edm-shell/src/lists/more_tests.rs`.
- [ ] **M2.25** `crates/edm-shell/src/lists.rs` lines 150-260 → `blood/edm-engine/edm/engine/lists.blood`. Write: `from_list`, `links_on_page`, `has_extension`. Name already in Blood, compare: `link_in`. Tests: `the_site_file_finder_finds_links_and_files_on_a_page` in `crates/edm-shell/src/lists/tests.rs`, `a_page_of_anything_gives_only_links` in `crates/edm-shell/tests/fuzz.rs`, `a_list_in_some_other_json_format_is_read_as_text` in `crates/edm-shell/src/lists/more_tests.rs`.
- [ ] **M2.26** `crates/edm-shell/src/lists.rs` lines 261-374 → `blood/edm-engine/edm/engine/lists.blood`. Write: `grab`, `layout_folder`, `is_tracking`, `bare`. Tests: `firefox_as_a_snap_counts_as_installed_beside_an_empty_mozilla_folder` in `crates/edm-shell/src/register.rs`, `finds_are_grouped_by_the_folder_their_address_mirrors` in `crates/edm-shell/src/app/search/tests.rs`, `the_real_world_lists_qualities_from_a_reading_kept_or_none_for_a_site_without_them` in `crates/edm-shell/src/host/coverage_tests.rs`.
- [ ] **M2.27** `crates/edm-shell/src/lists.rs` lines 404-476 → `blood/edm-engine/edm/engine/lists.blood`. Write: `due`. No Rust test found: write one from what the code says.
- [ ] **M2.28** `crates/edm-shell/src/lists/check.rs` lines 1-64 → `blood/edm-engine/edm/engine/lists_check.blood`. Write: `check_links`, `health`. Uses: network. Tests: `each_link_is_said_online_offline_sign_in_or_busy` in `crates/edm-shell/tests/link_check.rs`.
- [ ] **M2.29** `crates/edm-shell/src/lists/crawl.rs` lines 1-79 → `blood/edm-engine/edm/engine/lists_crawl.blood`. Write: `has_any`, `looks_like_page`, `with_start_login`, `bare_of_login`. Name already in Blood, compare: `path_of`. Tests: `an_address_that_does_not_parse_is_kept_as_it_was` in `crates/edm-shell/src/lists/more_tests.rs`, `a_link_is_a_page_by_its_address_until_its_server_says` in `crates/edm-shell/src/app/links.rs`.
- [ ] **M2.30** `crates/edm-shell/src/lists/crawl.rs` lines 80-173 → `blood/edm-engine/edm/engine/lists_crawl.blood`. Write: `same_site`, `fetch_page`, `crawl`, `crawl_with`, `crawl_watched`. Uses: network, clock. Tests: `an_ftp_search_without_the_engines_settings_is_refused` in `crates/edm-shell/src/lists/more_tests.rs`, `depth_is_how_many_pages_past_the_start_are_read_and_only_on_this_site` in `crates/edm-shell/tests/crawl.rs`, `paths_are_kept_or_skipped_by_what_they_contain` in `crates/edm-shell/tests/crawl.rs`.
- [ ] **M2.31** `crates/edm-shell/src/lists/crawl.rs` lines 174-232 → `blood/edm-engine/edm/engine/lists_crawl.blood`. Write: `within_sizes`, `crawl_ftp`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **M2.32** `crates/edm-shell/src/lists/crawl.rs` lines 233-314 → `blood/edm-engine/edm/engine/lists_crawl.blood`. Write: `walk_folders`, `crawl_until`. Uses: network. Tests: `a_crawl_skips_a_page_that_fails_and_stops_at_its_deadline` in `crates/edm-shell/src/lists/more_tests.rs`, `ftp_folders_that_fail_are_skipped_and_the_first_is_the_error` in `crates/edm-shell/src/lists/more_tests.rs`, `an_ftp_walk_stops_at_its_deadline_and_at_most_pages` in `crates/edm-shell/src/lists/more_tests.rs`.
- [ ] **M2.33** `crates/edm-shell/src/lists/crawl.rs` lines 315-403 → `blood/edm-engine/edm/engine/lists_crawl.blood`. Write: `crawl_until_watched`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **M2.34** `crates/edm-shell/src/lists/offline.rs` lines 1-120 → `blood/edm-engine/edm/engine/lists_offline.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `key`, `charset_of`, `fetch`, `before`, `stop_pressed`. Uses: network. Tests: `a_secret_is_not_in_the_file` in `crates/edm-shell/src/connectors/tests.rs`, `a_page_read_a_moment_ago_is_not_read_again_and_an_old_reading_is_not_believed` in `crates/edm-shell/src/host/tests.rs`, `magnet_links_and_torrent_files_taken_from_another_program_can_be_given_back` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M2.35** `crates/edm-shell/src/lists/offline.rs` lines 121-178 → `blood/edm-engine/edm/engine/lists_offline.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `key`, `charset_of`, `fetch`, `before`, `stop_pressed`. Uses: network. Tests: `a_secret_is_not_in_the_file` in `crates/edm-shell/src/connectors/tests.rs`, `a_page_read_a_moment_ago_is_not_read_again_and_an_old_reading_is_not_believed` in `crates/edm-shell/src/host/tests.rs`, `magnet_links_and_torrent_files_taken_from_another_program_can_be_given_back` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M2.36** `crates/edm-shell/src/lists/offline.rs` lines 179-253 → `blood/edm-engine/edm/engine/lists_offline.blood`. Write: `need`, `pages`. Tests: `a_crawl_skips_a_page_that_fails_and_stops_at_its_deadline` in `crates/edm-shell/src/lists/more_tests.rs`, `ftp_folders_that_fail_are_skipped_and_the_first_is_the_error` in `crates/edm-shell/src/lists/more_tests.rs`, `an_ftp_walk_stops_at_its_deadline_and_at_most_pages` in `crates/edm-shell/src/lists/more_tests.rs`.
- [ ] **M2.37** `crates/edm-shell/src/lists/offline.rs` lines 254-373 → `blood/edm-engine/edm/engine/lists_offline.blood`. Write: `resources`, `is_stylesheet`, `under`, `save_pages`, `save_pages_watched`. Uses: network, clock. Tests: `pages_saved_for_offline_reading_link_to_each_other_and_name_no_outside_address` in `crates/edm-shell/tests/crawl.rs`, `a_page_past_the_depth_is_not_saved_and_its_link_stays_a_web_address` in `crates/edm-shell/tests/crawl.rs`, `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`.
- [ ] **M2.38** `crates/edm-shell/src/lists/offline.rs` lines 374-424 → `blood/edm-engine/edm/engine/lists_offline.blood`. Write: `write`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **M2.39** `crates/edm-shell/src/lists/offline/markup.rs` lines 1-110 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `starts_ci`, `find_ci`, `unquote`. Name already in Blood, compare: `at`, `find_byte`. No Rust test found: write one from what the code says.
- [ ] **M2.40** `crates/edm-shell/src/lists/offline/markup.rs` lines 111-210 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `text`, `link_kind`. Name already in Blood, compare: `attributes`. Tests: `names_mirror_the_site_are_safe_and_never_given_twice` in `crates/edm-shell/src/lists/offline/tests.rs`, `lines_with_no_link_are_counted_and_comments_are_not` in `crates/edm-shell/src/app/import.rs`, `a_list_is_added_and_what_is_listed_already_can_be_skipped` in `crates/edm-shell/src/app/import.rs`.
- [ ] **M2.41** `crates/edm-shell/src/lists/offline/markup.rs` lines 211-290 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `tag`. No Rust test found: write one from what the code says.
- [ ] **M2.42** `crates/edm-shell/src/lists/offline/markup.rs` lines 291-406 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `scan`, `resolve`, `srcset_spots`, `string_end`. Name already in Blood, compare: `base_of`. Tests: `the_extension_is_told_what_the_connectors_take` in `crates/edm-shell/src/host/tests.rs`, `the_settings_file_carries_its_format_and_reads_the_same_without_it` in `crates/edm-shell/src/settings/tests.rs`, `a_windows_path_keeps_its_backslashes` in `crates/edm-shell/src/shell/after.rs`.
- [ ] **M2.43** `crates/edm-shell/src/lists/offline/markup.rs` lines 407-524 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `css_spots`, `relative`, `new_address`, `in_attribute`. Name already in Blood, compare: `encode`. Tests: `a_link_between_saved_files_is_a_relative_path` in `crates/edm-shell/src/lists/offline/tests.rs`, `a_download_is_refused_with_no_site_or_a_relative_folder` in `crates/edm-shell/src/app/backend/rows.rs`, `the_weekly_check_is_stamped_when_due_and_wanted` in `crates/edm-shell/src/app/update/tests.rs`.
- [ ] **M2.44** `crates/edm-shell/src/lists/offline/markup.rs` lines 525-605 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `in_css`, `css_text`, `css_edits`, `css_addresses`. Name already in Blood, compare: `apply`. Tests: `stylesheets_urls_and_imports_are_found_and_rewritten` in `crates/edm-shell/src/lists/offline/tests.rs`, `a_finished_row_takes_its_files_size_on_disk_read_once_a_path` in `crates/edm-shell/src/app/snapshot/tests.rs`, `ten_thousand_finished_rows_are_read_in_linear_time` in `crates/edm-shell/src/app/snapshot/tests.rs`.
- [ ] **M2.45** `crates/edm-shell/src/lists/offline/markup.rs` lines 606-692 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `rewrite_css`, `addresses`, `refresh_spot`, `safe_charset`. Tests: `a_base_href_is_what_links_are_read_against_and_is_left_out` in `crates/edm-shell/src/lists/offline/tests.rs`, `stylesheets_urls_and_imports_are_found_and_rewritten` in `crates/edm-shell/src/lists/offline/tests.rs`, `styles_in_a_page_srcsets_and_refreshes_are_rewritten` in `crates/edm-shell/src/lists/offline/tests.rs`.
- [ ] **M2.46** `crates/edm-shell/src/lists/offline/markup.rs` lines 693-768 → `blood/edm-engine/edm/engine/lists_offline_markup.blood`. Write: `rewrite_html`. Tests: `the_charset_the_server_said_is_kept_and_every_other_byte_too` in `crates/edm-shell/src/lists/offline/tests.rs`.
- [ ] **M2.47** `crates/edm-shell/src/lists/offline/names.rs` lines 1-92 → `blood/edm-engine/edm/engine/lists_offline_names.blood`. Write: `short_hash`, `shortened`, `clean`, `extension`, `extension_for`. Tests: `a_dropped_file_is_read_for_links_only_if_it_is_text_and_only_its_start` in `crates/edm-shell/src/app/links.rs`, `the_end_of_the_scheduled_downloads_comes_after_their_tries_again` in `crates/edm-shell/src/app/schedule.rs`, `the_real_world_lists_qualities_from_a_reading_kept_or_none_for_a_site_without_them` in `crates/edm-shell/src/host/coverage_tests.rs`.
- [ ] **M2.48** `crates/edm-shell/src/lists/offline/names.rs` lines 93-163 → `blood/edm-engine/edm/engine/lists_offline_names.blood`. Write: `site`, `file_name`, `numbered`, `key`, `folder_is_a_file`. Tests: `names_mirror_the_site_are_safe_and_never_given_twice` in `crates/edm-shell/src/lists/offline/tests.rs`, `saved_pages_and_files_are_linked_relatively_and_others_made_absolute` in `crates/edm-shell/src/lists/offline/tests.rs`, `a_page_further_in_links_back_up_the_folders` in `crates/edm-shell/src/lists/offline/tests.rs`.
- [ ] **M2.49** `crates/edm-shell/src/lists/offline/names.rs` lines 164-211 → `blood/edm-engine/edm/engine/lists_offline_names.blood`. Name already in Blood, compare: `place`. Tests: `names_mirror_the_site_are_safe_and_never_given_twice` in `crates/edm-shell/src/lists/offline/tests.rs`, `a_place_is_read_from_its_word_and_one_that_is_not_there_refused` in `crates/edm-shell/src/app/places/tests.rs`, `placing_the_changed_rows_alone_counts_as_placing_every_row` in `crates/edm-shell/src/app/places/tests.rs`.
- [ ] **M2.50** `crates/edm-shell/src/lists/reference_a.rs` lines 1-145 → `blood/edm-engine/edm/engine/lists_reference_a.blood`. Write: `read`, `outside`, `file_name`. Name already in Blood, compare: `parts`, `without_login`. Tests: `files_of_every_released_version_still_open` in `crates/edm-shell/tests/released_files.rs`, `a_thousand_requests_under_one_name_are_not_written_over` in `crates/edm-shell/src/host/coverage_tests.rs`, `a_browser_does_not_get_to_choose_where_a_request_is_written` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M2.51** `crates/edm-shell/src/backup.rs` lines 1-120 → `blood/edm-engine/edm/engine/backup.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `rounds`, `write`. Name already in Blood, compare: `without_login`, `split`. Uses: clock. Tests: `an_exported_address_carries_no_login` in `crates/edm-shell/src/app/backend/rows.rs`, `tries_again_are_as_many_as_allowed_in_one_window_and_start_over_at_the_next` in `crates/edm-shell/src/app/schedule.rs`, `names_mirror_the_site_are_safe_and_never_given_twice` in `crates/edm-shell/src/lists/offline/tests.rs`.
- [ ] **M2.52** `crates/edm-shell/src/backup.rs` lines 121-240 → `blood/edm-engine/edm/engine/backup.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `rounds`, `write`. Name already in Blood, compare: `without_login`, `split`. Uses: clock. Tests: `an_exported_address_carries_no_login` in `crates/edm-shell/src/app/backend/rows.rs`, `tries_again_are_as_many_as_allowed_in_one_window_and_start_over_at_the_next` in `crates/edm-shell/src/app/schedule.rs`, `names_mirror_the_site_are_safe_and_never_given_twice` in `crates/edm-shell/src/lists/offline/tests.rs`.
- [ ] **M2.53** `crates/edm-shell/src/backup.rs` lines 241-245 → `blood/edm-engine/edm/engine/backup.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `rounds`, `write`. Name already in Blood, compare: `without_login`, `split`. Uses: clock. Tests: `an_exported_address_carries_no_login` in `crates/edm-shell/src/app/backend/rows.rs`, `tries_again_are_as_many_as_allowed_in_one_window_and_start_over_at_the_next` in `crates/edm-shell/src/app/schedule.rs`, `names_mirror_the_site_are_safe_and_never_given_twice` in `crates/edm-shell/src/lists/offline/tests.rs`.
- [ ] **M2.54** `crates/edm-shell/src/backup.rs` lines 246-307 → `blood/edm-engine/edm/engine/backup.blood`. Write: `read`, `sealed`. Name already in Blood, compare: `opened`, `rows`, `open`. Tests: `a_backup_comes_back_whole_and_its_sign_ins_with_the_passphrase_alone` in `crates/edm-shell/src/backup/tests.rs`, `without_a_passphrase_the_sign_ins_stay_behind` in `crates/edm-shell/src/backup/tests.rs`, `files_of_every_released_version_still_open` in `crates/edm-shell/tests/released_files.rs`.
- [ ] **M2.55** `crates/edm-shell/src/backup.rs` lines 308-386 → `blood/edm-engine/edm/engine/backup.blood`. Write: `settings_over`, `back_up`, `restore_rows`. Name already in Blood, compare: `rows_for`. Tests: `a_backup_comes_back_whole_and_its_sign_ins_with_the_passphrase_alone` in `crates/edm-shell/src/backup/tests.rs`, `without_a_passphrase_the_sign_ins_stay_behind` in `crates/edm-shell/src/backup/tests.rs`, `a_newer_dms_backup_is_read_as_far_as_this_one_knows` in `crates/edm-shell/src/backup/tests.rs`.
- [ ] **M2.56** `crates/edm-shell/src/settings.rs` lines 1-120 → `blood/edm-engine/edm/engine/settings.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `default_text_size`, `default_sidebar_width`, `default_share_ratio`, `default_share_minutes`. Name already in Blood, compare: `yes`. No Rust test found: write one from what the code says.
- [ ] **M2.57** `crates/edm-shell/src/settings.rs` lines 121-240 → `blood/edm-engine/edm/engine/settings.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `default_text_size`, `default_sidebar_width`, `default_share_ratio`, `default_share_minutes`. Name already in Blood, compare: `yes`. No Rust test found: write one from what the code says.
- [ ] **M2.58** `crates/edm-shell/src/settings.rs` lines 241-343 → `blood/edm-engine/edm/engine/settings.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `default_text_size`, `default_sidebar_width`, `default_share_ratio`, `default_share_minutes`. Name already in Blood, compare: `yes`. No Rust test found: write one from what the code says.
- [ ] **M2.59** `crates/edm-shell/src/settings.rs` lines 344-444 → `blood/edm-engine/edm/engine/settings.blood`. Write: `exported`, `imported`, `keep_programs_of`. Tests: `exported_settings_carry_no_password_and_imported_ones_keep_this_computers` in `crates/edm-shell/src/settings/tests.rs`, `the_settings_file_carries_its_format_and_reads_the_same_without_it` in `crates/edm-shell/src/settings/tests.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M2.60** `crates/edm-shell/src/settings.rs` lines 445-518 → `blood/edm-engine/edm/engine/settings.blood`. Write: `keep_places_of`. No Rust test found: write one from what the code says.
- [ ] **M2.61** `crates/edm-shell/src/settings.rs` lines 530-573 → `blood/edm-engine/edm/engine/settings.blood`. Name already in Blood, compare: `open_at`. No Rust test found: write one from what the code says.
- [ ] **M2.62** `crates/edm-shell/src/settings.rs` lines 681-685 → `blood/edm-engine/edm/engine/settings.blood`. Write: `none_set`. No Rust test found: write one from what the code says.
- [ ] **M2.63** `crates/edm-shell/src/settings/engine.rs` lines 1-119 → `blood/edm-engine/edm/engine/settings_engine.blood`. Write: `peer_blocklist`, `recheck_every`, `parts_dir`, `queue_start_list`. Name already in Blood, compare: `options`. Tests: `the_settings_file_carries_its_format_and_reads_the_same_without_it` in `crates/edm-shell/src/settings/tests.rs`, `a_change_that_cannot_work_is_refused_and_an_old_one_blocks_nothing` in `crates/edm-shell/src/settings/tests.rs`, `a_parts_folder_is_a_full_path_or_dms_own` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.64** `crates/edm-shell/src/settings/engine.rs` lines 120-176 → `blood/edm-engine/edm/engine/settings_engine.blood`. Write: `minutes_to_next_wake`, `queue_limit_map`, `client`, `read_timeout`, `categories`. Uses: network. Tests: `a_queues_own_schedule_wakes_the_computer_when_its_window_opens` in `crates/edm-shell/src/settings/tests.rs`, `attempts_timeouts_and_site_limits_are_held_to_what_the_engine_takes` in `crates/edm-shell/src/settings/tests.rs`, `the_settings_file_carries_its_format_and_reads_the_same_without_it` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.65** `crates/edm-shell/src/settings/engine.rs` lines 177-224 → `blood/edm-engine/edm/engine/settings_engine.blood`. Write: `allowance`, `network_allowances`, `speed_limit_bytes`, `speed_limit_bytes_now`. Name already in Blood, compare: `network_name`. Tests: `the_speed_limit_is_read_in_the_unit_the_engine_counts` in `crates/edm-shell/src/settings/tests.rs`, `a_schedules_when_done_is_put_away_unused_unless_changed_since` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`, `the_two_download_switches_reach_the_engine` in `crates/edm-shell/src/shell/start.rs`.
- [ ] **M2.66** `crates/edm-shell/src/settings/engine.rs` lines 225-257 → `blood/edm-engine/edm/engine/settings_engine.blood`. Write: `speed_limit_bytes_at`, `speed_limit_bytes_for`, `quality`. Tests: `a_quality_is_read_as_the_engine_means_it` in `crates/edm-shell/src/settings/tests.rs`, `settings_written_by_an_earlier_version_still_read` in `crates/edm-shell/src/settings/tests.rs`, `the_slow_hours_lower_the_limit_in_their_hours_only` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.67** `crates/edm-shell/src/settings/pages.rs` lines 1-120 → `blood/edm-engine/edm/engine/settings_pages.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `default_download_dir`. No Rust test found: write one from what the code says.
- [ ] **M2.68** `crates/edm-shell/src/settings/pages.rs` lines 121-240 → `blood/edm-engine/edm/engine/settings_pages.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `default_download_dir`. No Rust test found: write one from what the code says.
- [ ] **M2.69** `crates/edm-shell/src/settings/pages.rs` lines 241-286 → `blood/edm-engine/edm/engine/settings_pages.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `default_download_dir`. No Rust test found: write one from what the code says.
- [ ] **M2.70** `crates/edm-shell/src/settings/pages.rs` lines 287-299 → `blood/edm-engine/edm/engine/settings_pages.blood`. Write: `go_on`. Tests: `a_stopped_row_resumes_a_failed_one_retries_and_a_held_one_is_asked_about` in `crates/edm-shell/src/app/rules/tests.rs`.
- [ ] **M2.71** `crates/edm-shell/src/settings/pages.rs` lines 405-437 → `blood/edm-engine/edm/engine/settings_pages.blood`. Write: `default_attempts`, `default_read_timeout`, `default_quality`, `default_folders`. No Rust test found: write one from what the code says.
- [ ] **M2.72** `crates/edm-shell/src/settings/restore.rs` lines 1-49 → `blood/edm-engine/edm/engine/settings_restore.blood`. Write: `restored`. Tests: `exported_settings_carry_no_password_and_imported_ones_keep_this_computers` in `crates/edm-shell/src/settings/tests.rs`, `without_a_passphrase_the_sign_ins_stay_behind` in `crates/edm-shell/src/backup/tests.rs`, `a_restore_adds_no_row_twice` in `crates/edm-shell/src/backup/tests.rs`.
- [ ] **M2.73** `crates/edm-shell/src/settings/scale.rs` lines 1-95 → `blood/edm-engine/edm/engine/settings_scale.blood`. Write: `stepped`, `index`. Name already in Blood, compare: `held`, `percent`. Tests: `the_text_size_is_one_of_its_stops_kept_and_stepped` in `crates/edm-shell/src/settings/tests.rs`, `a_settings_file_with_a_byte_order_mark_is_read` in `crates/edm-shell/src/settings/tests.rs`, `a_saved_category_that_works_here_is_kept_and_a_new_one_is_portable` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.74** `crates/edm-shell/src/settings/scale.rs` lines 96-124 → `blood/edm-engine/edm/engine/settings_scale.blood`. Write: `read`. No Rust test found: write one from what the code says.
- [ ] **M2.75** `crates/edm-shell/src/settings/sites.rs` lines 1-119 → `blood/edm-engine/edm/engine/settings_sites.blood`. Write: `headers_onto`, `site_rule_for`, `schedule_for`, `with_site_rule`, `site_headers`. Tests: `a_site_rule_gives_its_sites_downloads_a_folder_and_a_speed_unless_chosen_otherwise` in `crates/edm-shell/src/settings/tests.rs`, `a_site_rules_agent_and_headers_join_a_downloads_own` in `crates/edm-shell/src/settings/tests.rs`, `a_queue_with_a_schedule_of_its_own_uses_it_and_the_rest_use_the_shared_one` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M2.76** `crates/edm-shell/src/settings/sites.rs` lines 120-163 → `blood/edm-engine/edm/engine/settings_sites.blood`. Write: `with_login`. Tests: `a_site_login_goes_on_the_hosts_it_names_and_no_others` in `crates/edm-shell/src/settings/tests.rs`, `a_scripts_folder_is_held_to_the_download_folder` in `crates/edm-shell/src/app/control_api/tests.rs`, `the_list_says_whether_a_row_is_signed_in_and_never_what_with` in `crates/edm-shell/src/app/control_api/tests.rs`.

#### Steps of M3. The browser

- [ ] **M3.01** The package `blood/edm-shell`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **M3.02** `crates/edm-shell/src/host.rs` lines 1-120 → `blood/edm-shell/edm/shell/host.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `inbox`, `ring`, `page_link`. Name already in Blood, compare: `frame`, `read_frame`. Uses: files, network. Tests: `the_real_world_rings_a_running_dms_bell_and_reads_the_clock` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_host_in_the_real_world_answers_the_browser_s_hello` in `crates/edm-shell/src/host/coverage_tests.rs`, `a_message_survives_being_framed_and_read_back` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.03** `crates/edm-shell/src/host.rs` lines 121-225 → `blood/edm-shell/edm/shell/host.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `inbox`, `ring`, `page_link`. Name already in Blood, compare: `frame`, `read_frame`. Uses: files, network. Tests: `the_real_world_rings_a_running_dms_bell_and_reads_the_clock` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_host_in_the_real_world_answers_the_browser_s_hello` in `crates/edm-shell/src/host/coverage_tests.rs`, `a_message_survives_being_framed_and_read_back` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.04** `crates/edm-shell/src/host.rs` lines 226-331 → `blood/edm-shell/edm/shell/host.blood`. Write: `deposit`, `file_new`. Uses: files. Tests: `a_thousand_requests_under_one_name_are_not_written_over` in `crates/edm-shell/src/host/coverage_tests.rs`, `a_request_lands_where_the_app_looks` in `crates/edm-shell/src/host/tests.rs`, `a_browser_does_not_get_to_choose_where_a_request_is_written` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.05** `crates/edm-shell/src/host.rs` lines 332-425 → `blood/edm-shell/edm/shell/host.blood`. Write: `launch_desktop`, `opened_through_system`, `app_bundle`, `keep_pipes_from_children`. Uses: a program, C. Tests: `a_message_survives_being_framed_and_read_back` in `crates/edm-shell/src/host/tests.rs`, `the_app_a_program_is_in_is_the_bundle_around_its_macos_folder` in `crates/edm-shell/src/host/tests.rs`, `only_a_sandboxed_host_in_a_bundle_opens_edm_through_the_system` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.06** `crates/edm-shell/src/host.rs` lines 426-458 → `blood/edm-shell/edm/shell/host.blood`. Write: `catch_rules`, `saved`, `app_running`, `launch`, `ring`. Tests: `the_real_world_knows_whether_edm_runs_and_says_why_it_cannot_tell` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_real_world_starts_edm_detached_from_the_browser_and_remembers_it_did` in `crates/edm-shell/src/host/coverage_tests.rs`, `no_half_written_request_is_left_for_the_app_to_read` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.07** `crates/edm-shell/src/host.rs` lines 459-504 → `blood/edm-shell/edm/shell/host.blood`. Write: `reachable`, `reachable_with`, `formats`, `now_ms`, `app_running`. Uses: clock. Tests: `no_half_written_request_is_left_for_the_app_to_read` in `crates/edm-shell/src/host/tests.rs`, `the_real_world_asks_the_server_what_it_sends` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_real_world_knows_whether_edm_runs_and_says_why_it_cannot_tell` in `crates/edm-shell/src/host/coverage_tests.rs`.
- [ ] **M3.08** `crates/edm-shell/src/host.rs` lines 505-585 → `blood/edm-shell/edm/shell/host.blood`. Write: `launch`, `ring`, `reachable`, `reachable_with`. Tests: `the_real_world_asks_the_server_what_it_sends` in `crates/edm-shell/src/host/coverage_tests.rs`, `no_half_written_request_is_left_for_the_app_to_read` in `crates/edm-shell/src/host/tests.rs`, `a_change_of_the_setting_meanwhile_is_the_one_that_stands` in `crates/edm-shell/src/app/backend/login_tests.rs`.
- [ ] **M3.09** `crates/edm-shell/src/host.rs` lines 586-677 → `blood/edm-shell/edm/shell/host.blood`. Write: `formats`, `warm_main`, `serve_here`, `serve`. Name already in Blood, compare: `run`. Tests: `the_weekly_check_is_stamped_when_due_and_wanted` in `crates/edm-shell/src/app/update/tests.rs`, `a_start_page_that_sends_everyone_to_another_host_is_searched_there` in `crates/edm-shell/tests/crawl.rs`, `files_outside_the_size_limits_are_left_out_and_unknown_sizes_kept` in `crates/edm-shell/tests/crawl.rs`.
- [ ] **M3.10** `crates/edm-shell/src/host/answer.rs` lines 1-121 → `blood/edm-shell/edm/shell/host_answer.blood`. Name already in Blood, compare: `answer`. Uses: files. Tests: `the_real_world_rings_a_running_dms_bell_and_reads_the_clock` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_real_world_asks_the_server_what_it_sends` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_host_in_the_real_world_answers_the_browser_s_hello` in `crates/edm-shell/src/host/coverage_tests.rs`.
- [ ] **M3.11** `crates/edm-shell/src/host/answer.rs` lines 122-246 → `blood/edm-shell/edm/shell/host_answer.blood`. Name already in Blood, compare: `take`. Uses: files. Tests: `a_hand_off_whose_name_cannot_be_a_file_is_refused_with_why` in `crates/edm-shell/src/host/coverage_tests.rs`, `a_picture_and_the_sound_that_goes_with_it_reach_the_app_together` in `crates/edm-shell/src/host/tests.rs`, `a_caught_hand_off_at_the_new_version_is_answered_at_the_old` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.12** `crates/edm-shell/src/host/answer.rs` lines 247-337 → `blood/edm-shell/edm/shell/host_answer.blood`. Write: `menu_start`, `unwritable`. Uses: files, clock. Tests: `a_folder_edm_may_not_write_to_is_said_before_a_download_is_taken` in `crates/edm-shell/src/host/tests.rs`, `a_click_on_the_apps_own_item_hands_over_the_best_address_it_has` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.13** `crates/edm-shell/src/host/answer.rs` lines 338-378 → `blood/edm-shell/edm/shell/host_answer.blood`. Write: `checked`. Tests: `a_caught_hand_off_at_the_new_version_is_answered_at_the_old` in `crates/edm-shell/src/host/tests.rs`, `the_list_says_whether_a_row_is_signed_in_and_never_what_with` in `crates/edm-shell/src/app/control_api/tests.rs`, `the_weekly_check_is_due_after_a_week_and_not_before` in `crates/edm-shell/src/app/update/tests.rs`.
- [ ] **M3.14** `crates/edm-shell/src/host/formats.rs` lines 1-88 → `blood/edm-shell/edm/shell/host_formats.blood`. Write: `now_secs`, `formats_key`, `formats_file`, `recalled_formats`, `remember_formats`. Uses: files, clock. Tests: `the_real_world_lists_qualities_from_a_reading_kept_or_none_for_a_site_without_them` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_formats_cache_stays_a_list_and_the_extension_file_carries_its_format` in `crates/edm-shell/src/host/coverage_tests.rs`, `the_real_world_lists_a_youtube_video_s_qualities_from_its_page_and_keeps_them` in `crates/edm-shell/src/host/coverage_tests.rs`.
- [ ] **M3.15** `crates/edm-shell/src/host/parent.rs` lines 1-112 → `blood/edm-shell/edm/shell/host_parent.blood`. Write: `is_go_between`, `parent_browser`, `processes`. Name already in Blood, compare: `browser_named`. Uses: C. Tests: `browsers_are_named_as_people_know_them_on_every_system` in `crates/edm-shell/src/host/parent.rs`.
- [ ] **M3.16** `crates/edm-shell/src/host/parent.rs` lines 113-134 → `blood/edm-shell/edm/shell/host_parent.blood`. Write: `walk_up`. Tests: `the_browser_is_found_past_the_cmd_it_starts_the_host_through` in `crates/edm-shell/src/host/parent.rs`.
- [ ] **M3.17** `crates/edm-shell/src/host/replies.rs` lines 1-114 → `blood/edm-shell/edm/shell/host_replies.blood`. Write: `hello_reply`, `links_reply`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **M3.18** `crates/edm-shell/src/host/seen.rs` lines 1-60 → `blood/edm-shell/edm/shell/host_seen.blood`. Write: `extension_file`, `note_extension`, `extension_heard`, `browser_seen_file`, `mark_browser_seen`. Uses: files. Tests: `the_formats_cache_stays_a_list_and_the_extension_file_carries_its_format` in `crates/edm-shell/src/host/coverage_tests.rs`, `every_frame_a_released_extension_sends_is_answered` in `crates/edm-shell/src/host/tests.rs`, `an_extensions_greeting_is_kept` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.19** `crates/edm-shell/src/host/seen.rs` lines 61-125 → `blood/edm-shell/edm/shell/host_seen.blood`. Write: `note_browser`, `note_browser_at`, `browsers_heard_all`, `browsers_seen`, `browsers_heard`. Uses: files, clock. Tests: `each_browser_is_kept_with_when_it_was_last_heard` in `crates/edm-shell/src/host/tests.rs`, `each_browser_that_said_hello_is_noted_once` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.20** `crates/edm-shell/src/host/seen.rs` lines 126-131 → `blood/edm-shell/edm/shell/host_seen.blood`. Write: `browser_seen`. Tests: `a_hello_is_remembered_so_the_window_stops_offering_the_extension` in `crates/edm-shell/src/host/tests.rs`, `each_browser_that_said_hello_is_noted_once` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.21** `crates/edm-shell/src/host/served.rs` lines 1-80 → `blood/edm-shell/edm/shell/host_served.blood`. Write: `served`, `found`. Name already in Blood, compare: `adopt`, `apply`. Uses: files. Tests: `the_real_world_asks_the_server_what_it_sends` in `crates/edm-shell/src/host/coverage_tests.rs`, `a_hello_says_what_this_app_is` in `crates/edm-shell/src/host/tests.rs`, `a_sign_in_page_served_in_place_of_the_file_leaves_it_with_the_browser` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.22** `crates/edm-shell/src/register.rs` lines 1-133 → `blood/edm-shell/edm/shell/register.blood`. Write: `register`, `unregister`. Uses: files. Tests: `each_installed_browser_gets_the_manifest_its_family_reads` in `crates/edm-shell/src/register/tests.rs`, `register_and_unregister_on_the_command_line_write_and_remove_the_manifests` in `crates/edm-shell/tests/register_cover.rs`, `an_installed_app_registers_itself_once_and_keeps_extra_ids` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.23** `crates/edm-shell/src/register.rs` lines 134-246 → `blood/edm-shell/edm/shell/register.blood`. Write: `ensure`, `ensure_this_copy`. Uses: files. Tests: `an_installed_app_registers_itself_once_and_keeps_extra_ids` in `crates/edm-shell/src/register/tests.rs`, `a_browser_installed_after_edm_registered_is_registered_at_the_next_check` in `crates/edm-shell/src/register/tests.rs`, `with_no_browser_installed_there_is_nothing_to_do` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.24** `crates/edm-shell/src/register.rs` lines 247-337 → `blood/edm-shell/edm/shell/register.blood`. Write: `refresh_windows_handlers`, `ids_allowed_by`, `allowed_ids`, `may_claim`, `ensure_if_claimed`. Uses: files. Tests: `a_development_build_does_not_claim_the_browsers` in `crates/edm-shell/src/register/tests.rs`, `a_start_writes_the_windows_handlers_an_older_version_never_wrote` in `crates/edm-shell/src/register/tests.rs`, `edm_is_listed_in_default_apps_with_keys_of_its_own_alone` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.25** `crates/edm-shell/src/register.rs` lines 338-446 → `blood/edm-shell/edm/shell/register.blood`. Write: `worth_saying`, `ensure_and_say`, `failed_words`, `from_args`. Tests: `a_registration_failure_is_said_once_until_it_changes_or_clears` in `crates/edm-shell/src/register/tests.rs`, `only_the_two_flags_are_taken_as_registering` in `crates/edm-shell/src/register/tests.rs`, `register_and_unregister_on_the_command_line_write_and_remove_the_manifests` in `crates/edm-shell/tests/register_cover.rs`.
- [ ] **M3.26** `crates/edm-shell/src/register/browsers.rs` lines 1-129 → `blood/edm-shell/edm/shell/register_browsers.blood`. Write: `here`, `unpacked_has`, `browser`, `installed`. Name already in Blood, compare: `has`. Uses: files. Tests: `each_installed_browser_gets_the_manifest_its_family_reads` in `crates/edm-shell/src/register/tests.rs`, `a_browser_installed_but_never_opened_is_registered_by_its_program` in `crates/edm-shell/src/register/tests.rs`, `a_browser_installed_after_edm_registered_is_registered_at_the_next_check` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.27** `crates/edm-shell/src/register/browsers.rs` lines 130-238 → `blood/edm-shell/edm/shell/register_browsers.blood`. Write: `manifest`, `installed_browsers`. Tests: `an_installed_app_registers_itself_once_and_keeps_extra_ids` in `crates/edm-shell/src/register/tests.rs`, `a_browser_installed_after_edm_registered_is_registered_at_the_next_check` in `crates/edm-shell/src/register/tests.rs`, `each_installed_browser_gets_the_manifest_its_family_reads` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.28** `crates/edm-shell/src/register/browsers.rs` lines 239-337 → `blood/edm-shell/edm/shell/register_browsers.blood`. Write: `installed_where`. Name already in Blood, compare: `places`. Tests: `a_browser_installed_after_edm_registered_is_registered_at_the_next_check` in `crates/edm-shell/src/register/tests.rs`, `firefox_unpacked_into_opt_is_registered` in `crates/edm-shell/src/register/tests.rs`, `each_installed_browser_gets_the_manifest_its_family_reads` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.29** `crates/edm-shell/src/register/handlers.rs` lines 1-93 → `blood/edm-shell/edm/shell/register_handlers.blood`. Write: `reg_args`, `magnet_keys`, `magnet_is_ours`, `register_magnet_windows`, `unregister_magnet_windows`. Tests: `on_windows_edm_becomes_the_magnet_handler_unless_another_program_is` in `crates/edm-shell/src/register/tests.rs`, `on_windows_only_a_magnet_key_that_is_dms_is_removed` in `crates/edm-shell/src/register/tests.rs`, `every_list_the_registration_writes_is_read_as_one_call` in `crates/edm-shell/src/registry/tests.rs`.
- [ ] **M3.30** `crates/edm-shell/src/register/handlers.rs` lines 94-194 → `blood/edm-shell/edm/shell/register_handlers.blood`. Write: `torrent_keys`, `torrent_is_ours`, `register_torrent_windows`, `unregister_torrent_windows`. Tests: `on_windows_a_torrent_file_opens_with_edm_unless_another_program_has_it` in `crates/edm-shell/src/register/tests.rs`, `on_windows_only_a_torrent_registration_that_is_dms_is_removed` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.31** `crates/edm-shell/src/register/handlers.rs` lines 195-307 → `blood/edm-shell/edm/shell/register_handlers.blood`. Write: `default_apps_keys`, `listed_in_default_apps`, `list_in_default_apps`, `unlist_from_default_apps`. Tests: `edm_is_listed_in_default_apps_with_keys_of_its_own_alone` in `crates/edm-shell/src/register/tests.rs`, `taken_out_of_default_apps_only_dms_own_keys_are_deleted` in `crates/edm-shell/src/register/tests.rs`, `every_list_the_registration_writes_is_read_as_one_call` in `crates/edm-shell/src/registry/tests.rs`.
- [ ] **M3.32** `crates/edm-shell/src/register/handlers.rs` lines 308-403 → `blood/edm-shell/edm/shell/register_handlers.blood`. Write: `magnet_owner`, `torrent_owner`, `take_magnet_windows`, `give_back_magnet_windows`, `take_torrent_windows`. Uses: files. Tests: `magnet_links_and_torrent_files_taken_from_another_program_can_be_given_back` in `crates/edm-shell/src/register/tests.rs`, `who_opens_magnet_links_and_torrent_files_is_read_from_the_keys` in `crates/edm-shell/src/register/tests.rs`, `who_has_torrent_files_is_another_program_when_the_extension_is_set_without_dms_marker` in `crates/edm-shell/tests/register_cover.rs`.
- [ ] **M3.33** `crates/edm-shell/src/register/handlers.rs` lines 404-427 → `blood/edm-shell/edm/shell/register_handlers.blood`. Write: `give_back_torrent_windows`, `magnet_backup`, `torrent_backup`. Uses: files. Tests: `magnet_links_and_torrent_files_taken_from_another_program_can_be_given_back` in `crates/edm-shell/src/register/tests.rs`, `giving_back_what_edm_never_had_removes_nothing_and_still_imports_the_backup` in `crates/edm-shell/tests/register_cover.rs`, `the_backups_of_what_another_program_had_are_kept_in_dms_home` in `crates/edm-shell/tests/register_cover.rs`.
- [ ] **M3.34** `crates/edm-shell/src/register/manifests.rs` lines 1-123 → `blood/edm-shell/edm/shell/register_manifests.blood`. Write: `with`, `manifest`, `protected`, `transient_on`, `transient`. Tests: `an_installed_app_registers_itself_once_and_keeps_extra_ids` in `crates/edm-shell/src/register/tests.rs`, `each_installed_browser_gets_the_manifest_its_family_reads` in `crates/edm-shell/src/register/tests.rs`, `a_program_that_is_not_there_is_not_registered` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M3.35** `crates/edm-shell/src/register/manifests.rs` lines 124-150 → `blood/edm-shell/edm/shell/register_manifests.blood`. Write: `mounted_read_only`. Uses: C. Tests: `a_translocated_copy_or_a_disk_image_is_refused_on_macos_only` in `crates/edm-shell/src/register/tests.rs`, `a_path_that_cannot_be_asked_about_is_taken_as_writable` in `crates/edm-shell/tests/register_cover.rs`.
- [ ] **M3.36** `crates/edm-shell/src/clicknload.rs` lines 1-159 → `blood/edm-shell/edm/shell/clicknload.blood`. Write: `end`, `reply`, `response`, `read_request`. Name already in Blood, compare: `answer`. Uses: network. Tests: `a_request_over_the_cap_or_that_never_ends_is_dropped` in `crates/edm-shell/src/clicknload.rs`, `a_page_asking_whether_edm_listens_is_answered` in `crates/edm-shell/src/clicknload.rs`, `a_request_whose_host_is_not_loopbacks_own_is_refused` in `crates/edm-shell/src/clicknload.rs`.
- [ ] **M3.37** `crates/edm-shell/src/clicknload.rs` lines 160-222 → `blood/edm-shell/edm/shell/clicknload.blood`. Write: `serve`, `listen`. Name already in Blood, compare: `apply`. Uses: network, clock. Tests: `a_listener_hands_over_links_over_a_real_connection_and_stops_when_turned_off` in `crates/edm-shell/src/clicknload.rs`, `a_request_over_the_cap_or_that_never_ends_is_dropped` in `crates/edm-shell/src/clicknload.rs`, `a_running_download_given_a_new_address_is_stopped_changed_and_started_again` in `crates/edm-shell/src/app/backend/rows.rs`.
- [ ] **M3.38** `crates/edm-shell/src/from_phone.rs` lines 1-126 → `blood/edm-shell/edm/shell/from_phone.blood`. Write: `random`, `new_key`, `sealing_key`, `is_key`, `bound_to`. Uses: network. Tests: `only_a_paired_phone_adds_a_link` in `crates/edm-shell/src/from_phone/tests.rs`, `a_key_is_128_bits_and_only_a_whole_one_is_taken` in `crates/edm-shell/src/from_phone/tests.rs`, `a_phone_is_paired_once_it_has_an_address_and_a_whole_key` in `crates/edm-shell/src/from_phone/tests.rs`.
- [ ] **M3.39** `crates/edm-shell/src/from_phone.rs` lines 127-180 → `blood/edm-shell/edm/shell/from_phone.blood`. Write: `seal`, `read_all`, `read_message`, `write_message`. Name already in Blood, compare: `open`. Uses: network, clock. Tests: `only_a_paired_phone_adds_a_link` in `crates/edm-shell/src/from_phone/tests.rs`.
- [ ] **M3.40** `crates/edm-shell/src/from_phone.rs` lines 181-268 → `blood/edm-shell/edm/shell/from_phone.blood`. Write: `links_of`, `exchange`, `is_near`, `end`, `listen`. Uses: network, clock. Tests: `a_listener_hands_over_links_over_a_real_connection_and_stops_when_turned_off` in `crates/edm-shell/src/clicknload.rs`, `a_request_over_the_cap_or_that_never_ends_is_dropped` in `crates/edm-shell/src/clicknload.rs`, `only_a_paired_phone_adds_a_link` in `crates/edm-shell/src/from_phone/tests.rs`.
- [ ] **M3.41** `crates/edm-shell/src/from_phone.rs` lines 269-319 → `blood/edm-shell/edm/shell/from_phone.blood`. Write: `paired`. Name already in Blood, compare: `apply`, `send`. Uses: network, clock. Tests: `a_listener_hands_over_links_over_a_real_connection_and_stops_when_turned_off` in `crates/edm-shell/src/clicknload.rs`, `links_are_asked_about_and_what_fails_is_said` in `crates/edm-shell/src/app/lookups/tests.rs`, `a_stream_a_turned_away_page_and_a_missing_file_are_each_told_as_such` in `crates/edm-shell/src/app/lookups/tests.rs`.
- [ ] **M3.42** `crates/edm-shell/src/connectors.rs` lines 1-143 → `blood/edm-shell/edm/shell/connectors.blood`. Name already in Blood, compare: `start`, `list`, `tell`, `change`, `fill`. Uses: files. Tests: `a_download_that_ends_is_written_for_the_recent_list` in `crates/edm-shell/src/app/going/tests.rs`, `a_dropped_file_is_read_for_links_only_if_it_is_text_and_only_its_start` in `crates/edm-shell/src/app/links.rs`, `a_finished_row_takes_its_files_size_on_disk_read_once_a_path` in `crates/edm-shell/src/app/snapshot/tests.rs`.
- [ ] **M3.43** `crates/edm-shell/src/connectors.rs` lines 144-217 → `blood/edm-shell/edm/shell/connectors.blood`. Write: `begin`, `try_link`, `while_held`, `remove`. Name already in Blood, compare: `add`. Tests: `subscribers_hear_a_downloads_life_through_the_sessions_reads` in `crates/edm-shell/src/app/session/no_window_tests.rs`, `a_full_settings_file_reads_into_the_pages_and_is_written_back_the_same` in `crates/edm-shell/src/settings/tests.rs`, `register_and_unregister_on_the_command_line_write_and_remove_the_manifests` in `crates/edm-shell/tests/register_cover.rs`.
- [ ] **M3.44** `crates/edm-shell/src/connectors.rs` lines 218-321 → `blood/edm-shell/edm/shell/connectors.blood`. Write: `hello`, `load`, `save`. Name already in Blood, compare: `of`, `set`. Uses: files. Tests: `away_from_windows_edm_never_says_windows_may_be_asking` in `crates/edm-shell/src/firewall.rs`, `a_secret_is_not_in_the_file` in `crates/edm-shell/src/connectors/tests.rs`, `the_text_size_is_one_of_its_stops_kept_and_stepped` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M3.45** `crates/edm-shell/src/connectors.rs` lines 322-407 → `blood/edm-shell/edm/shell/connectors.blood`. Write: `forget`, `chosen`, `values`. Name already in Blood, compare: `at`, `kept`. Tests: `the_settings_file_carries_its_format_and_reads_the_same_without_it` in `crates/edm-shell/src/settings/tests.rs`, `the_speed_commands_ask_for_their_limit_and_keep_the_last` in `crates/edm-shell/src/app/commands/tests.rs`, `a_followed_playlist_that_gains_a_video_adds_only_that_one_to_its_queue` in `crates/edm-shell/src/app/follow/tests.rs`.
- [ ] **M3.46** `crates/edm-shell/src/connectors.rs` lines 408-463 → `blood/edm-shell/edm/shell/connectors.blood`. Write: `keys`, `forget`, `get`. Name already in Blood, compare: `name`, `put`. Tests: `links_sent_are_taken_and_others_refused_with_why` in `crates/edm-shell/src/clicknload.rs`, `the_browsers_found_are_offered_with_their_stores` in `crates/edm-shell/src/register.rs`, `every_command_has_its_own_name_and_label` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M3.47** `crates/edm-shell/src/registry.rs` lines 1-120 → `blood/edm-shell/edm/shell/registry.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `split_root`, `strings`, `program`. Name already in Blood, compare: `parse`, `run`. Tests: `a_rule_naming_the_program_is_an_answer_whatever_its_case` in `crates/edm-shell/src/firewall.rs`, `away_from_windows_edm_never_says_windows_may_be_asking` in `crates/edm-shell/src/firewall.rs`, `a_browser_unpacked_into_a_folder_of_its_own_counts_only_with_its_program` in `crates/edm-shell/src/register.rs`.
- [ ] **M3.48** `crates/edm-shell/src/registry.rs` lines 121-185 → `blood/edm-shell/edm/shell/registry.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `split_root`, `strings`, `program`. Name already in Blood, compare: `parse`, `run`. Tests: `a_rule_naming_the_program_is_an_answer_whatever_its_case` in `crates/edm-shell/src/firewall.rs`, `away_from_windows_edm_never_says_windows_may_be_asking` in `crates/edm-shell/src/firewall.rs`, `a_browser_unpacked_into_a_folder_of_its_own_counts_only_with_its_program` in `crates/edm-shell/src/register.rs`.
- [ ] **M3.49** `crates/edm-shell/src/registry.rs` lines 186-224 → `blood/edm-shell/edm/shell/registry.blood`. Write: `value_name`, `pointer`, `checked`, `handle`. Name already in Blood, compare: `wide`. Tests: `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `the_list_says_whether_a_row_is_signed_in_and_never_what_with` in `crates/edm-shell/src/app/control_api/tests.rs`, `an_unchanged_shared_row_is_passed_over` in `crates/edm-shell/src/app/events/tests.rs`.
- [ ] **M3.50** `crates/edm-shell/src/registry.rs` lines 234-325 → `blood/edm-shell/edm/shell/registry.blood`. Write: `create`. Name already in Blood, compare: `open`, `run`. Uses: C. Tests: `a_folder_edm_may_not_write_to_is_said_before_a_download_is_taken` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M3.51** `crates/edm-shell/src/registry.rs` lines 326-384 → `blood/edm-shell/edm/shell/registry.blood`. Write: `strings`. Uses: C. Tests: `a_dropped_address_a_plist_and_files_with_no_link_line_are_read` in `crates/edm-shell/src/app/links.rs`, `on_windows_a_key_is_written_read_and_removed_without_reg_exe` in `crates/edm-shell/src/registry/tests.rs`.

#### Steps of M4. The commands

- [ ] **M4.001** The package `blood/edm-shell`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **M4.002** `crates/edm-shell/src/shell.rs` lines 1-147 → `blood/edm-shell/edm/shell/shell.blood`. Write: `posted`, `add_options`, `unusable`. Tests: `odds_and_ends_of_the_command_line_and_the_hand_off` in `crates/edm-shell/tests/shell_cover.rs`, `a_picture_and_the_sound_that_goes_with_it_reach_the_app_together` in `crates/edm-shell/src/host/tests.rs`, `a_forms_answer_is_taken_without_asking_and_its_form_goes_with_it` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M4.003** `crates/edm-shell/src/shell.rs` lines 148-235 → `blood/edm-shell/edm/shell/shell.blood`. Write: `magnet_names_a_torrent`, `checksum`. Name already in Blood, compare: `add`. Tests: `a_held_download_goes_on_when_the_limit_lets_it` in `crates/edm-shell/tests/rules.rs`, `an_exported_list_brings_back_queue_note_name_and_digest` in `crates/edm-shell/src/app/backend/rows.rs`, `a_list_reads_back_as_it_was_written` in `crates/edm-shell/src/lists/tests.rs`.
- [ ] **M4.004** `crates/edm-shell/src/shell/after.rs` lines 1-130 → `blood/edm-shell/edm/shell/shell_after.blood`. Write: `words_with`, `run_program`, `interpreter_would_run`, `run_after`. Name already in Blood, compare: `words`. Uses: a program. Tests: `a_windows_path_keeps_its_backslashes` in `crates/edm-shell/src/shell/after.rs`, `a_name_an_interpreter_would_run_is_kept_from_its_line` in `crates/edm-shell/src/shell/after.rs`, `a_command_line_is_split_as_a_shell_splits_it` in `crates/edm-shell/src/shell/tests.rs`.
- [ ] **M4.005** `crates/edm-shell/src/shell/inbox.rs` lines 1-79 → `blood/edm-shell/edm/shell/shell_inbox.blood`. Write: `route_to_window`, `routed_to_window`, `hand_to_running`, `leave`, `opened_by_system`. Uses: files. Tests: `when_done_is_read_and_left_for_the_window` in `crates/edm-shell/src/shell/tests.rs`, `links_and_torrents_the_system_opens_one_after_another_all_reach_the_window` in `crates/edm-shell/src/shell/tests.rs`, `new_download_is_read_and_left_for_the_window_that_opens_add_url` in `crates/edm-shell/src/shell/tests.rs`.
- [ ] **M4.006** `crates/edm-shell/src/shell/inbox.rs` lines 80-113 → `blood/edm-shell/edm/shell/shell_inbox.blood`. Write: `ask_running_to_retry`, `ask_running_to_stop_all`, `retry_asked`, `leave_new_download`, `leave_when_done`. Tests: `a_notifications_retry_is_asked_through_the_inbox` in `crates/edm-shell/src/shell/tests.rs`.
- [ ] **M4.007** `crates/edm-shell/src/shell/inbox.rs` lines 114-143 → `blood/edm-shell/edm/shell/shell_inbox.blood`. Write: `hand_off`, `ask_running_to_quit`. Tests: `a_quit_is_asked_only_of_a_running_dm` in `crates/edm-shell/src/shell/tests.rs`, `a_launch_that_hands_off_registers_first_and_still_hands_off_when_that_fails` in `crates/edm-shell/src/shell/tests.rs`.
- [ ] **M4.008** `crates/edm-shell/src/shell/inbox.rs` lines 144-289 → `blood/edm-shell/edm/shell/shell_inbox.blood`. Write: `watch_inbox`. Uses: files. Tests: `the_inbox_watcher_takes_each_kind_of_hand_off_and_keeps_what_it_cannot_read` in `crates/edm-shell/tests/shell_cover.rs`.
- [ ] **M4.009** `crates/edm-shell/src/shell/inbox.rs` lines 290-367 → `blood/edm-shell/edm/shell/shell_inbox.blood`. Write: `take_from_browser`, `open_bell`, `wait_for_inbox`. Uses: files, network, clock. Tests: `the_doorbell_wakes_the_inbox_watcher_at_once` in `crates/edm-shell/src/shell/tests.rs`, `a_renewed_address_takes_the_waiting_rows_place_and_the_file_finishes` in `crates/edm-shell/tests/fresh_from_browser.rs`, `an_ordinary_hand_off_of_the_same_file_takes_the_waiting_row_unless_the_window_asks` in `crates/edm-shell/tests/fresh_from_browser.rs`.
- [ ] **M4.010** `crates/edm-shell/src/shell/open.rs` lines 1-75 → `blood/edm-shell/edm/shell/shell_open.blood`. Write: `for_shell`, `verbatim`, `reveal_in_folder`, `open_file`. Name already in Blood, compare: `plain`. Uses: files. Tests: `a_long_path_goes_to_the_shell_in_a_form_it_takes` in `crates/edm-shell/src/shell/tests.rs`, `a_program_that_cannot_start_says_so_and_an_empty_one_is_nothing` in `crates/edm-shell/src/shell/tests.rs`, `a_windows_path_keeps_its_backslashes` in `crates/edm-shell/src/shell/after.rs`.
- [ ] **M4.011** `crates/edm-shell/src/shell/open.rs` lines 76-118 → `blood/edm-shell/edm/shell/shell_open.blood`. Write: `open_with_command`, `open_with`. Uses: a program. Tests: `open_with_names_the_bundle_on_macos_and_runs_the_program_elsewhere` in `crates/edm-shell/src/shell/tests.rs`, `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `the_read_before_is_kept_for_the_dry_queue_watch` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`.
- [ ] **M4.012** `crates/edm-shell/src/shell/start.rs` lines 1-139 → `blood/edm-shell/edm/shell/shell_start.blood`. Write: `engine_wide`. Name already in Blood, compare: `start`. No Rust test found: write one from what the code says.
- [ ] **M4.013** `crates/edm-shell/src/shell/start.rs` lines 140-218 → `blood/edm-shell/edm/shell/shell_start.blood`. Write: `engine_config`, `new_client`, `use_cookies`. Name already in Blood, compare: `check`. Tests: `the_two_download_switches_reach_the_engine` in `crates/edm-shell/src/shell/start.rs`, `a_fourth_network_goes_to_the_engine_only_beside_a_third` in `crates/edm-shell/src/shell/start.rs`, `each_browser_is_recognised_by_what_it_actually_passes` in `crates/edm-shell/src/shell/tests.rs`.
- [ ] **M4.014** `crates/edm-shell/src/shell/start.rs` lines 219-309 → `blood/edm-shell/edm/shell/shell_start.blood`. Write: `watch_rules`, `wake`. Name already in Blood, compare: `apply`. Uses: clock. Tests: `the_doorbell_wakes_the_inbox_watcher_at_once` in `crates/edm-shell/src/shell/tests.rs`, `a_finished_row_takes_its_files_size_on_disk_read_once_a_path` in `crates/edm-shell/src/app/snapshot/tests.rs`, `ten_thousand_finished_rows_are_read_in_linear_time` in `crates/edm-shell/src/app/snapshot/tests.rs`.
- [ ] **M4.015** `crates/edm-shell/src/app.rs` lines 1-45 → `blood/edm-shell/edm/shell/app.blood`. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **M4.016** `crates/edm-shell/src/app/backend.rs` lines 1-120 → `blood/edm-shell/edm/shell/backend.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `login_item_follows_setting`, `later`, `on_runtime`, `settle_early`. Name already in Blood, compare: `new`. Tests: `a_list_is_added_and_what_is_listed_already_can_be_skipped` in `crates/edm-shell/src/app/import.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `rows_started_elsewhere_and_added_again_are_told_and_own_ones_are_not` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.017** `crates/edm-shell/src/app/backend.rs` lines 121-193 → `blood/edm-shell/edm/shell/backend.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `login_item_follows_setting`, `later`, `on_runtime`, `settle_early`. Name already in Blood, compare: `new`. Tests: `a_list_is_added_and_what_is_listed_already_can_be_skipped` in `crates/edm-shell/src/app/import.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `rows_started_elsewhere_and_added_again_are_told_and_own_ones_are_not` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.018** `crates/edm-shell/src/app/backend.rs` lines 194-227 → `blood/edm-shell/edm/shell/backend.blood`. Write: `block_on`, `snapshot`, `list_shared`. Name already in Blood, compare: `list`, `row`. Tests: `only_a_draws_own_waits_and_copies_are_counted` in `crates/edm-shell/src/app/costs.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`.
- [ ] **M4.019** `crates/edm-shell/src/app/backend.rs` lines 228-259 → `blood/edm-shell/edm/shell/backend.blood`. Write: `retrying`, `set_torrent_files`, `set_torrent_priorities`, `set_speed_limit`, `swarms`. Tests: `the_presets_hold_their_speeds_and_only_they_do` in `crates/edm-shell/src/app/commands/tests.rs`, `what_the_presentation_sees_decides_the_rest` in `crates/edm-shell/src/app/commands/tests.rs`, `the_backends_verbs_on_rows_that_cannot_take_them_say_why` in `crates/edm-shell/tests/backend.rs`.
- [ ] **M4.020** `crates/edm-shell/src/app/backend.rs` lines 260-305 → `blood/edm-shell/edm/shell/backend.blood`. Write: `login_now`, `start_outside_schedule`. Name already in Blood, compare: `add`, `pause`, `resume`. Tests: `large_queue_under_load` in `crates/edm-shell/src/app/session/under_load_tests.rs`, `a_running_download_given_a_new_address_goes_on_from_it` in `crates/edm-shell/tests/backend.rs`, `only_the_queues_own_methods_are_answered_here` in `crates/edm-shell/src/app/control_api/tests.rs`.
- [ ] **M4.021** `crates/edm-shell/src/app/backend.rs` lines 306-339 → `blood/edm-shell/edm/shell/backend.blood`. Write: `accept_page`, `accept_same`, `remove`. Name already in Blood, compare: `retry`, `cancel`. Tests: `a_running_download_given_a_new_address_is_stopped_changed_and_started_again` in `crates/edm-shell/src/app/backend/rows.rs`, `an_inbox_name_carries_the_ask_it_was_left_under` in `crates/edm-shell/src/app/going/tests.rs`, `subscribers_hear_a_downloads_life_through_the_sessions_reads` in `crates/edm-shell/src/app/session/no_window_tests.rs`.
- [ ] **M4.022** `crates/edm-shell/src/app/backend.rs` lines 340-364 → `blood/edm-shell/edm/shell/backend.blood`. Write: `finished_rows`, `clearable_rows`, `put_back`, `remove_many`, `flush`. Tests: `undo_puts_the_rows_taken_off_back_once_and_only_in_its_time` in `crates/edm-shell/src/app/backend/undo.rs`, `write` in `crates/edm-shell/src/host/tests.rs`, `the_backends_verbs_on_rows_that_cannot_take_them_say_why` in `crates/edm-shell/tests/backend.rs`.
- [ ] **M4.023** `crates/edm-shell/src/app/backend.rs` lines 365-410 → `blood/edm-shell/edm/shell/backend.blood`. Write: `shut_down`, `pause_all`, `resume_all`, `clear_finished`, `relocate`. Tests: `opening_a_file_is_never_done_over_the_port` in `crates/edm-shell/src/app/control_api/tests.rs`, `a_sign_in_cookie_and_header_reach_no_file_but_the_secrets_one` in `crates/edm-shell/tests/backend.rs`, `closing_ends_every_connector` in `crates/edm-shell/tests/connectors_close.rs`.
- [ ] **M4.024** `crates/edm-shell/src/app/backend.rs` lines 411-431 → `blood/edm-shell/edm/shell/backend.blood`. Write: `set_own_limit`, `set_checksum`, `remove_later`. Tests: `an_exported_list_brings_back_queue_note_name_and_digest` in `crates/edm-shell/src/app/backend/rows.rs`.
- [ ] **M4.025** `crates/edm-shell/src/app/backend/rows.rs` lines 1-118 → `blood/edm-shell/edm/shell/backend_rows.blood`. Write: `add_with`, `add_each`, `forget_recent`, `forget_finished`, `set_keep_no_record`. Uses: clock. Tests: `an_exported_list_brings_back_queue_note_name_and_digest` in `crates/edm-shell/src/app/backend/rows.rs`, `a_running_download_given_a_new_address_is_stopped_changed_and_started_again` in `crates/edm-shell/src/app/backend/rows.rs`, `the_applications_verbs_act_on_the_queue_and_the_rest_are_not_its` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.026** `crates/edm-shell/src/app/backend/rows.rs` lines 119-144 → `blood/edm-shell/edm/shell/backend_rows.blood`. Write: `set_description`, `set_headers`, `set_delete_after`, `set_said`, `announce_again`. No Rust test found: write one from what the code says.
- [ ] **M4.027** `crates/edm-shell/src/app/backend/rows.rs` lines 145-206 → `blood/edm-shell/edm/shell/backend_rows.blood`. Write: `add_trackers`, `set_magnet`, `set_queue`, `set_url`, `redownload`. Uses: clock. Tests: `a_running_download_given_a_new_address_is_stopped_changed_and_started_again` in `crates/edm-shell/src/app/backend/rows.rs`, `the_backends_verbs_on_rows_that_cannot_take_them_say_why` in `crates/edm-shell/tests/backend.rs`, `a_running_download_given_a_new_address_goes_on_from_it` in `crates/edm-shell/tests/backend.rs`.
- [ ] **M4.028** `crates/edm-shell/src/app/backend/rows.rs` lines 207-246 → `blood/edm-shell/edm/shell/backend_rows.blood`. Write: `shift`, `start_queue`, `stop_queue`, `rename`, `move_to`. Tests: `a_hundred_rows_with_downloads_running_take_moves_and_pauses` in `crates/edm-shell/src/app/session/under_load_tests.rs`, `large_queue_under_load` in `crates/edm-shell/src/app/session/under_load_tests.rs`, `the_click_keys_are_ones_the_extension_knows` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M4.029** `crates/edm-shell/src/app/backend/rows.rs` lines 247-297 → `blood/edm-shell/edm/shell/backend_rows.blood`. Write: `place_unfinished`, `preview`, `connections`, `resumable`, `queues`. Tests: `a_dropped_file_is_read_for_links_only_if_it_is_text_and_only_its_start` in `crates/edm-shell/src/app/links.rs`, `a_place_is_read_from_its_word_and_one_that_is_not_there_refused` in `crates/edm-shell/src/app/places/tests.rs`, `a_finished_row_takes_its_files_size_on_disk_read_once_a_path` in `crates/edm-shell/src/app/snapshot/tests.rs`.
- [ ] **M4.030** `crates/edm-shell/src/app/backend/rows.rs` lines 298-395 → `blood/edm-shell/edm/shell/backend_rows.blood`. Write: `export`, `import`, `import_where`, `admit`. Name already in Blood, compare: `listed`. Tests: `an_exported_list_brings_back_queue_note_name_and_digest` in `crates/edm-shell/src/app/backend/rows.rs`, `a_download_is_refused_with_no_site_or_a_relative_folder` in `crates/edm-shell/src/app/backend/rows.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.031** `crates/edm-shell/src/app/backend/rows.rs` lines 396-428 → `blood/edm-shell/edm/shell/backend_rows.blood`. Write: `held_to_downloads`, `full_folder`. Name already in Blood, compare: `without_login`. Tests: `an_exported_address_carries_no_login` in `crates/edm-shell/src/app/backend/rows.rs`, `a_folder_for_one_download_is_made_full_or_refused` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M4.032** `crates/edm-shell/src/app/backend/settings.rs` lines 1-49 → `blood/edm-shell/edm/shell/backend_settings.blood`. Write: `settings`, `client`, `allowance_spent`, `held_by`, `hold_for`. Uses: network. Tests: `a_look_kept_is_in_force_at_once_and_written_after` in `crates/edm-shell/src/app/backend/settings.rs`, `a_scripts_settings_change_keeps_the_command_a_persons_sets_it` in `crates/edm-shell/src/app/backend/settings.rs`, `a_scripts_settings_change_keeps_the_folders_a_persons_sets_them` in `crates/edm-shell/src/app/backend/settings.rs`.
- [ ] **M4.033** `crates/edm-shell/src/app/backend/settings.rs` lines 50-170 → `blood/edm-shell/edm/shell/backend_settings.blood`. Write: `settings_handle`, `set_settings_from`, `set_settings`, `keep_look`, `remember_urls`. Tests: `a_look_kept_is_in_force_at_once_and_written_after` in `crates/edm-shell/src/app/backend/settings.rs`, `a_scripts_settings_change_keeps_the_command_a_persons_sets_it` in `crates/edm-shell/src/app/backend/settings.rs`, `a_scripts_settings_change_keeps_the_folders_a_persons_sets_them` in `crates/edm-shell/src/app/backend/settings.rs`.
- [ ] **M4.034** `crates/edm-shell/src/app/backend/settings.rs` lines 171-228 → `blood/edm-shell/edm/shell/backend_settings.blood`. Write: `remember_folder`, `set_ask_caught_downloads`, `problems`, `notices`. Name already in Blood, compare: `note`. Tests: `the_filter_finds_every_word_in_the_name_address_or_note` in `crates/edm-shell/src/app/places/tests.rs`, `at_the_end_of_the_window_its_program_is_run` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`, `what_cannot_be_read_or_moved_is_left_and_said_once` in `crates/edm-shell/src/app/watch.rs`.
- [ ] **M4.035** `crates/edm-shell/src/app/backend/undo.rs` lines 1-58 → `blood/edm-shell/edm/shell/backend_undo.blood`. Write: `since`, `live`, `forget`. Name already in Blood, compare: `keep`, `count`. Uses: clock. Tests: `undo_puts_the_rows_taken_off_back_once_and_only_in_its_time` in `crates/edm-shell/src/app/backend/undo.rs`, `undo_gives_its_rows_once_while_on_offer` in `crates/edm-shell/src/app/backend/undo.rs`, `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`.
- [ ] **M4.036** `crates/edm-shell/src/app/backend/undo.rs` lines 59-93 → `blood/edm-shell/edm/shell/backend_undo.blood`. Write: `is_kept`, `backdate`, `put_back`. Name already in Blood, compare: `take`. Tests: `undo_puts_the_rows_taken_off_back_once_and_only_in_its_time` in `crates/edm-shell/src/app/backend/undo.rs`, `undo_gives_its_rows_once_while_on_offer` in `crates/edm-shell/src/app/backend/undo.rs`, `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`.
- [ ] **M4.037** `crates/edm-shell/src/app/changes.rs` lines 1-88 → `blood/edm-shell/edm/shell/changes.blood`. Write: `connect`, `subscribe`, `wait`, `wake_waits`. Name already in Blood, compare: `changed`. Tests: `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`, `a_wait_ends_at_a_change_a_change_already_made_and_a_stop` in `crates/edm-shell/src/app/changes.rs`, `only_a_draws_own_waits_and_copies_are_counted` in `crates/edm-shell/src/app/costs.rs`.
- [ ] **M4.038** `crates/edm-shell/src/app/changes.rs` lines 89-104 → `blood/edm-shell/edm/shell/changes.blood`. Write: `pending`, `lock`. Name already in Blood, compare: `take`. Tests: `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`, `errands_run_in_order_off_the_thread_and_survive_a_panic` in `crates/edm-shell/src/app/errands.rs`, `the_login_item_follows_the_setting_in_force_and_a_refusal_comes_back` in `crates/edm-shell/src/app/backend/login_tests.rs`.
- [ ] **M4.039** `crates/edm-shell/src/app/commands.rs` lines 1-120 → `blood/edm-shell/edm/shell/commands.blood`. Part 1 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `id`, `asks_more`, `speed_preset`. Tests: `the_presets_hold_their_speeds_and_only_they_do` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.040** `crates/edm-shell/src/app/commands.rs` lines 121-240 → `blood/edm-shell/edm/shell/commands.blood`. Part 2 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `id`, `asks_more`, `speed_preset`. Tests: `the_presets_hold_their_speeds_and_only_they_do` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.041** `crates/edm-shell/src/app/commands.rs` lines 241-360 → `blood/edm-shell/edm/shell/commands.blood`. Part 3 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `id`, `asks_more`, `speed_preset`. Tests: `the_presets_hold_their_speeds_and_only_they_do` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.042** `crates/edm-shell/src/app/commands.rs` lines 361-363 → `blood/edm-shell/edm/shell/commands.blood`. Part 4 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `id`, `asks_more`, `speed_preset`. Tests: `the_presets_hold_their_speeds_and_only_they_do` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.043** `crates/edm-shell/src/app/commands.rs` lines 364-471 → `blood/edm-shell/edm/shell/commands.blood`. Write: `label`, `chords`. Tests: `every_command_has_its_own_name_and_label` in `crates/edm-shell/src/app/commands/tests.rs`, `no_two_commands_share_a_key` in `crates/edm-shell/src/app/commands/tests.rs`, `the_numbered_series_holds_more_than_add_url` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.044** `crates/edm-shell/src/app/commands.rs` lines 472-504 → `blood/edm-shell/edm/shell/commands.blood`. Write: `acts_on_the_list`, `from_id`, `retrying`, `gone`. Name already in Blood, compare: `plays`. Tests: `a_dropped_address_a_plist_and_files_with_no_link_line_are_read` in `crates/edm-shell/src/app/links.rs`, `the_presets_hold_their_speeds_and_only_they_do` in `crates/edm-shell/src/app/commands/tests.rs`, `what_the_presentation_sees_decides_the_rest` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.045** `crates/edm-shell/src/app/commands.rs` lines 505-609 → `blood/edm-shell/edm/shell/commands.blood`. Name already in Blood, compare: `applies`. Tests: `row_commands_follow_the_chosen_rows_states` in `crates/edm-shell/src/app/commands/tests.rs`, `what_the_presentation_sees_decides_the_rest` in `crates/edm-shell/src/app/commands/tests.rs`, `the_toolbar_keeps_a_persons_order_and_hides_what_they_hid` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.046** `crates/edm-shell/src/app/commands.rs` lines 610-708 → `blood/edm-shell/edm/shell/commands.blood`. Write: `toolbar_in`, `toolbar_shown`, `with_command`. Name already in Blood, compare: `plain`, `held`. Tests: `a_retried_row_that_fails_again_is_told_again` in `crates/edm-shell/src/app/detect.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`, `the_toolbar_keeps_a_persons_order_and_hides_what_they_hid` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.047** `crates/edm-shell/src/app/control_api.rs` lines 1-140 → `blood/edm-shell/edm/shell/control_api.blood`. Write: `queue_list`, `act_on`, `speed_limit`, `listed_addresses`. Tests: `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `the_speed_commands_ask_for_their_limit_and_keep_the_last` in `crates/edm-shell/src/app/commands/tests.rs`, `limit_speed_comes_back_at_the_limit_in_force_else_the_last_one_else_512` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.048** `crates/edm-shell/src/app/control_api.rs` lines 141-242 → `blood/edm-shell/edm/shell/control_api.blood`. Write: `add_asked`, `person_only`. Tests: `an_add_is_checked_and_a_listed_address_is_not_added_twice` in `crates/edm-shell/src/app/control_api/tests.rs`, `opening_a_file_is_never_done_over_the_port` in `crates/edm-shell/src/app/control_api/tests.rs`.
- [ ] **M4.049** `crates/edm-shell/src/app/control_api.rs` lines 243-348 → `blood/edm-shell/edm/shell/control_api.blood`. Write: `batch`, `screenshot_path`, `folder_refused_while`. Name already in Blood, compare: `answer`, `folder_refused`. Tests: `errands_run_in_order_off_the_thread_and_survive_a_panic` in `crates/edm-shell/src/app/errands.rs`, `a_new_download_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`, `every_frame_a_released_extension_sends_is_answered` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M4.050** `crates/edm-shell/src/app/control_api.rs` lines 349-391 → `blood/edm-shell/edm/shell/control_api.blood`. Write: `real`, `by_script`, `run_refused`. Name already in Blood, compare: `acted`. Uses: files, clock. Tests: `a_file_is_not_run_for_a_moment_after_a_script_acted` in `crates/edm-shell/src/app/control_api/tests.rs`, `the_warm_reading_does_nothing` in `crates/edm-shell/src/host/coverage_tests.rs`, `a_translocated_copy_or_a_disk_image_is_refused_on_macos_only` in `crates/edm-shell/src/register/tests.rs`.
- [ ] **M4.051** `crates/edm-shell/src/app/costs.rs` lines 1-118 → `blood/edm-shell/edm/shell/costs.blood`. Write: `drawing`, `waited`, `copied_settings`, `so_far`, `fs_calls`. Tests: `only_a_draws_own_waits_and_copies_are_counted` in `crates/edm-shell/src/app/costs.rs`, `the_program_at_the_end_runs_once_after_something_ran_in_the_window` in `crates/edm-shell/src/app/schedule.rs`, `closing_ends_every_connector` in `crates/edm-shell/tests/connectors_close.rs`.
- [ ] **M4.052** `crates/edm-shell/src/app/costs.rs` lines 119-178 → `blood/edm-shell/edm/shell/costs.blood`. Write: `fs_calls`, `enter`, `leave`, `so_far`. Name already in Blood, compare: `count`. Uses: C. Tests: `only_a_draws_own_waits_and_copies_are_counted` in `crates/edm-shell/src/app/costs.rs`, `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`, `rows_started_elsewhere_and_added_again_are_told_and_own_ones_are_not` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.053** `crates/edm-shell/src/app/detect.rs` lines 1-103 → `blood/edm-shell/edm/shell/detect.blood`. Write: `own`, `ready`, `before`, `before_all`. Name already in Blood, compare: `moved`. Tests: `the_first_read_seeds_and_later_ones_tell_each_change_once` in `crates/edm-shell/src/app/detect.rs`, `a_wait_ends_at_a_change_a_change_already_made_and_a_stop` in `crates/edm-shell/src/app/changes.rs`, `only_a_draws_own_waits_and_copies_are_counted` in `crates/edm-shell/src/app/costs.rs`.
- [ ] **M4.054** `crates/edm-shell/src/app/detect.rs` lines 104-166 → `blood/edm-shell/edm/shell/detect.blood`. Write: `knew`, `read`, `read_holding`, `read_changes`, `read_at`. Tests: `the_first_read_seeds_and_later_ones_tell_each_change_once` in `crates/edm-shell/src/app/detect.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.055** `crates/edm-shell/src/app/detect.rs` lines 167-284 → `blood/edm-shell/edm/shell/detect.blood`. Write: `read_every`, `busy`. Name already in Blood, compare: `tell`. Tests: `rows_started_elsewhere_and_added_again_are_told_and_own_ones_are_not` in `crates/edm-shell/src/app/detect.rs`, `a_settle_seen_while_idle_does_not_carry_into_the_next_stretch` in `crates/edm-shell/src/app/detect.rs`, `links_are_asked_about_and_what_fails_is_said` in `crates/edm-shell/src/app/lookups/tests.rs`.
- [ ] **M4.056** `crates/edm-shell/src/app/detect.rs` lines 285-383 → `blood/edm-shell/edm/shell/detect.blood`. Write: `follow`, `look_moved`, `judge`. Name already in Blood, compare: `settled`, `look`. Tests: `rows_started_elsewhere_and_added_again_are_told_and_own_ones_are_not` in `crates/edm-shell/src/app/detect.rs`, `a_settle_seen_while_idle_does_not_carry_into_the_next_stretch` in `crates/edm-shell/src/app/detect.rs`, `a_stretch_that_finishes_something_fires_once` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.057** `crates/edm-shell/src/app/errands.rs` lines 1-91 → `blood/edm-shell/edm/shell/errands.blood`. Write: `answer_later`, `poll`. Name already in Blood, compare: `run`, `tell`. Tests: `links_are_asked_about_and_what_fails_is_said` in `crates/edm-shell/src/app/lookups/tests.rs`, `a_stream_a_turned_away_page_and_a_missing_file_are_each_told_as_such` in `crates/edm-shell/src/app/lookups/tests.rs`, `an_empty_checksum_clears_and_nonsense_is_refused` in `crates/edm-shell/src/shell/tests.rs`.
- [ ] **M4.058** `crates/edm-shell/src/app/events.rs` lines 1-120 → `blood/edm-shell/edm/shell/events.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `drain`, `pending`, `subscribe`, `subscribers`, `publish`. Tests: `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `subscribers_are_independent_and_a_dropped_one_stops_collecting` in `crates/edm-shell/src/app/events/tests.rs`.
- [ ] **M4.059** `crates/edm-shell/src/app/events.rs` lines 121-174 → `blood/edm-shell/edm/shell/events.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `drain`, `pending`, `subscribe`, `subscribers`, `publish`. Tests: `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `subscribers_are_independent_and_a_dropped_one_stops_collecting` in `crates/edm-shell/src/app/events/tests.rs`.
- [ ] **M4.060** `crates/edm-shell/src/app/events.rs` lines 175-281 → `blood/edm-shell/edm/shell/events.blood`. Write: `publish_changes`. Name already in Blood, compare: `tell`. Tests: `links_are_asked_about_and_what_fails_is_said` in `crates/edm-shell/src/app/lookups/tests.rs`, `a_stream_a_turned_away_page_and_a_missing_file_are_each_told_as_such` in `crates/edm-shell/src/app/lookups/tests.rs`.
- [ ] **M4.061** `crates/edm-shell/src/app/events.rs` lines 282-326 → `blood/edm-shell/edm/shell/events.blood`. Write: `compare`, `lock`. Tests: `errands_run_in_order_off_the_thread_and_survive_a_panic` in `crates/edm-shell/src/app/errands.rs`, `the_login_item_follows_the_setting_in_force_and_a_refusal_comes_back` in `crates/edm-shell/src/app/backend/login_tests.rs`, `a_change_of_the_setting_meanwhile_is_the_one_that_stands` in `crates/edm-shell/src/app/backend/login_tests.rs`.
- [ ] **M4.062** `crates/edm-shell/src/app/files.rs` lines 1-50 → `blood/edm-shell/edm/shell/files.blood`. Write: `hash_later`, `sum_of`. No Rust test found: write one from what the code says.
- [ ] **M4.063** `crates/edm-shell/src/app/follow.rs` lines 1-104 → `blood/edm-shell/edm/shell/follow.blood`. Write: `due`, `queue_or_main`, `items`, `following`. Name already in Blood, compare: `name`. Tests: `the_folder_is_read_once_each_link_is_handed_over_once_and_files_are_moved_aside` in `crates/edm-shell/src/app/watch.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `a_followed_playlist_that_gains_a_video_adds_only_that_one_to_its_queue` in `crates/edm-shell/src/app/follow/tests.rs`.
- [ ] **M4.064** `crates/edm-shell/src/app/follow.rs` lines 105-195 → `blood/edm-shell/edm/shell/follow.blood`. Write: `followed`, `unfollowed`, `due_now`, `new_items`, `seen_saved`. Tests: `a_followed_playlist_that_gains_a_video_adds_only_that_one_to_its_queue` in `crates/edm-shell/src/app/follow/tests.rs`, `a_follow_without_a_queue_adds_to_the_main_queue` in `crates/edm-shell/src/app/follow/tests.rs`, `the_searches_due_are_given_with_their_last_run_stamped` in `crates/edm-shell/src/app/search/tests.rs`.
- [ ] **M4.065** `crates/edm-shell/src/app/follow.rs` lines 196-208 → `blood/edm-shell/edm/shell/follow.blood`. Write: `read_later`. No Rust test found: write one from what the code says.
- [ ] **M4.066** `crates/edm-shell/src/app/going.rs` lines 1-113 → `blood/edm-shell/edm/shell/going.blood`. Write: `running_of`, `shown_as`. Name already in Blood, compare: `file`, `name_of`, `running`. Tests: `a_stretch_that_finishes_something_fires_once` in `crates/edm-shell/src/app/detect.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`, `a_settle_seen_while_idle_does_not_carry_into_the_next_stretch` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.067** `crates/edm-shell/src/app/going.rs` lines 114-230 → `blood/edm-shell/edm/shell/going.blood`. Write: `recent`, `recent_may_change`, `next`, `next_with`. Tests: `a_download_that_ends_is_written_for_the_recent_list` in `crates/edm-shell/src/app/going/tests.rs`, `the_recent_are_the_stopped_then_the_latest_to_end` in `crates/edm-shell/src/app/going/tests.rs`, `the_popup_is_told_what_the_window_is_fetching` in `crates/edm-shell/src/host/tests.rs`.
- [ ] **M4.068** `crates/edm-shell/src/app/going.rs` lines 231-346 → `blood/edm-shell/edm/shell/going.blood`. Write: `publish`, `write`, `read`, `ask_window`, `asked_by`. Uses: files, clock. Tests: `the_first_read_seeds_and_later_ones_tell_what_happened` in `crates/edm-shell/src/app/events/tests.rs`, `a_row_added_and_another_removed_at_once_are_both_told` in `crates/edm-shell/src/app/events/tests.rs`, `with_nobody_listening_nothing_is_kept_and_a_late_subscriber_starts_fresh` in `crates/edm-shell/src/app/events/tests.rs`.
- [ ] **M4.069** `crates/edm-shell/src/app/going.rs` lines 347-404 → `blood/edm-shell/edm/shell/going.blood`. Write: `window_asked`, `asked_of_window`, `retrying`, `gone`. Name already in Blood, compare: `plays`. Uses: files. Tests: `a_dropped_address_a_plist_and_files_with_no_link_line_are_read` in `crates/edm-shell/src/app/links.rs`, `the_presets_hold_their_speeds_and_only_they_do` in `crates/edm-shell/src/app/commands/tests.rs`, `what_the_presentation_sees_decides_the_rest` in `crates/edm-shell/src/app/commands/tests.rs`.
- [ ] **M4.070** `crates/edm-shell/src/app/going.rs` lines 405-428 → `blood/edm-shell/edm/shell/going.blood`. Write: `command_for`. Tests: `the_popups_ask_is_the_windows_own_command_where_it_applies` in `crates/edm-shell/src/app/going/tests.rs`.
- [ ] **M4.071** `crates/edm-shell/src/app/handoff.rs` lines 1-115 → `blood/edm-shell/edm/shell/handoff.blood`. Write: `taken`, `just_taken`, `await_link`, `stop_awaiting_link`. Tests: `turned_on_unread_the_first_look_that_reads_seeds_the_watch` in `crates/edm-shell/src/app/links.rs`, `a_dropped_file_is_read_for_links_only_if_it_is_text_and_only_its_start` in `crates/edm-shell/src/app/links.rs`, `the_queue_running_dry_takes_when_done_once` in `crates/edm-shell/src/app/session.rs`.
- [ ] **M4.072** `crates/edm-shell/src/app/handoff.rs` lines 116-207 → `blood/edm-shell/edm/shell/handoff.blood`. Write: `next`. No Rust test found: write one from what the code says.
- [ ] **M4.073** `crates/edm-shell/src/app/handoff.rs` lines 208-263 → `blood/edm-shell/edm/shell/handoff.blood`. Write: `links_of`, `cancelled`. Tests: `the_host_reads_what_was_written_and_nothing_running_once_stale_or_edm_is_gone` in `crates/edm-shell/src/app/going/tests.rs`, `the_recent_are_the_stopped_then_the_latest_to_end` in `crates/edm-shell/src/app/going/tests.rs`, `a_site_is_asked_about_after_two_cancels_and_not_once_left_with_the_browser` in `crates/edm-shell/src/app/handoff/tests.rs`.
- [ ] **M4.074** `crates/edm-shell/src/app/hints.rs` lines 1-47 → `blood/edm-shell/edm/shell/hints.blood`. Write: `due`. Name already in Blood, compare: `mark`. Tests: `the_big_download_hint_is_due_once_for_a_running_download_of_five_gigabytes` in `crates/edm-shell/src/app/hints.rs`, `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`, `a_settings_file_that_cannot_be_read_is_kept_and_said` in `crates/edm-shell/src/settings/tests.rs`.
- [ ] **M4.075** `crates/edm-shell/src/app/import.rs` lines 1-93 → `blood/edm-shell/edm/shell/import.blood`. Write: `listed_addresses`, `already_listed`, `import`, `unread_lines`. Tests: `a_list_is_added_and_what_is_listed_already_can_be_skipped` in `crates/edm-shell/src/app/import.rs`, `lines_with_no_link_are_counted_and_comments_are_not` in `crates/edm-shell/src/app/import.rs`, `the_lines_of_reference_as_export_are_not_unread_lines` in `crates/edm-shell/src/app/import.rs`.
- [ ] **M4.076** `crates/edm-shell/src/app/lookups.rs` lines 1-158 → `blood/edm-shell/edm/shell/lookups.blood`. Write: `stream_name`, `referrer_of`, `probe_later`, `probe_upgrading`, `secure_form`. Tests: `a_stream_is_named_as_the_engine_names_it` in `crates/edm-shell/src/app/lookups/tests.rs`, `a_stream_is_suggested_under_the_name_it_is_saved_as` in `crates/edm-shell/src/app/lookups/tests.rs`, `a_stream_a_turned_away_page_and_a_missing_file_are_each_told_as_such` in `crates/edm-shell/src/app/lookups/tests.rs`.
- [ ] **M4.077** `crates/edm-shell/src/app/lookups.rs` lines 159-275 → `blood/edm-shell/edm/shell/lookups.blood`. Write: `probed_of`, `probe_links`. Tests: `links_are_asked_about_and_what_fails_is_said` in `crates/edm-shell/src/app/lookups/tests.rs`.
- [ ] **M4.078** `crates/edm-shell/src/app/lookups.rs` lines 276-388 → `blood/edm-shell/edm/shell/lookups.blood`. Write: `read_playlist_later`, `list_choices_later`, `connector_choices`. No Rust test found: write one from what the code says.
- [ ] **M4.079** `crates/edm-shell/src/app/names.rs` lines 1-129 → `blood/edm-shell/edm/shell/names.blood`. Write: `provisional_of`, `address_file_name`. Name already in Blood, compare: `host`, `provisional`, `name_of`. Tests: `an_address_after_a_bracket_ends_where_that_bracket_closes` in `crates/edm-shell/src/app/links.rs`, `a_when_done_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`, `a_new_download_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`.
- [ ] **M4.080** `crates/edm-shell/src/app/names.rs` lines 130-248 → `blood/edm-shell/edm/shell/names.blood`. Write: `name_seen`, `planned_folder`, `earlier_of_the_same_name`, `earlier_and_alike`. Name already in Blood, compare: `kind_of`. Tests: `rows_bound_for_one_name_each_take_the_next_free_one` in `crates/edm-shell/src/app/names/tests.rs`, `a_settled_row_keeps_its_own_name_and_has_no_planned_folder` in `crates/edm-shell/src/app/names/tests.rs`, `the_rows_alike_are_found_beside_the_counts_in_one_pass` in `crates/edm-shell/src/app/names/tests.rs`.
- [ ] **M4.081** `crates/edm-shell/src/app/names.rs` lines 249-357 → `blood/edm-shell/edm/shell/names.blood`. Write: `name_it_will_get_after`, `nth_free_in`. Uses: clock. Tests: `a_folder_asked_about_many_names_answers_as_the_disk_does` in `crates/edm-shell/src/app/names/tests.rs`, `rows_bound_for_one_name_each_take_the_next_free_one` in `crates/edm-shell/src/app/names/tests.rs`.
- [ ] **M4.082** `crates/edm-shell/src/app/names.rs` lines 358-461 → `blood/edm-shell/edm/shell/names.blood`. Write: `ask`, `due`, `category_word`, `category_folder`. Name already in Blood, compare: `of`. Uses: files, clock. Tests: `a_kinds_folder_is_its_categorys_and_another_word_a_folder_of_that_name` in `crates/edm-shell/src/app/names/tests.rs`, `a_place_is_read_from_its_word_and_one_that_is_not_there_refused` in `crates/edm-shell/src/app/places/tests.rs`.
- [ ] **M4.083** `crates/edm-shell/src/app/places.rs` lines 1-160 → `blood/edm-shell/edm/shell/places.blood`. Write: `from_word`, `haystack_named`, `custom_of`, `place_rows`, `place_at`. Tests: `each_action_is_read_back_from_its_word` in `crates/edm-shell/src/app/power.rs`, `the_kept_words_name_the_actions_and_back` in `crates/edm-shell/src/app/schedule.rs`, `placing_the_changed_rows_alone_counts_as_placing_every_row` in `crates/edm-shell/src/app/places/tests.rs`.
- [ ] **M4.084** `crates/edm-shell/src/app/places.rs` lines 161-264 → `blood/edm-shell/edm/shell/places.blood`. Write: `place_one`, `within`, `matches_filter`. Name already in Blood, compare: `placed`. Tests: `a_folder_asked_about_many_names_answers_as_the_disk_does` in `crates/edm-shell/src/app/names/tests.rs`, `a_kinds_folder_is_its_categorys_and_another_word_a_folder_of_that_name` in `crates/edm-shell/src/app/names/tests.rs`, `the_rows_alike_are_found_beside_the_counts_in_one_pass` in `crates/edm-shell/src/app/names/tests.rs`.
- [ ] **M4.085** `crates/edm-shell/src/app/places.rs` lines 265-347 → `blood/edm-shell/edm/shell/places.blood`. Write: `place_menu`, `place_menu_words`. Name already in Blood, compare: `count`, `folder_of`. Tests: `every_subscriber_is_told_and_the_mark_is_set_first` in `crates/edm-shell/src/app/changes.rs`, `rows_started_elsewhere_and_added_again_are_told_and_own_ones_are_not` in `crates/edm-shell/src/app/detect.rs`, `tries_again_are_as_many_as_allowed_in_one_window_and_start_over_at_the_next` in `crates/edm-shell/src/app/schedule.rs`.
- [ ] **M4.086** `crates/edm-shell/src/app/platform.rs` lines 1-31 → `blood/edm-shell/edm/shell/platform.blood`. Write: `set_login_item`, `notify`, `notify_file`, `notify_failure`. Name already in Blood, compare: `tick`. Tests: `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `a_new_download_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`.
- [ ] **M4.087** `crates/edm-shell/src/app/platform.rs` lines 32-48 → `blood/edm-shell/edm/shell/platform.blood`. Write: `clipboard`, `set_clipboard`, `copies_through_window`, `reveal`. Name already in Blood, compare: `open`. Tests: `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `turned_on_unread_the_first_look_that_reads_seeds_the_watch` in `crates/edm-shell/src/app/links.rs`, `the_read_before_is_kept_for_the_dry_queue_watch` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`.
- [ ] **M4.088** `crates/edm-shell/src/app/platform.rs` lines 49-73 → `blood/edm-shell/edm/shell/platform.blood`. Write: `open_later`, `reveal_later`, `trash`, `chime`, `play_file`. Uses: files. Tests: `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `a_platform_that_says_nothing_more_gets_the_traits_own_ways` in `crates/edm-shell/tests/platform.rs`, `the_read_before_is_kept_for_the_dry_queue_watch` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`.
- [ ] **M4.089** `crates/edm-shell/src/app/platform.rs` lines 74-99 → `blood/edm-shell/edm/shell/platform.blood`. Write: `alert`, `power`, `open_with`, `idle_seconds`, `can_choose_folder`. Tests: `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `an_armed_action_is_taken_back_once` in `crates/edm-shell/src/app/schedule.rs`, `the_kept_words_name_the_actions_and_back` in `crates/edm-shell/src/app/schedule.rs`.
- [ ] **M4.090** `crates/edm-shell/src/app/platform.rs` lines 100-116 → `blood/edm-shell/edm/shell/platform.blood`. Write: `can_choose_file`, `chooser_here`. Tests: `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `a_platform_that_says_nothing_more_gets_the_traits_own_ways` in `crates/edm-shell/tests/platform.rs`.
- [ ] **M4.091** `crates/edm-shell/src/app/power.rs` lines 1-85 → `blood/edm-shell/edm/shell/power.blood`. Write: `verb`, `from_word`, `possible`. Name already in Blood, compare: `word`. Tests: `each_action_is_read_back_from_its_word` in `crates/edm-shell/src/app/power.rs`, `doing_nothing_and_closing_are_always_possible_the_rest_where_the_system_can` in `crates/edm-shell/src/app/power.rs`, `the_kept_words_name_the_actions_and_back` in `crates/edm-shell/src/app/schedule.rs`.
- [ ] **M4.092** `crates/edm-shell/src/app/rules.rs` lines 1-98 → `blood/edm-shell/edm/shell/rules.blood`. Write: `go_on`, `link_expired`, `superseded`, `file_gone`, `already_listed`. Tests: `a_list_is_added_and_what_is_listed_already_can_be_skipped` in `crates/edm-shell/src/app/import.rs`, `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `a_stopped_row_resumes_a_failed_one_retries_and_a_held_one_is_asked_about` in `crates/edm-shell/src/app/rules/tests.rs`.
- [ ] **M4.093** `crates/edm-shell/src/app/rules.rs` lines 99-174 → `blood/edm-shell/edm/shell/rules.blood`. Write: `worth_keeping`, `from_word`, `replacing`, `fetched_all`. Name already in Blood, compare: `word`. Tests: `each_action_is_read_back_from_its_word` in `crates/edm-shell/src/app/power.rs`, `the_kept_words_name_the_actions_and_back` in `crates/edm-shell/src/app/schedule.rs`, `an_address_after_a_bracket_ends_where_that_bracket_closes` in `crates/edm-shell/src/app/links.rs`.
- [ ] **M4.094** `crates/edm-shell/src/app/rules.rs` lines 175-270 → `blood/edm-shell/edm/shell/rules.blood`. Write: `waits_for_its_queue`, `tally`, `same_file_as`. Tests: `the_status_bar_counts_fetching_finishing_and_waiting_rows` in `crates/edm-shell/src/app/rules/tests.rs`, `the_same_file_is_a_finished_row_or_a_file_in_the_folder` in `crates/edm-shell/src/app/rules/tests.rs`.
- [ ] **M4.095** `crates/edm-shell/src/app/schedule.rs` lines 1-115 → `blood/edm-shell/edm/shell/schedule.blood`. Write: `run_due`, `at_end`, `arm`, `disarm`. Name already in Blood, compare: `step`. Tests: `an_armed_action_is_taken_back_once` in `crates/edm-shell/src/app/schedule.rs`, `the_end_of_the_scheduled_downloads_comes_after_their_tries_again` in `crates/edm-shell/src/app/schedule.rs`, `the_program_at_the_end_runs_once_after_something_ran_in_the_window` in `crates/edm-shell/src/app/schedule.rs`.
- [ ] **M4.096** `crates/edm-shell/src/app/schedule.rs` lines 116-199 → `blood/edm-shell/edm/shell/schedule.blood`. Write: `retry_round`, `work_left`, `holds_waiting`, `looked_after`, `spent_once_put_away`. Tests: `a_closed_schedule_holds_what_waits_on_it_and_not_what_runs` in `crates/edm-shell/src/app/schedule.rs`, `tries_again_are_as_many_as_allowed_in_one_window_and_start_over_at_the_next` in `crates/edm-shell/src/app/schedule.rs`, `each_schedule_looks_after_its_own_rows` in `crates/edm-shell/src/app/schedule.rs`.
- [ ] **M4.097** `crates/edm-shell/src/app/search.rs` lines 1-95 → `blood/edm-shell/edm/shell/search.blood`. Write: `crawl_later`, `crawl_watched_later`, `check_later`, `sort_finds`. Name already in Blood, compare: `listed`. Tests: `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`, `a_list_is_added_and_what_is_listed_already_can_be_skipped` in `crates/edm-shell/src/app/import.rs`, `the_folder_is_read_once_each_link_is_handed_over_once_and_files_are_moved_aside` in `crates/edm-shell/src/app/watch.rs`.
- [ ] **M4.098** `crates/edm-shell/src/app/search.rs` lines 96-176 → `blood/edm-shell/edm/shell/search.blood`. Write: `remembered`, `due_now`, `by_site_folder`, `seen_saved`. Tests: `a_followed_playlist_that_gains_a_video_adds_only_that_one_to_its_queue` in `crates/edm-shell/src/app/follow/tests.rs`, `a_find_is_new_only_if_neither_listed_nor_seen` in `crates/edm-shell/src/app/search/tests.rs`, `what_is_seen_is_kept_once_and_capped` in `crates/edm-shell/src/app/search/tests.rs`.
- [ ] **M4.099** `crates/edm-shell/src/app/session.rs` lines 1-120 → `blood/edm-shell/edm/shell/session.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `added`, `read`, `tell_connectors`. Tests: `a_new_download_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`, `a_retried_row_that_fails_again_is_told_again` in `crates/edm-shell/src/app/detect.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.100** `crates/edm-shell/src/app/session.rs` lines 121-212 → `blood/edm-shell/edm/shell/session.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `added`, `read`, `tell_connectors`. Tests: `a_new_download_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`, `a_retried_row_that_fails_again_is_told_again` in `crates/edm-shell/src/app/detect.rs`, `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.101** `crates/edm-shell/src/app/session.rs` lines 213-296 → `blood/edm-shell/edm/shell/session.blood`. Write: `read_from`, `own`, `adding`, `before`. Name already in Blood, compare: `add`. Tests: `new_rows_are_held_while_an_adding_runs_and_judged_once_its_ids_are_known` in `crates/edm-shell/src/app/detect.rs`, `a_retried_row_that_fails_again_is_told_again` in `crates/edm-shell/src/app/detect.rs`, `a_wait_ends_at_a_change_a_change_already_made_and_a_stop` in `crates/edm-shell/src/app/changes.rs`.
- [ ] **M4.102** `crates/edm-shell/src/app/session.rs` lines 297-410 → `blood/edm-shell/edm/shell/session.blood`. Write: `ran_dry`, `limit_in_force`, `forget_limit`, `schedule_tick`. Tests: `the_application_tick_stays_cheap_on_a_large_queue` in `crates/edm-shell/src/app/session.rs`, `a_schedules_when_done_is_put_away_unused_unless_changed_since` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`, `nobody_at_the_computer_lifts_the_limit_and_coming_back_puts_it_back` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`.
- [ ] **M4.103** `crates/edm-shell/src/app/session.rs` lines 411-519 → `blood/edm-shell/edm/shell/session.blood`. Write: `when_done_fires`, `countdown_due`, `look_at_watched`, `delete_due`, `outcome`. Tests: `the_queue_running_dry_takes_when_done_once` in `crates/edm-shell/src/app/session.rs`, `a_countdown_is_carried_out_only_once_its_time_is_up` in `crates/edm-shell/src/app/session.rs`, `rows_started_elsewhere_and_added_again_are_told_and_own_ones_are_not` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.104** `crates/edm-shell/src/app/session.rs` lines 520-562 → `blood/edm-shell/edm/shell/session.blood`. Write: `partly`, `end_of_window`. Tests: `adding_marks_the_rows_as_this_presentations_and_counts_what_was_refused` in `crates/edm-shell/src/app/session/no_window_tests.rs`.
- [ ] **M4.105** `crates/edm-shell/src/app/session/this_done.rs` lines 1-75 → `blood/edm-shell/edm/shell/session_this_done.blood`. Write: `this_done_due`. Name already in Blood, compare: `english`. Tests: `a_downloads_own_choice_is_due_once_when_it_finishes` in `crates/edm-shell/src/app/session/this_done.rs`, `each_series_error_says_its_sentence` in `crates/edm-shell/src/lists/more_tests.rs`.
- [ ] **M4.106** `crates/edm-shell/src/app/session/when_done.rs` lines 1-56 → `blood/edm-shell/edm/shell/session_when_done.blood`. Write: `when_done_asked`, `new_download_asked`, `carry_out`. Uses: files. Tests: `a_when_done_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`, `a_new_download_another_edm_asked_for_is_taken_once` in `crates/edm-shell/src/app/session.rs`.
- [ ] **M4.107** `crates/edm-shell/src/app/snapshot.rs` lines 1-136 → `blood/edm-shell/edm/shell/snapshot.blood`. Write: `between`. Name already in Blood, compare: `at`, `apply`. Tests: `a_stretch_that_finishes_something_fires_once` in `crates/edm-shell/src/app/detect.rs`, `a_dropped_address_a_plist_and_files_with_no_link_line_are_read` in `crates/edm-shell/src/app/links.rs`, `what_a_read_changed_is_found_by_pointer` in `crates/edm-shell/src/app/snapshot/tests.rs`.
- [ ] **M4.108** `crates/edm-shell/src/app/snapshot.rs` lines 137-235 → `blood/edm-shell/edm/shell/snapshot.blood`. Write: `apply_at`, `give`. Name already in Blood, compare: `clear`. Uses: files. Tests: `the_popups_ask_is_the_windows_own_command_where_it_applies` in `crates/edm-shell/src/app/going/tests.rs`, `an_inbox_name_carries_the_ask_it_was_left_under` in `crates/edm-shell/src/app/going/tests.rs`, `a_finished_row_takes_its_files_size_on_disk_read_once_a_path` in `crates/edm-shell/src/app/snapshot/tests.rs`.
- [ ] **M4.109** `crates/edm-shell/src/app/watch.rs` lines 1-147 → `blood/edm-shell/edm/shell/watch.blood`. Write: `watched_kind`, `still_being_written`, `move_aside`. Name already in Blood, compare: `look`. Uses: files, clock. Tests: `the_folder_is_read_once_each_link_is_handed_over_once_and_files_are_moved_aside` in `crates/edm-shell/src/app/watch.rs`, `what_cannot_be_read_or_moved_is_left_and_said_once` in `crates/edm-shell/src/app/watch.rs`, `a_settle_seen_while_idle_does_not_carry_into_the_next_stretch` in `crates/edm-shell/src/app/detect.rs`.
- [ ] **M4.110** `crates/edm-shell/src/error.rs` lines 1-66 → `blood/edm-shell/edm/shell/error.blood`. Write: `as_str`, `into_string`, `as_ref`. Name already in Blood, compare: `new`. Tests: `it_says_exactly_its_sentence_and_compares_as_text` in `crates/edm-shell/src/error.rs`, `a_page_asking_whether_edm_listens_is_answered` in `crates/edm-shell/src/clicknload.rs`, `the_weekly_check_is_stamped_when_due_and_wanted` in `crates/edm-shell/src/app/update/tests.rs`.
- [ ] **M4.111** `crates/edm-shell/src/lib.rs` lines 1-42 → `blood/edm-shell/edm/shell/shell.blood`. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **M4.112** `crates/edm-shell/src/platform/access/owner_only.rs` lines 1-143 → `blood/edm-shell/edm/shell/access_owner_only.blood`. Write: `taken`, `account`, `protected`, `make`. Name already in Blood, compare: `wide`. Uses: C. Tests: `the_lock_is_held_for_as_long_as_the_handle_lives` in `crates/edm-shell/src/instance/tests.rs`, `a_row_awaiting_a_fresh_link_takes_the_next_download_until_it_gives_up` in `crates/edm-shell/src/app/handoff/tests.rs`, `turned_on_unread_the_first_look_that_reads_seeds_the_watch` in `crates/edm-shell/src/app/links.rs`.
- [ ] **M4.113** `crates/edm-shell/src/platform/access/owner_only.rs` lines 144-254 → `blood/edm-shell/edm/shell/access_owner_only.blood`. Write: `access_of`, `open_to`. Name already in Blood, compare: `set`. Uses: C. Tests: `dms_home_is_this_accounts_alone_on_windows_too` in `crates/edm-shell/src/instance/tests.rs`.
- [ ] **M4.114** `crates/edm-shell/src/platform/opener.rs` lines 1-36 → `blood/edm-shell/edm/shell/opener.blood`. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **M4.115** `crates/edm-shell/src/platform/opener/macos.rs` lines 1-29 → `blood/edm-shell/edm/shell/opener_macos.blood`. Write: `reveal`, `short_form`. Name already in Blood, compare: `open`, `run`. Uses: a program. Tests: `a_chooser_is_the_portal_or_zenity_on_the_path` in `crates/edm-shell/src/app/backend.rs`, `the_read_before_is_kept_for_the_dry_queue_watch` in `crates/edm-shell/src/app/session/schedule_tick_tests.rs`.
- [ ] **M4.116** `crates/edm-shell/src/platform/programs.rs` lines 1-70 → `blood/edm-shell/edm/shell/programs.blood`. Write: `process_name`, `open_app`, `open_app_through`, `reg_exe`. Uses: a program. Tests: `the_window_opened_through_the_system_says_when_it_could_not_be` in `crates/edm-shell/src/host/coverage_tests.rs`.

#### Steps of M5. The Mac

- [ ] **M5.001** The package `blood/edm-shell`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **M5.002** `crates/edm-desktop-base/src/platform.rs` lines 1-55 → `blood/edm-shell/edm/shell/platform.blood`. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **M5.003** `crates/edm-desktop-base/src/platform/accent.rs` lines 1-110 → `blood/edm-shell/edm/shell/accent.blood`. Write: `from_one`, `hsl`, `rgb`. Tests: `one_accent_makes_lighter_and_darker_shades` in `crates/edm-desktop-base/src/platform/accent.rs`.
- [ ] **M5.004** `crates/edm-desktop-base/src/platform/autostart.rs` lines 1-88 → `blood/edm-shell/edm/shell/autostart.blood`. Write: `entry_path`, `program`, `entry`, `icon_in`, `data_dirs`. Uses: files. Tests: `a_program_that_is_not_there_is_no_answer` in `crates/edm-desktop-base/src/platform/system_theme.rs`, `unregister_removes_only_this_copys_entry_or_a_dead_one` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `the_program_an_entry_starts_is_read_back_as_it_was_written` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.005** `crates/edm-desktop-base/src/platform/autostart.rs` lines 89-197 → `blood/edm-shell/edm/shell/autostart.blood`. Write: `exec_arg`, `may_claim`, `refused_at_login`, `takes_over`. Name already in Blood, compare: `set`. Tests: `a_launch_agent_or_run_value_with_nothing_in_it_names_no_program` in `crates/edm-desktop-base/tests/autostart.rs`, `reserved_characters_are_escaped_twice_and_percent_doubled` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `another_copy_is_taken_over_only_when_it_is_gone` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.006** `crates/edm-desktop-base/src/platform/autostart.rs` lines 198-292 → `blood/edm-shell/edm/shell/autostart.blood`. Write: `removes`, `same_program`, `set_at`, `remove_at`. Uses: files. Tests: `an_entry_that_cannot_be_written_or_removed_says_where` in `crates/edm-desktop-base/tests/autostart.rs`, `unregister_removes_an_entry_it_cannot_read_the_program_of` in `crates/edm-desktop-base/tests/autostart.rs`, `an_entry_for_a_program_that_is_gone_is_rewritten_when_this_copy_may_claim_it` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.007** `crates/edm-desktop-base/src/platform/autostart.rs` lines 293-387 → `blood/edm-shell/edm/shell/autostart.blood`. Write: `entry_program`, `plist_program`, `run_value_program`, `utf16_value`, `turned_off_in_task_manager`. Tests: `the_other_systems_login_items_are_read_for_the_program_they_start` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `a_registry_string_is_decoded_from_utf16_whatever_the_user_is_called` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `a_launch_agent_or_run_value_with_nothing_in_it_names_no_program` in `crates/edm-desktop-base/tests/autostart.rs`.
- [ ] **M5.008** **Needs Q9.** `crates/edm-desktop-base/src/platform/autostart.rs` lines 388-460 → `blood/edm-shell/edm/shell/autostart.blood`. Write: `at_launch`, `read`, `string`, `machine_string`. Name already in Blood, compare: `wide`. Uses: C. Tests: `the_other_systems_login_items_are_read_for_the_program_they_start` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `any_address_is_shown_without_its_password` in `crates/edm-desktop-base/tests/fuzz.rs`, `a_login_item_turned_off_in_task_manager_is_left_off` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.009** `crates/edm-desktop-base/src/platform/autostart.rs` lines 461-469 → `blood/edm-shell/edm/shell/autostart.blood`. Write: `binary`. Tests: `the_entry_names_the_icon_the_package_installed` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.010** `crates/edm-desktop-base/src/platform/awake.rs` lines 1-127 → `blood/edm-shell/edm/shell/awake.blood`. Write: `watch`, `retire_phone_watch`, `watch_phone`, `watch_queue`. Name already in Blood, compare: `step`. Tests: `the_system_is_told_only_when_the_answer_changes` in `crates/edm-desktop-base/src/platform/awake.rs`, `with_the_setting_off_nothing_is_covered_or_hidden` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `opened_with_the_lock_on_it_is_covered_and_the_phone_asked_once` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`.
- [ ] **M5.011** **Needs Q9.** `crates/edm-desktop-base/src/platform/awake.rs` lines 128-204 → `blood/edm-shell/edm/shell/awake.blood`. Write: `watch_queue`, `watch`. Name already in Blood, compare: `of`. Uses: C. Tests: `the_session_ending_waits_for_edm_to_end_and_a_session_kept_ends_nothing` in `crates/edm-desktop-base/src/platform/signals/session_end.rs`, `a_refusal_is_told_whenever_it_comes_without_holding_the_caller` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `a_channel_and_a_music_playlist_open_the_playlist_dialog` in `crates/edm-desktop-base/src/view/add_url/tests.rs`.
- [ ] **M5.012** **Needs Q9.** `crates/edm-desktop-base/src/platform/awake.rs` lines 205-244 → `blood/edm-shell/edm/shell/awake.blood`. Write: `hold`. Uses: C. Tests: `what_is_said_while_quiet_is_held_and_comes_out_in_order` in `crates/edm-desktop-base/src/platform/quiet.rs`, `not_more_than_a_dozen_are_held` in `crates/edm-desktop-base/src/platform/quiet.rs`, `the_system_is_asked_now_and_then_and_only_while_something_is_held` in `crates/edm-desktop-base/src/platform/quiet.rs`.
- [ ] **M5.013** **Needs Q9.** `crates/edm-desktop-base/src/platform/console.rs` lines 1-25 → `blood/edm-shell/edm/shell/console.blood`. Write: `attach`. Uses: C. No Rust test found: write one from what the code says.
- [ ] **M5.014** **Needs Q9.** `crates/edm-desktop-base/src/platform/contrast.rs` lines 1-146 → `blood/edm-shell/edm/shell/contrast.blood`. Write: `is_dark`, `ratio`, `from_colorref`, `ask`. Name already in Blood, compare: `luminance`. Uses: C. Tests: `windows_is_asked_for_high_contrast` in `crates/edm-desktop-base/src/platform/contrast.rs`, `the_two_built_in_palettes_hold_their_own_pairs_apart` in `crates/edm-desktop-base/src/platform/contrast.rs`, `a_colorref_is_blue_green_red` in `crates/edm-desktop-base/src/platform/contrast.rs`.
- [ ] **M5.015** `crates/edm-desktop-base/src/platform/contrast.rs` lines 147-188 → `blood/edm-shell/edm/shell/contrast.blood`. Write: `ask`, `system`, `current`. Uses: clock. Tests: `windows_is_asked_for_high_contrast` in `crates/edm-desktop-base/src/platform/contrast.rs`, `off_windows_there_is_no_high_contrast_unless_a_debug_build_is_asked_to_show_it` in `crates/edm-desktop-base/src/platform/contrast.rs`, `ask_asks_once_a_metered_period_and_waits_with_no_window` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.016** `crates/edm-desktop-base/src/platform/desktop.rs` lines 1-78 → `blood/edm-shell/edm/shell/desktop.blood`. Write: `clipboard`, `set_clipboard`, `copies_through_window`. Name already in Blood, compare: `say`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`.
- [ ] **M5.017** `crates/edm-desktop-base/src/platform/desktop.rs` lines 79-175 → `blood/edm-shell/edm/shell/desktop.blood`. Write: `set_login_item`, `trash`, `notify`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `toasts_give_their_handles_back` in `crates/edm-desktop-base/tests/handles.rs`.
- [ ] **M5.018** `crates/edm-desktop-base/src/platform/desktop.rs` lines 176-225 → `blood/edm-shell/edm/shell/desktop.blood`. Write: `notify_file`, `notify_failure`, `chime`, `alert`. Name already in Blood, compare: `tick`. Tests: `the_idle_time_is_read_where_the_system_tells_it` in `crates/edm-desktop-base/src/platform/idle/tests.rs`, `a_reading_that_came_back_is_handed_to_the_driver_once_in_the_order_read` in `crates/edm-desktop-base/src/run/session/follows/tests.rs`, `check_now_reads_in_the_background_and_a_later_tick_brings_what_it_read` in `crates/edm-desktop-base/src/run/session/follows/tests.rs`.
- [ ] **M5.019** `crates/edm-desktop-base/src/platform/desktop.rs` lines 226-247 → `blood/edm-shell/edm/shell/desktop.blood`. Write: `play_file`, `idle_seconds`, `clipboard`, `set_clipboard`, `copies_through_window`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_sound_file_is_handed_to_the_players_program_only_when_it_is_one_an_ear_can_expect` in `crates/edm-desktop-base/src/platform/power/tests.rs`.
- [ ] **M5.020** `crates/edm-desktop-base/src/platform/desktop.rs` lines 248-284 → `blood/edm-shell/edm/shell/desktop.blood`. Write: `reveal`, `open_later`, `reveal_later`, `power`. Name already in Blood, compare: `open`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_program_counts_only_where_it_is_installed` in `crates/edm-desktop-base/src/platform/power/tests.rs`.
- [ ] **M5.021** `crates/edm-desktop-base/src/platform/desktop.rs` lines 285-304 → `blood/edm-shell/edm/shell/desktop.blood`. Write: `open_with`, `can_choose_folder`. No Rust test found: write one from what the code says.
- [ ] **M5.022** **Needs Q9.** `crates/edm-desktop-base/src/platform/drops.rs` lines 1-149 → `blood/edm-shell/edm/shell/drops.blood`. Write: `on_arrival`, `arrived`, `query_interface`. Name already in Blood, compare: `take`. Uses: C. Tests: `an_entry_for_a_program_that_is_gone_is_rewritten_when_this_copy_may_claim_it` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `a_phone_that_cannot_be_asked_does_not_lock_the_person_out` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `columns_sort_by_what_they_show` in `crates/edm-desktop-base/src/view/columns/tests.rs`.
- [ ] **M5.023** **Needs Q9.** `crates/edm-desktop-base/src/platform/drops.rs` lines 150-184 → `blood/edm-shell/edm/shell/drops.blood`. Write: `add_ref`, `format`, `url_format`, `vtbl`. Name already in Blood, compare: `release`. Uses: C. Tests: `what_is_said_while_quiet_is_held_and_comes_out_in_order` in `crates/edm-desktop-base/src/platform/quiet.rs`, `not_more_than_a_dozen_are_held` in `crates/edm-desktop-base/src/platform/quiet.rs`, `what_about_says_for_each_answer_of_the_check` in `crates/edm-desktop-base/tests/update_words.rs`.
- [ ] **M5.024** **Needs Q9.** `crates/edm-desktop-base/src/platform/drops.rs` lines 185-286 → `blood/edm-shell/edm/shell/drops.blood`. Write: `offers`, `text`, `files`, `read`. Uses: C. Tests: `a_batch_reaches_the_view_but_not_a_step` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `a_row_carrying_a_login_and_a_token_gives_away_neither` in `crates/edm-desktop-base/src/view/details/tests.rs`, `a_report_gives_away_no_address_secret_or_file` in `crates/edm-desktop-base/src/view/details/tests.rs`.
- [ ] **M5.025** **Needs Q9.** `crates/edm-desktop-base/src/platform/drops.rs` lines 287-400 → `blood/edm-shell/edm/shell/drops.blood`. Write: `drag_enter`, `drag_over`, `drag_leave`, `install`, `install_titled`. Uses: C. No Rust test found: write one from what the code says.
- [ ] **M5.026** **Needs Q9.** `crates/edm-desktop-base/src/platform/drops.rs` lines 401-503 → `blood/edm-shell/edm/shell/drops.blood`. Write: `drop_for_test`, `query`, `get`, `dropped`, `a_link_dragged_from_a_browser_is_taken_and_words_are_not`. Uses: C. Tests: `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`, `a_finished_or_running_row_has_no_reason_line` in `crates/edm-desktop-base/src/view/details/tests.rs`, `the_pages_title_goes_with_what_download_details_adds` in `crates/edm-desktop-base/src/view/file_info.rs`.
- [ ] **M5.027** `crates/edm-desktop-base/src/platform/frame.rs` lines 1-79 → `blood/edm-shell/edm/shell/frame.blood`. Write: `read`, `written`. Name already in Blood, compare: `kept`, `keep`. Uses: files. Tests: `a_frame_kept_reads_back_as_it_was` in `crates/edm-desktop-base/src/platform/frame.rs`, `what_is_said_while_quiet_is_held_and_comes_out_in_order` in `crates/edm-desktop-base/src/platform/quiet.rs`, `not_more_than_a_dozen_are_held` in `crates/edm-desktop-base/src/platform/quiet.rs`.
- [ ] **M5.028** **Needs Q9.** `crates/edm-desktop-base/src/platform/idle.rs` lines 1-94 → `blood/edm-shell/edm/shell/idle.blood`. Write: `seconds_idle`, `of_millis`, `of_seconds`, `ticks_between`. Uses: C. Tests: `the_idle_time_is_read_where_the_system_tells_it` in `crates/edm-desktop-base/src/platform/idle/tests.rs`.
- [ ] **M5.029** **Needs Q9.** `crates/edm-desktop-base/src/platform/idle.rs` lines 95-145 → `blood/edm-shell/edm/shell/idle.blood`. Write: `CGEventSourceSecondsSinceLastEventType`, `seconds_idle`, `ask`. Uses: clock, C. Tests: `the_idle_time_is_read_where_the_system_tells_it` in `crates/edm-desktop-base/src/platform/idle/tests.rs`.
- [ ] **M5.030** **Needs Q9.** `crates/edm-desktop-base/src/platform/jumplist.rs` lines 1-121 → `blood/edm-shell/edm/shell/jumplist.blood`. Write: `publish`, `build`, `entry`. Uses: C. Tests: `windows_takes_the_jump_list` in `crates/edm-desktop-base/src/platform/jumplist.rs`, `the_macs_region_is_the_one_its_settings_name` in `crates/edm-desktop-base/src/platform/region.rs`, `an_entry_for_a_program_that_is_gone_is_rewritten_when_this_copy_may_claim_it` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.031** `crates/edm-desktop-base/src/platform/login.rs` lines 1-132 → `blood/edm-shell/edm/shell/login.blood`. Write: `login_launcher`, `remove_login_item`, `unregister_the_rest`. No Rust test found: write one from what the code says.
- [ ] **M5.032** `crates/edm-desktop-base/src/platform/login/macos.rs` lines 1-22 → `blood/edm-shell/edm/shell/login_macos.blood`. Write: `login_item_program`, `login_item_turned_off_outside`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **M5.033** `crates/edm-desktop-base/src/platform/metered.rs` lines 1-94 → `blood/edm-shell/edm/shell/metered.blood`. Write: `read`, `phone`, `stand_in`. Uses: files. Tests: `a_tool_that_answers_is_read_and_a_missing_one_is_none` in `crates/edm-desktop-base/src/platform/motion.rs`, `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `a_low_battery_holds_and_an_unknown_state_goes_on` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.034** `crates/edm-desktop-base/src/platform/metered.rs` lines 95-141 → `blood/edm-shell/edm/shell/metered.blood`. Write: `stand_in_of`, `metered_now`. Tests: `a_stand_in_file_is_read_as_the_state` in `crates/edm-desktop-base/src/platform/metered/tests.rs`.
- [ ] **M5.035** `crates/edm-desktop-base/src/platform/metered.rs` lines 142-176 → `blood/edm-shell/edm/shell/metered.blood`. Write: `battery_now`. No Rust test found: write one from what the code says.
- [ ] **M5.036** `crates/edm-desktop-base/src/platform/metered.rs` lines 177-216 → `blood/edm-shell/edm/shell/metered.blood`. Write: `hold_of`, `watched`. Tests: `an_unknown_holds_nothing` in `crates/edm-desktop-base/src/platform/metered/phone/tests.rs`, `mobile_data_is_the_metered_hold` in `crates/edm-desktop-base/src/platform/metered/phone/tests.rs`, `a_low_battery_is_the_battery_hold` in `crates/edm-desktop-base/src/platform/metered/phone/tests.rs`.
- [ ] **M5.037** `crates/edm-desktop-base/src/platform/metered/on_macos.rs` lines 1-35 → `blood/edm-shell/edm/shell/metered_on_macos.blood`. Write: `IOPSCopyPowerSourcesInfo`, `IOPSCopyPowerSourcesList`, `IOPSGetPowerSourceDescription`, `CFRelease`, `CFArrayGetCount`. No Rust test found: write one from what the code says.
- [ ] **M5.038** `crates/edm-desktop-base/src/platform/metered/on_macos.rs` lines 36-50 → `blood/edm-shell/edm/shell/metered_on_macos.blood`. Write: `CFArrayGetValueAtIndex`, `CFDictionaryGetValue`, `CFStringCreateWithCString`, `CFEqual`, `CFNumberGetValue`. No Rust test found: write one from what the code says.
- [ ] **M5.039** **Needs Q9.** `crates/edm-desktop-base/src/platform/metered/on_macos.rs` lines 60-138 → `blood/edm-shell/edm/shell/metered_on_macos.blood`. Write: `cf_string`, `battery`. Name already in Blood, compare: `number`. Uses: C. Tests: `the_kernels_power_supplies_are_read` in `crates/edm-desktop-base/src/platform/metered/on_linux.rs`, `a_metered_connection_holds_as_options_says` in `crates/edm-desktop-base/src/platform/metered/tests.rs`, `a_low_battery_holds_below_the_level_alone` in `crates/edm-desktop-base/src/platform/metered/tests.rs`.
- [ ] **M5.040** `crates/edm-desktop-base/src/platform/metered/phone.rs` lines 1-79 → `blood/edm-shell/edm/shell/metered_phone.blood`. Write: `reading_of`, `rules`, `hold_of`, `watched`, `metered_now`. Tests: `a_metered_connection_holds_as_options_says` in `crates/edm-desktop-base/src/platform/metered/tests.rs`, `a_low_battery_holds_below_the_level_alone` in `crates/edm-desktop-base/src/platform/metered/tests.rs`, `an_unknown_state_goes_on` in `crates/edm-desktop-base/src/platform/metered/tests.rs`.
- [ ] **M5.041** `crates/edm-desktop-base/src/platform/metered/phone.rs` lines 80-88 → `blood/edm-shell/edm/shell/metered_phone.blood`. Write: `battery_now`. No Rust test found: write one from what the code says.
- [ ] **M5.042** `crates/edm-desktop-base/src/platform/mica.rs` lines 1-48 → `blood/edm-shell/edm/shell/mica.blood`. Write: `possible`, `use_it`, `in_force`. Tests: `mica_is_in_force_only_where_wanted_and_possible` in `crates/edm-desktop-base/src/platform/mica.rs`.
- [ ] **M5.043** **Needs Q9.** `crates/edm-desktop-base/src/platform/motion.rs` lines 1-102 → `blood/edm-shell/edm/shell/motion.blood`. Write: `reduced`, `ask`, `output_within`, `gnome_says_off`. Uses: clock, a program, C. Tests: `a_tool_that_answers_is_read_and_a_missing_one_is_none` in `crates/edm-desktop-base/src/platform/motion.rs`, `each_desktops_reply_is_read` in `crates/edm-desktop-base/src/platform/motion.rs`, `a_slow_tool_is_given_up_on_at_the_limit` in `crates/edm-desktop-base/src/platform/motion.rs`.
- [ ] **M5.044** `crates/edm-desktop-base/src/platform/motion.rs` lines 103-133 → `blood/edm-shell/edm/shell/motion.blood`. Write: `kde_says_off`, `ask`. Tests: `each_desktops_reply_is_read` in `crates/edm-desktop-base/src/platform/motion.rs`.
- [ ] **M5.045** `crates/edm-desktop-base/src/platform/notify.rs` lines 1-110 → `blood/edm-shell/edm/shell/notify.blood`. Write: `buttons`. Name already in Blood, compare: `claim`, `say`. No Rust test found: write one from what the code says.
- [ ] **M5.046** `crates/edm-desktop-base/src/platform/notify.rs` lines 111-135 → `blood/edm-shell/edm/shell/notify.blood`. Write: `say_failed`. No Rust test found: write one from what the code says.
- [ ] **M5.047** **Needs Q9.** `crates/edm-desktop-base/src/platform/opened.rs` lines 1-94 → `blood/edm-shell/edm/shell/opened.blood`. Write: `code`, `will_finish_launching`, `get_url`, `open_documents`, `text_of`. Uses: C. Tests: `only_a_busy_computer_is_quiet` in `crates/edm-desktop-base/src/platform/quiet.rs`, `the_other_systems_login_items_are_read_for_the_program_they_start` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `the_window_and_headless_are_left_to_main` in `crates/edm-desktop-base/src/run/modes/tests.rs`.
- [ ] **M5.048** **Needs Q9.** `crates/edm-desktop-base/src/platform/opened.rs` lines 95-206 → `blood/edm-shell/edm/shell/opened.blood`. Write: `files_of`, `hand`, `handle_events`, `listen`. Name already in Blood, compare: `link_of`. Uses: C. Tests: `nothing_is_answered_before_the_token` in `crates/edm-desktop-base/src/run/control/tests.rs`, `idle_connections_without_the_token_do_not_keep_the_owner_out` in `crates/edm-desktop-base/src/run/control/tests.rs`, `a_connection_that_does_not_authenticate_in_time_is_closed` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.049** `crates/edm-desktop-base/src/platform/permissions.rs` lines 1-24 → `blood/edm-shell/edm/shell/permissions.blood`. Write: `owner_only`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **M5.050** `crates/edm-desktop-base/src/platform/phone.rs` lines 1-61 → `blood/edm-shell/edm/shell/phone.blood`. Write: `notify`, `reveal`, `wrote`, `felt`. Name already in Blood, compare: `open`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `toasts_give_their_handles_back` in `crates/edm-desktop-base/tests/handles.rs`, `a_download_of_unknown_length_says_what_has_arrived_and_how_fast` in `crates/edm-desktop-base/src/view/rows/tests.rs`.
- [ ] **M5.051** `crates/edm-desktop-base/src/platform/phone.rs` lines 62-89 → `blood/edm-shell/edm/shell/phone.blood`. Write: `in_front`, `secure`, `ask_unlock`, `reduced_motion`, `clipboard`. Tests: `a_tool_that_answers_is_read_and_a_missing_one_is_none` in `crates/edm-desktop-base/src/platform/motion.rs`, `opened_with_the_lock_on_it_is_covered_and_the_phone_asked_once` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `turned_on_in_use_it_stays_open_and_turned_off_it_opens` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`.
- [ ] **M5.052** `crates/edm-desktop-base/src/platform/phone.rs` lines 90-120 → `blood/edm-shell/edm/shell/phone.blood`. Write: `clipboard_readable`, `set_clipboard`, `keep_awake`, `busy`, `next_start`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_busy_phone_says_it_in_dms_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `only_downloading_waiting_or_sharing_keeps_a_windowless_phone_going` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.053** `crates/edm-desktop-base/src/platform/phone.rs` lines 121-161 → `blood/edm-shell/edm/shell/phone.blood`. Write: `open_with`, `share`, `share_many`, `trash`, `publish`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `only_a_web_address_is_opened_as_the_page_a_row_came_from` in `crates/edm-desktop-base/src/view/row_edits.rs`, `the_icon_is_found_in_the_homes_data_folder_or_the_systems_pixmaps` in `crates/edm-desktop-base/tests/autostart.rs`.
- [ ] **M5.054** `crates/edm-desktop-base/src/platform/phone.rs` lines 162-201 → `blood/edm-shell/edm/shell/phone.blood`. Write: `download_folders`, `save_folder`, `network`, `screen_on`, `idle_of_screen`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `screen_on` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `androids_answers_are_read` in `crates/edm-desktop-base/src/platform/phone/network.rs`.
- [ ] **M5.055** `crates/edm-desktop-base/src/platform/phone.rs` lines 202-320 → `blood/edm-shell/edm/shell/phone.blood`. Write: `idle_seconds`, `set_phone`, `publish`. Name already in Blood, compare: `of`, `words`. Tests: `what_keeps_a_phone_busy` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `downloads_add_validates_folder_inside_download_dir` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`.
- [ ] **M5.056** `crates/edm-desktop-base/src/platform/phone.rs` lines 321-350 → `blood/edm-shell/edm/shell/phone.blood`. Write: `phone`, `notify`, `open_with`, `share`. Name already in Blood, compare: `open`. Tests: `a_tool_that_answers_is_read_and_a_missing_one_is_none` in `crates/edm-desktop-base/src/platform/motion.rs`, `out_of_sight_for_a_while_locks_again_and_a_moment_does_not` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `toasts_give_their_handles_back` in `crates/edm-desktop-base/tests/handles.rs`.
- [ ] **M5.057** `crates/edm-desktop-base/src/platform/phone.rs` lines 351-384 → `blood/edm-shell/edm/shell/phone.blood`. Write: `share_many`, `felt`, `in_front`, `secure`, `ask_unlock`. Tests: `opened_with_the_lock_on_it_is_covered_and_the_phone_asked_once` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `turned_on_in_use_it_stays_open_and_turned_off_it_opens` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`.
- [ ] **M5.058** `crates/edm-desktop-base/src/platform/phone.rs` lines 385-413 → `blood/edm-shell/edm/shell/phone.blood`. Write: `is_phone`, `wrote`, `reveal`, `clipboard`, `clipboard_readable`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_download_of_unknown_length_says_what_has_arrived_and_how_fast` in `crates/edm-desktop-base/src/view/rows/tests.rs`.
- [ ] **M5.059** `crates/edm-desktop-base/src/platform/phone.rs` lines 414-446 → `blood/edm-shell/edm/shell/phone.blood`. Write: `set_clipboard`, `keep_awake`, `busy`, `next_start`, `trash`. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_busy_phone_says_it_in_dms_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `only_downloading_waiting_or_sharing_keeps_a_windowless_phone_going` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.060** `crates/edm-desktop-base/src/platform/phone.rs` lines 447-485 → `blood/edm-shell/edm/shell/phone.blood`. Write: `download_folders`, `save_place`, `save_place_in`, `shared`, `shared_file`. Uses: files. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_saved_file_takes_a_free_name` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.061** `crates/edm-desktop-base/src/platform/phone/lock.rs` lines 1-137 → `blood/edm-shell/edm/shell/phone_lock.blood`. Write: `locked`, `unavailable`. Name already in Blood, compare: `new`, `step`, `answer`. Tests: `androids_answers_are_read` in `crates/edm-desktop-base/src/platform/phone/network.rs`, `a_phone_that_cannot_be_asked_does_not_lock_the_person_out` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `the_phones_yes_uncovers_the_list` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`.
- [ ] **M5.062** `crates/edm-desktop-base/src/platform/phone/lock.rs` lines 138-164 → `blood/edm-shell/edm/shell/phone_lock.blood`. Write: `answered`, `take_answer`. Name already in Blood, compare: `retry`. Tests: `the_phones_answer_is_taken_once` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `what_a_row_says_of_retries_stalls_sign_ins_and_a_file_due_to_go` in `crates/edm-desktop-base/tests/rows_said.rs`, `a_no_keeps_the_cover_and_is_not_asked_again_until_the_person_asks` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`.
- [ ] **M5.063** `crates/edm-desktop-base/src/platform/phone/network.rs` lines 1-102 → `blood/edm-shell/edm/shell/phone_network.blood`. Write: `of_android`, `network`. Tests: `androids_answers_are_read` in `crates/edm-desktop-base/src/platform/phone/network.rs`, `what_android_leaves_out_is_unknown` in `crates/edm-desktop-base/src/platform/phone/network.rs`, `every_sign_of_a_failure_is_found` in `crates/edm-desktop-base/src/view/format/tests.rs`.
- [ ] **M5.064** `crates/edm-desktop-base/src/platform/power.rs` lines 1-107 → `blood/edm-shell/edm/shell/power.blood`. Write: `available`, `installed`, `look_for`. Name already in Blood, compare: `way`, `run`. Uses: a program. Tests: `an_entry_for_a_program_that_is_gone_is_rewritten_when_this_copy_may_claim_it` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`, `a_copy_in_a_protected_folder_or_a_disk_image_is_refused_at_login_on_macos` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.065** **Needs Q9.** `crates/edm-desktop-base/src/platform/power.rs` lines 108-225 → `blood/edm-shell/edm/shell/power.blood`. Write: `suspend`, `watch`, `sound_program`, `play`. Uses: a program, C. Tests: `a_refusal_is_told_whenever_it_comes_without_holding_the_caller` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `windows_plays_its_sounds_without_a_program_and_others_tell_them_apart` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `the_session_ending_waits_for_edm_to_end_and_a_session_kept_ends_nothing` in `crates/edm-desktop-base/src/platform/signals/session_end.rs`.
- [ ] **M5.066** **Needs Q9.** `crates/edm-desktop-base/src/platform/power.rs` lines 226-296 → `blood/edm-shell/edm/shell/power.blood`. Write: `file_program`, `play_file`, `alert`, `chime`. Uses: a program, C. Tests: `a_sound_file_is_handed_to_the_players_program_only_when_it_is_one_an_ear_can_expect` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `windows_plays_its_sounds_without_a_program_and_others_tell_them_apart` in `crates/edm-desktop-base/src/platform/power/tests.rs`.
- [ ] **M5.067** **Needs Q9.** `crates/edm-desktop-base/src/platform/quiet.rs` lines 1-86 → `blood/edm-shell/edm/shell/quiet.blood`. Write: `is_quiet_state`, `notification_state`, `quiet_now`, `offer`. Uses: C. Tests: `windows_says_what_the_person_is_doing` in `crates/edm-desktop-base/src/platform/quiet.rs`, `only_a_busy_computer_is_quiet` in `crates/edm-desktop-base/src/platform/quiet.rs`, `what_is_said_while_quiet_is_held_and_comes_out_in_order` in `crates/edm-desktop-base/src/platform/quiet.rs`.
- [ ] **M5.068** `crates/edm-desktop-base/src/platform/quiet.rs` lines 87-153 → `blood/edm-shell/edm/shell/quiet.blood`. Write: `is_holding`, `due`, `offer`, `due_notes`. Name already in Blood, compare: `release`. Uses: clock. Tests: `what_is_said_while_quiet_is_held_and_comes_out_in_order` in `crates/edm-desktop-base/src/platform/quiet.rs`, `not_more_than_a_dozen_are_held` in `crates/edm-desktop-base/src/platform/quiet.rs`, `the_system_is_asked_now_and_then_and_only_while_something_is_held` in `crates/edm-desktop-base/src/platform/quiet.rs`.
- [ ] **M5.069** **Needs Q9.** `crates/edm-desktop-base/src/platform/region.rs` lines 1-111 → `blood/edm-shell/edm/shell/region.blood`. Write: `system`, `pin`, `ask`. Uses: C. Tests: `windows_is_asked_for_high_contrast` in `crates/edm-desktop-base/src/platform/contrast.rs`, `off_windows_there_is_no_high_contrast_unless_a_debug_build_is_asked_to_show_it` in `crates/edm-desktop-base/src/platform/contrast.rs`, `ask_asks_once_a_metered_period_and_waits_with_no_window` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.070** `crates/edm-desktop-base/src/platform/region.rs` lines 112-172 → `blood/edm-shell/edm/shell/region.blood`. Write: `from_code`. Tests: `a_region_sets_the_mark_the_order_and_the_clock` in `crates/edm-desktop-base/src/platform/region.rs`, `the_macs_region_is_the_one_its_settings_name` in `crates/edm-desktop-base/src/platform/region.rs`.
- [ ] **M5.071** `crates/edm-desktop-base/src/platform/signals.rs` lines 1-124 → `blood/edm-shell/edm/shell/signals.blood`. Write: `on_signal`, `on_session_end`, `quit_on_signal`. No Rust test found: write one from what the code says.
- [ ] **M5.072** **Needs Q9.** `crates/edm-desktop-base/src/platform/signals/session_end.rs` lines 1-137 → `blood/edm-shell/edm/shell/signals_session_end.blood`. Write: `watch`, `make_window`. Name already in Blood, compare: `heard`. Uses: C. Tests: `the_session_ending_waits_for_edm_to_end_and_a_session_kept_ends_nothing` in `crates/edm-desktop-base/src/platform/signals/session_end.rs`, `a_refusal_is_told_whenever_it_comes_without_holding_the_caller` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `a_channel_and_a_music_playlist_open_the_playlist_dialog` in `crates/edm-desktop-base/src/view/add_url/tests.rs`.
- [ ] **M5.073** **Needs Q9.** `crates/edm-desktop-base/src/platform/system_theme.rs` lines 1-117 → `blood/edm-shell/edm/shell/system_theme.blood`. Write: `own_setting`, `prefers_dark`. Name already in Blood, compare: `encode`. Uses: clock, C. No Rust test found: write one from what the code says.
- [ ] **M5.074** `crates/edm-desktop-base/src/platform/system_theme.rs` lines 118-223 → `blood/edm-shell/edm/shell/system_theme.blood`. Write: `ask`, `scheme`, `settings`, `read`. Name already in Blood, compare: `run`. Uses: files, clock, a program. Tests: `the_portal_says_dark_light_or_nothing` in `crates/edm-desktop-base/src/platform/system_theme.rs`, `the_add_token_reads_and_adds_downloads_and_nothing_else` in `crates/edm-desktop-base/src/run/control/tests.rs`, `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.075** `crates/edm-desktop-base/src/platform/system_theme.rs` lines 224-289 → `blood/edm-shell/edm/shell/system_theme.blood`. Write: `from_gnome_scheme`, `from_theme_name`, `from_kdeglobals`. Name already in Blood, compare: `number`, `hear`. Tests: `the_portal_says_dark_light_or_nothing` in `crates/edm-desktop-base/src/platform/system_theme.rs`, `the_portals_number_is_found_however_it_is_wrapped` in `crates/edm-desktop-base/src/platform/system_theme.rs`, `gnome_says_prefer_dark_or_light` in `crates/edm-desktop-base/src/platform/system_theme.rs`.
- [ ] **M5.076** `crates/edm-desktop-base/src/platform/taskbar.rs` lines 1-128 → `blood/edm-shell/edm/shell/taskbar.blood`. Write: `mode_of`, `running_of`, `outside_of`, `rate_of`, `is_main_title`. Tests: `outside_the_window_a_bar_in_hundredths_and_a_count` in `crates/edm-desktop-base/src/platform/taskbar/tests.rs`, `running_rows_add_up` in `crates/edm-desktop-base/src/platform/taskbar/tests.rs`, `a_running_row_of_unknown_size_is_indeterminate` in `crates/edm-desktop-base/src/platform/taskbar/tests.rs`.
- [ ] **M5.077** `crates/edm-desktop-base/src/platform/taskbar.rs` lines 129-210 → `blood/edm-shell/edm/shell/taskbar.blood`. Write: `window_title`, `titled`, `show`, `new_window`. Tests: `the_title_says_how_far_and_how_fast` in `crates/edm-desktop-base/src/platform/taskbar/tests.rs`, `out_of_sight_for_a_while_locks_again_and_a_moment_does_not` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `main_title_carries_no_speed` in `crates/edm-desktop-base/src/platform/taskbar/tests.rs`.
- [ ] **M5.078** `crates/edm-desktop-base/src/platform/taskbar.rs` lines 211-252 → `blood/edm-shell/edm/shell/taskbar.blood`. Write: `show_outside`. No Rust test found: write one from what the code says.
- [ ] **M5.079** **Needs Q9.** `crates/edm-desktop-base/src/platform/taskbar/dock.rs` lines 1-65 → `blood/edm-shell/edm/shell/taskbar_dock.blood`. Write: `show`. Name already in Blood, compare: `new`. Uses: C. Tests: `out_of_sight_for_a_while_locks_again_and_a_moment_does_not` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `with_no_window_a_queue_run_dry_at_a_read_between_ticks_takes_when_done` in `crates/edm-desktop-base/src/run/session/tests.rs`, `a_feed_is_a_file` in `crates/edm-desktop-base/src/view/add_url/tests.rs`.
- [ ] **M5.080** `crates/edm-desktop-base/src/platform/taskbar/launcher.rs` lines 1-61 → `blood/edm-shell/edm/shell/taskbar_launcher.blood`. Write: `show`. Name already in Blood, compare: `start`, `properties`. Tests: `out_of_sight_for_a_while_locks_again_and_a_moment_does_not` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `with_no_window_a_queue_run_dry_at_a_read_between_ticks_takes_when_done` in `crates/edm-desktop-base/src/run/session/tests.rs`, `a_feed_is_a_file` in `crates/edm-desktop-base/src/view/add_url/tests.rs`.
- [ ] **M5.081** `crates/edm-desktop-base/src/platform/toast.rs` lines 1-103 → `blood/edm-shell/edm/shell/toast.blood`. Write: `let_go`, `show`, `show_file`. Name already in Blood, compare: `heard`, `take`. Tests: `an_entry_for_a_program_that_is_gone_is_rewritten_when_this_copy_may_claim_it` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `out_of_sight_for_a_while_locks_again_and_a_moment_does_not` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `a_phone_that_cannot_be_asked_does_not_lock_the_person_out` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`.
- [ ] **M5.082** `crates/edm-desktop-base/src/platform/toast.rs` lines 104-219 → `blood/edm-shell/edm/shell/toast.blood`. Write: `show_unseen`, `remove_group`, `post`. Tests: `toasts_give_their_handles_back` in `crates/edm-desktop-base/tests/handles.rs`.
- [ ] **M5.083** `crates/edm-desktop-base/src/platform/toast.rs` lines 220-255 → `blood/edm-shell/edm/shell/toast.blood`. Write: `template`. Tests: `a_brace_that_is_not_a_place_is_words` in `crates/edm-desktop-base/src/view/i18n/tests.rs`, `a_downloads_note_follows_its_state` in `crates/edm-desktop-base/src/view/rows/tests.rs`.
- [ ] **M5.084** `crates/edm-desktop-base/src/platform/tray_host.rs` lines 1-31 → `blood/edm-shell/edm/shell/tray_host.blood`. Write: `host_showing`, `keep_registered`. No Rust test found: write one from what the code says.
- [ ] **M5.085** **Needs Q9.** `crates/edm-desktop-base/src/platform/wake.rs` lines 1-84 → `blood/edm-shell/edm/shell/wake.blood`. Write: `watch`, `possible`. Name already in Blood, compare: `run`. Uses: clock, C. Tests: `mica_is_in_force_only_where_wanted_and_possible` in `crates/edm-desktop-base/src/platform/mica.rs`, `a_refusal_is_told_whenever_it_comes_without_holding_the_caller` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `the_session_ending_waits_for_edm_to_end_and_a_session_kept_ends_nothing` in `crates/edm-desktop-base/src/platform/signals/session_end.rs`.
- [ ] **M5.086** `crates/edm-desktop-base/src/run/boot.rs` lines 1-142 → `blood/edm-shell/edm/shell/run_boot.blood`. Write: `follow`, `follow_login_item`, `login_item_refused`. Name already in Blood, compare: `claim`. Uses: files. Tests: `a_login_item_refused_after_the_window_is_up_is_said_and_wakes_the_window` in `crates/edm-desktop-base/src/run/boot/tests.rs`, `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `check_now_reads_in_the_background_and_a_later_tick_brings_what_it_read` in `crates/edm-desktop-base/src/run/session/follows/tests.rs`.
- [ ] **M5.087** `crates/edm-desktop-base/src/run/boot.rs` lines 143-260 → `blood/edm-shell/edm/shell/run_boot.blood`. Name already in Blood, compare: `start`. No Rust test found: write one from what the code says.
- [ ] **M5.088** `crates/edm-desktop-base/src/run/boot.rs` lines 261-317 → `blood/edm-shell/edm/shell/run_boot.blood`. Write: `control_port`, `login_item_at_launch`. Tests: `any_line_on_the_control_socket_gets_a_line_back_or_the_door` in `crates/edm-desktop-base/tests/fuzz.rs`, `any_address_is_shown_without_its_password` in `crates/edm-desktop-base/tests/fuzz.rs`.
- [ ] **M5.089** `crates/edm-desktop-base/src/run/client.rs` lines 1-114 → `blood/edm-shell/edm/shell/run_client.blood`. Write: `connect`, `with`, `reconnect`, `alive`, `call`. Uses: network, clock. Tests: `at_most_one_wake_of_each_kind_waits` in `crates/edm-desktop-base/src/run/wakes.rs`, `the_add_token_reads_and_adds_downloads_and_nothing_else` in `crates/edm-desktop-base/src/run/control/tests.rs`, `common_failures_have_plain_reasons` in `crates/edm-desktop-base/src/view/format/tests.rs`.
- [ ] **M5.090** `crates/edm-desktop-base/src/run/client.rs` lines 115-165 → `blood/edm-shell/edm/shell/run_client.blood`. Write: `exchange`, `finder`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **M5.091** `crates/edm-desktop-base/src/run/control.rs` lines 1-120 → `blood/edm-shell/edm/shell/run_control.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `closing`, `fresh_token`, `token`, `allows`, `refusal`. Uses: files, network. Tests: `a_new_token_takes_away_a_port_file_left_behind` in `crates/edm-desktop-base/src/run/control/tests.rs`, `the_read_only_token_looks_and_does_not_touch` in `crates/edm-desktop-base/src/run/control/tests.rs`, `the_add_token_reads_and_adds_downloads_and_nothing_else` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.092** `crates/edm-desktop-base/src/run/control.rs` lines 121-174 → `blood/edm-shell/edm/shell/run_control.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `closing`, `fresh_token`, `token`, `allows`, `refusal`. Uses: files, network. Tests: `a_new_token_takes_away_a_port_file_left_behind` in `crates/edm-desktop-base/src/run/control/tests.rs`, `the_read_only_token_looks_and_does_not_touch` in `crates/edm-desktop-base/src/run/control/tests.rs`, `the_add_token_reads_and_adds_downloads_and_nothing_else` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.093** `crates/edm-desktop-base/src/run/control.rs` lines 175-233 → `blood/edm-shell/edm/shell/run_control.blood`. Write: `derived_token`, `read_token_of`, `add_token_of`, `write_derived_tokens`, `admit`. Uses: network, clock. Tests: `a_script_waits_for_the_list_to_change` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.094** `crates/edm-desktop-base/src/run/control.rs` lines 234-271 → `blood/edm-shell/edm/shell/run_control.blood`. Write: `leave`, `next_due`, `expire`, `listen`. Uses: clock. Tests: `roaming_and_data_saver_hold_with_their_reasons` in `crates/edm-desktop-base/src/platform/metered/phone/tests.rs`, `the_phone_is_asked_only_while_edm_is_in_front` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `nothing_is_answered_before_the_token` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.095** `crates/edm-desktop-base/src/run/control.rs` lines 272-380 → `blood/edm-shell/edm/shell/run_control.blood`. Write: `listen_reading`, `authenticated`. Uses: network. Tests: `the_read_only_token_looks_and_does_not_touch` in `crates/edm-desktop-base/src/run/control/tests.rs`, `the_add_token_reads_and_adds_downloads_and_nothing_else` in `crates/edm-desktop-base/src/run/control/tests.rs`, `idle_connections_without_the_token_do_not_keep_the_owner_out` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.096** `crates/edm-desktop-base/src/run/control.rs` lines 389-537 → `blood/edm-shell/edm/shell/run_control.blood`. Write: `serve`. Uses: network. Tests: `every_failure_has_short_words_for_its_row` in `crates/edm-desktop-base/src/view/format/tests.rs`.
- [ ] **M5.097** `crates/edm-desktop-base/src/run/control.rs` lines 538-611 → `blood/edm-shell/edm/shell/run_control.blood`. Write: `queue_wait`, `wait_for`, `write_reply`, `constant_time_eq`, `write_port`. Uses: files, network, clock. Tests: `the_port_file_goes_as_edm_quits_unless_another_edm_wrote_it` in `crates/edm-desktop-base/src/run/control/tests.rs`, `a_request_waiting_as_edm_quits_is_told_edm_is_closing` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.098** `crates/edm-desktop-base/src/run/control.rs` lines 612-688 → `blood/edm-shell/edm/shell/run_control.blood`. Write: `forget_port`, `calls`, `recent`. Name already in Blood, compare: `note`. Uses: files, clock. Tests: `the_hosts_edm_asked_are_listed_from_memory_by_name_alone` in `crates/edm-desktop-base/src/run/control/tests.rs`, `the_phone_is_asked_only_while_edm_is_in_front` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `the_port_file_goes_as_edm_quits_unless_another_edm_wrote_it` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.099** `crates/edm-desktop-base/src/run/headless.rs` lines 1-120 → `blood/edm-shell/edm/shell/run_headless.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `busy`. Name already in Blood, compare: `english`, `run`. Uses: clock. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_busy_phone_says_it_in_dms_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `only_downloading_waiting_or_sharing_keeps_a_windowless_phone_going` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.100** `crates/edm-desktop-base/src/run/headless.rs` lines 121-164 → `blood/edm-shell/edm/shell/run_headless.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `busy`. Name already in Blood, compare: `english`, `run`. Uses: clock. Tests: `what_the_phone_leaves_out_is_said_in_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `a_busy_phone_says_it_in_dms_words` in `crates/edm-desktop-base/src/platform/phone/tests.rs`, `only_downloading_waiting_or_sharing_keeps_a_windowless_phone_going` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.101** `crates/edm-desktop-base/src/run/headless.rs` lines 165-280 → `blood/edm-shell/edm/shell/run_headless.blood`. Write: `read`, `chosen`. Name already in Blood, compare: `new`, `tick`, `shown`. Tests: `run_select_all_selects_all_shown_rows` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `run_start_stop_queue_commands` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `run_verb_commands_on_chosen_rows` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.102** `crates/edm-desktop-base/src/run/headless.rs` lines 281-396 → `blood/edm-shell/edm/shell/run_headless.blood`. Write: `enabled`, `current_queue`, `carry`, `take_handed`. Name already in Blood, compare: `sound`. Uses: clock. Tests: `windows_sleeps_and_hibernates_by_its_own_call_not_rundll32` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `ui_inspect_returns_window_view_with_rows` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.103** `crates/edm-desktop-base/src/run/headless.rs` lines 397-477 → `blood/edm-shell/edm/shell/run_headless.blood`. Write: `take_fresh_link`, `countdown`, `delete_due_files`, `take_watched`, `add_items`. Uses: clock. Tests: `when_done_is_set_and_exit_over_the_port_ends_edm_without_asking` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `an_address_added_again_is_named` in `crates/edm-desktop-base/src/run/session/tests.rs`, `a_queue_run_dry_plays_its_sound_and_takes_when_done` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.104** `crates/edm-desktop-base/src/run/headless.rs` lines 478-595 → `blood/edm-shell/edm/shell/run_headless.blood`. Write: `take_searches`, `take_found`, `say_rechecked`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **M5.105** `crates/edm-desktop-base/src/run/headless.rs` lines 596-604 → `blood/edm-shell/edm/shell/run_headless.blood`. Write: `quit_asked`. Tests: `when_done_is_set_and_exit_over_the_port_ends_edm_without_asking` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.106** `crates/edm-desktop-base/src/run/headless/follows.rs` lines 1-60 → `blood/edm-shell/edm/shell/run_headless_follows.blood`. Write: `take_followed`. No Rust test found: write one from what the code says.
- [ ] **M5.107** `crates/edm-desktop-base/src/run/headless/port.rs` lines 1-91 → `blood/edm-shell/edm/shell/run_headless_port.blood`. Write: `answer_requests`, `answer_inside`. Name already in Blood, compare: `answer`. Tests: `answer_requests_processes_control_port_requests` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `downloads_add_validates_folder_inside_download_dir` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `with_no_window_a_picture_and_a_step_are_refused_in_words` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.108** `crates/edm-desktop-base/src/run/headless/port.rs` lines 92-212 → `blood/edm-shell/edm/shell/run_headless_port.blood`. Write: `run_on_queue`. Name already in Blood, compare: `run`. No Rust test found: write one from what the code says.
- [ ] **M5.109** `crates/edm-desktop-base/src/run/headless/port.rs` lines 213-233 → `blood/edm-shell/edm/shell/run_headless_port.blood`. Write: `may_step`, `has_window`, `texts`, `scroll`. Name already in Blood, compare: `click`. Tests: `with_no_window_a_picture_and_a_step_are_refused_in_words` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `ui_methods_refused_when_headless` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `a_batch_reaches_the_view_but_not_a_step` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.110** `crates/edm-desktop-base/src/run/headless/port.rs` lines 234-258 → `blood/edm-shell/edm/shell/run_headless_port.blood`. Write: `type_text`, `key`, `windows`, `window_to`, `move_window`. Tests: `ui_methods_refused_when_headless` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `with_no_window_a_picture_and_a_step_are_refused_in_words` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `the_windows_are_said_where_they_are_and_moved_and_put_away` in `crates/edm-desktop-base/src/run/probe/tests.rs`.
- [ ] **M5.111** `crates/edm-desktop-base/src/run/headless/port.rs` lines 259-339 → `blood/edm-shell/edm/shell/run_headless_port.blood`. Write: `commands`, `run_command`. Name already in Blood, compare: `select`, `place`, `inspect`. Tests: `the_view_and_the_commands_answer_as_under_a_window` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `ui_inspect_returns_window_view_with_rows` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `run_select_all_selects_all_shown_rows` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.112** `crates/edm-desktop-base/src/run/modes.rs` lines 1-144 → `blood/edm-shell/edm/shell/run_modes.blood`. Write: `attach_console`, `link_the_reader`, `link_the_torrent_engine`. Name already in Blood, compare: `parse`. Tests: `connector_is_read_first` in `crates/edm-desktop-base/src/run/modes/tests.rs`, `each_command_line_is_one_mode` in `crates/edm-desktop-base/src/run/modes/tests.rs`, `the_words_of_the_command_line_stay` in `crates/edm-desktop-base/src/run/modes/tests.rs`.
- [ ] **M5.113** `crates/edm-desktop-base/src/run/modes.rs` lines 145-220 → `blood/edm-shell/edm/shell/run_modes.blood`. Name already in Blood, compare: `run`. No Rust test found: write one from what the code says.
- [ ] **M5.114** `crates/edm-desktop-base/src/run/probe.rs` lines 1-154 → `blood/edm-shell/edm/shell/run_probe.blood`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **M5.115** `crates/edm-desktop-base/src/run/probe.rs` lines 155-289 → `blood/edm-shell/edm/shell/run_probe.blood`. Name already in Blood, compare: `word`. Tests: `a_metered_connection_holds_as_options_says` in `crates/edm-desktop-base/src/platform/metered/tests.rs`, `each_command_line_is_one_mode` in `crates/edm-desktop-base/src/run/modes/tests.rs`, `the_usage_names_every_switch_orders_reads` in `crates/edm-desktop-base/src/run/modes/tests.rs`.
- [ ] **M5.116** `crates/edm-desktop-base/src/run/probe.rs` lines 290-300 → `blood/edm-shell/edm/shell/run_probe.blood`. Write: `may_step`, `has_window`, `texts`, `scroll`. Name already in Blood, compare: `click`. Tests: `with_no_window_a_picture_and_a_step_are_refused_in_words` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `ui_methods_refused_when_headless` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `a_step_the_window_cannot_take_is_refused_before_its_parameters_are_read` in `crates/edm-desktop-base/src/run/probe/tests.rs`.
- [ ] **M5.117** `crates/edm-desktop-base/src/run/probe.rs` lines 301-311 → `blood/edm-shell/edm/shell/run_probe.blood`. Write: `type_text`, `key`, `windows`, `window_to`, `move_window`. Tests: `ui_methods_refused_when_headless` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `with_no_window_a_picture_and_a_step_are_refused_in_words` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `the_windows_are_said_where_they_are_and_moved_and_put_away` in `crates/edm-desktop-base/src/run/probe/tests.rs`.
- [ ] **M5.118** `crates/edm-desktop-base/src/run/probe.rs` lines 312-349 → `blood/edm-shell/edm/shell/run_probe.blood`. Write: `commands`, `run_command`. Name already in Blood, compare: `select`, `place`, `inspect`. Tests: `the_view_and_the_commands_answer_as_under_a_window` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `ui_inspect_returns_window_view_with_rows` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `the_view_is_inspected_chosen_and_placed` in `crates/edm-desktop-base/src/run/probe/tests.rs`.
- [ ] **M5.119** `crates/edm-desktop-base/src/run/probe.rs` lines 350-380 → `blood/edm-shell/edm/shell/run_probe.blood`. Write: `is_run_a_file`, `json`, `text_param`. Tests: `a_click_on_what_runs_a_file_is_refused_before_the_window_is_asked` in `crates/edm-desktop-base/src/run/probe/tests.rs`, `a_frame_kept_reads_back_as_it_was` in `crates/edm-desktop-base/src/platform/frame.rs`, `a_metered_connection_holds_as_options_says` in `crates/edm-desktop-base/src/platform/metered/tests.rs`.
- [ ] **M5.120** `crates/edm-desktop-base/src/run/probe.rs` lines 381-509 → `blood/edm-shell/edm/shell/run_probe.blood`. Write: `input`. Tests: `the_idle_time_is_read_where_the_system_tells_it` in `crates/edm-desktop-base/src/platform/idle/tests.rs`, `each_door_answers_its_own_methods_only` in `crates/edm-desktop-base/src/run/probe/tests.rs`.
- [ ] **M5.121** `crates/edm-desktop-base/src/run/probe.rs` lines 510-545 → `blood/edm-shell/edm/shell/run_probe.blood`. Name already in Blood, compare: `view`. Tests: `ui_place_changes_the_shown_place` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `the_view_is_inspected_chosen_and_placed` in `crates/edm-desktop-base/src/run/probe/tests.rs`, `the_commands_are_listed_and_run` in `crates/edm-desktop-base/src/run/probe/tests.rs`.
- [ ] **M5.122** `crates/edm-desktop-base/src/run/session.rs` lines 1-120 → `blood/edm-shell/edm/shell/run_session.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `on_platform`. Name already in Blood, compare: `window`. Tests: `at_most_one_wake_of_each_kind_waits` in `crates/edm-desktop-base/src/run/wakes.rs`, `only_what_is_the_same_for_every_driver_is_carried_on_the_platform` in `crates/edm-desktop-base/src/run/session/tests.rs`, `the_entry_names_the_icon_the_package_installed` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.123** `crates/edm-desktop-base/src/run/session.rs` lines 121-205 → `blood/edm-shell/edm/shell/run_session.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `on_platform`. Name already in Blood, compare: `window`. Tests: `at_most_one_wake_of_each_kind_waits` in `crates/edm-desktop-base/src/run/wakes.rs`, `only_what_is_the_same_for_every_driver_is_carried_on_the_platform` in `crates/edm-desktop-base/src/run/session/tests.rs`, `the_entry_names_the_icon_the_package_installed` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`.
- [ ] **M5.124** `crates/edm-desktop-base/src/run/session.rs` lines 206-265 → `blood/edm-shell/edm/shell/run_session.blood`. Write: `note_read`, `note_dry`, `take_orders`. Name already in Blood, compare: `tick`. Tests: `a_finish_and_a_failure_are_told_in_order_with_their_sounds` in `crates/edm-desktop-base/src/run/session/tests.rs`, `a_batch_is_one_notification_and_a_chosen_sound_is_its_file` in `crates/edm-desktop-base/src/run/session/tests.rs`, `an_address_added_again_is_named` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.125** `crates/edm-desktop-base/src/run/session.rs` lines 266-386 → `blood/edm-shell/edm/shell/run_session.blood`. Write: `schedules`, `this_done`, `forget_old`. Name already in Blood, compare: `told`. Uses: clock. Tests: `opened_with_the_lock_on_it_is_covered_and_the_phone_asked_once` in `crates/edm-desktop-base/src/platform/phone/lock/tests.rs`, `a_refusal_is_told_whenever_it_comes_without_holding_the_caller` in `crates/edm-desktop-base/src/platform/power/tests.rs`, `a_downloads_own_choice_opens_its_file_or_counts_down` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.126** `crates/edm-desktop-base/src/run/session.rs` lines 387-416 → `blood/edm-shell/edm/shell/run_session.blood`. Write: `queue_dry`, `chosen_sound`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **M5.127** `crates/edm-desktop-base/src/run/session/asked.rs` lines 1-58 → `blood/edm-shell/edm/shell/run_session_asked.blood`. Write: `browser_asks`, `carry_asked`. Tests: `the_popups_asks_are_the_windows_own_commands` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.128** `crates/edm-desktop-base/src/run/session/follows.rs` lines 1-92 → `blood/edm-shell/edm/shell/run_session_follows.blood`. Write: `check_follow`, `follows`. Uses: clock. Tests: `a_registry_string_is_decoded_from_utf16_whatever_the_user_is_called` in `crates/edm-desktop-base/src/platform/autostart/tests.rs`, `with_no_window_a_followed_ones_reading_is_taken_in` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `a_reading_that_came_back_is_handed_to_the_driver_once_in_the_order_read` in `crates/edm-desktop-base/src/run/session/follows/tests.rs`.
- [ ] **M5.129** `crates/edm-desktop-base/src/run/session/waits.rs` lines 1-115 → `blood/edm-shell/edm/shell/run_session_waits.blood`. Write: `read_state_from`, `answer_metered`, `waits`. Uses: clock. Tests: `with_no_window_a_queue_run_dry_at_a_read_between_ticks_takes_when_done` in `crates/edm-desktop-base/src/run/session/tests.rs`, `ask_asks_once_a_metered_period_and_waits_with_no_window` in `crates/edm-desktop-base/src/run/session/tests.rs`, `wifi_only_holds_a_phones_downloads_off_wifi` in `crates/edm-desktop-base/src/run/session/tests.rs`.
- [ ] **M5.130** `crates/edm-desktop-base/src/run/wakes.rs` lines 1-81 → `blood/edm-shell/edm/shell/run_wakes.blood`. Write: `pair`, `recv`, `try_recv`. Name already in Blood, compare: `slot`, `send`. Tests: `at_most_one_wake_of_each_kind_waits` in `crates/edm-desktop-base/src/run/wakes.rs`, `a_wake_from_another_thread_ends_a_wait_on_the_runtime` in `crates/edm-desktop-base/src/run/wakes.rs`, `a_reading_is_answered_on_the_port_without_the_window` in `crates/edm-desktop-base/src/run/control/tests.rs`.
- [ ] **M5.131** `crates/edm-desktop-base/src/run/wakes.rs` lines 82-88 → `blood/edm-shell/edm/shell/run_wakes.blood`. Write: `read`. No Rust test found: write one from what the code says.
- [ ] **M5.132** `crates/edm-desktop-base/src/error.rs` lines 1-29 → `blood/edm-shell/edm/shell/error.blood`. Write: `from_display`, `as_str`. Tests: `the_error_is_its_words_byte_for_byte` in `crates/edm-desktop-base/src/error.rs`, `the_view_and_the_commands_answer_as_under_a_window` in `crates/edm-desktop-base/src/run/headless/tests.rs`, `ui_inspect_returns_window_view_with_rows` in `crates/edm-desktop-base/src/run/headless/tests.rs`.
- [ ] **M5.133** `crates/edm-desktop-base/src/lib.rs` lines 1-61 → `blood/edm-shell/edm/shell/desktop-base.blood`. Write: its types and constants. No Rust test found: write one from what the code says.

#### Steps of M6. A new EDM

- [ ] **M6.01** `crates/edm-shell/src/app/update.rs` lines 197-297 → `blood/edm-shell/edm/shell/update.blood`. Write: `installer_in`, `rules_in`, `sha256_hex`, `fetch_rules`. Uses: network. Tests: `a_manifest_that_does_not_read_offers_nothing` in `crates/edm-shell/tests/update.rs`, `a_releases_notes_are_followed_only_to_the_projects_own_page` in `crates/edm-shell/src/app/update/tests.rs`, `the_manifests_rules_entry_is_read_only_whole_and_from_the_projects_releases` in `crates/edm-shell/src/app/update/tests.rs`.
- [ ] **M6.02** `crates/edm-shell/src/app/update.rs` lines 400-420 → `blood/edm-shell/edm/shell/update.blood`. Write: `fresh_rules`. No Rust test found: write one from what the code says.
- [ ] **M6.03** (written by hand) The signature is checked **before** anything in the answer is used. A wrong one is refused. Never a new key

#### Steps of I1. Reading the forms

- [ ] **I1.01** The package `blood/edm-media`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **I1.02** `crates/edm-media/src/error.rs` lines 1-22 → `blood/edm-media/edm/media/error.blood`. Write: `as_str`. Tests: `an_h264_picture_and_aac_sound_join_into_an_mkv_edm_reads_back` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `an_hevc_picture_and_ac3_sound_go_into_an_mkv` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `av1_and_opus_from_an_mp4_come_back_as_the_webm_had_them` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.03** `crates/edm-media/src/fmp4.rs` lines 1-108 → `blood/edm-media/edm/media/fmp4.blood`. Write: `millis`, `create`. Uses: files. Tests: `a_stream_with_no_key_frame_is_written_as_it_comes` in `crates/edm-media/src/fmp4.rs`.
- [ ] **I1.04** `crates/edm-media/src/fmp4.rs` lines 109-164 → `blood/edm-media/edm/media/fmp4.blood`. Write: `push`. Tests: `a_stream_with_no_key_frame_is_written_as_it_comes` in `crates/edm-media/src/fmp4.rs`, `segments_freed_as_they_are_read_keep_the_disk_near_the_stream` in `crates/edm-media/src/tsmux/remux_tests.rs`.
- [ ] **I1.05** `crates/edm-media/src/fmp4.rs` lines 165-261 → `blood/edm-media/edm/media/fmp4.blood`. Write: `fragment`. Name already in Blood, compare: `finish`. Tests: `show_times_come_from_the_tables_and_the_edit_list` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `inputs_that_say_when_they_start_line_up_at_zero` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `boxed` in `crates/edm-media/src/mp4mux/read/tests.rs`.
- [ ] **I1.06** `crates/edm-media/src/fmp4.rs` lines 262-368 → `blood/edm-media/edm/media/fmp4.blood`. Write: `index`, `avc1`, `hvc1`. Tests: `a_stream_with_no_key_frame_is_written_as_it_comes` in `crates/edm-media/src/fmp4.rs`, `at_one_size_av1_ranks_over_vp9_over_h264` in `crates/edm-media/src/asked.rs`, `any_sample_entry_is_described_without_a_panic` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.07** `crates/edm-media/src/fmp4.rs` lines 369-425 → `blood/edm-media/edm/media/fmp4.blood`. Write: `visual`, `mp4a`, `aac_shape`. Tests: `at_one_size_av1_ranks_over_vp9_over_h264` in `crates/edm-media/src/asked.rs`, `any_sample_entry_is_described_without_a_panic` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.08** `crates/edm-media/src/lib.rs` lines 1-46 → `blood/edm-media/edm/media/media.blood`. Write: `fixtures`. No Rust test found: write one from what the code says.
- [ ] **I1.09** `crates/edm-media/src/mkvmux.rs` lines 1-120 → `blood/edm-media/edm/media/mkvmux.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `vint_len`, `read_id`, `read_size`, `elements`, `uint`. Uses: files. Tests: `sizes_and_ids_read_back` in `crates/edm-media/src/mkvmux.rs`, `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mkvmux.rs`, `an_hevc_picture_and_ac3_sound_go_into_an_mkv` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.10** `crates/edm-media/src/mkvmux.rs` lines 121-184 → `blood/edm-media/edm/media/mkvmux.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `vint_len`, `read_id`, `read_size`, `elements`, `uint`. Uses: files. Tests: `sizes_and_ids_read_back` in `crates/edm-media/src/mkvmux.rs`, `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mkvmux.rs`, `an_hevc_picture_and_ac3_sound_go_into_an_mkv` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.11** `crates/edm-media/src/mkvmux.rs` lines 185-228 → `blood/edm-media/edm/media/mkvmux.blood`. Write: `id_bytes`, `size8`, `element`, `uint_element`. Name already in Blood, compare: `open`. Uses: files. Tests: `sizes_and_ids_read_back` in `crates/edm-media/src/mkvmux.rs`, `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mkvmux.rs`.
- [ ] **I1.12** `crates/edm-media/src/mkvmux.rs` lines 229-334 → `blood/edm-media/edm/media/mkvmux.blood`. Write: `read_into`, `text_input`, `join_with_text`, `join_tagged`. Name already in Blood, compare: `join`. Tests: `what_is_not_a_webm_is_refused` in `crates/edm-media/src/mkvmux.rs`, `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mkvmux.rs`, `a_stream_with_no_key_frame_is_written_as_it_comes` in `crates/edm-media/src/fmp4.rs`.
- [ ] **I1.13** `crates/edm-media/src/mkvmux.rs` lines 335-446 → `blood/edm-media/edm/media/mkvmux.blood`. Write: `line_up`, `join_read`. Tests: `inputs_that_say_when_they_start_line_up_at_zero` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.14** `crates/edm-media/src/mkvmux.rs` lines 447-473 → `blood/edm-media/edm/media/mkvmux.blood`. Write: `tags_element`. No Rust test found: write one from what the code says.
- [ ] **I1.15** `crates/edm-media/src/mkvmux.rs` lines 474-616 → `blood/edm-media/edm/media/mkvmux.blood`. Write: `write`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I1.16** `crates/edm-media/src/mkvmux/clusters.rs` lines 1-113 → `blood/edm-media/edm/media/mkvmux_clusters.blood`. Write: `write_clusters`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I1.17** `crates/edm-media/src/mkvmux/codecs.rs` lines 1-117 → `blood/edm-media/edm/media/mkvmux_codecs.blood`. Write: `vp9_shape`, `opus_shown`, `sint`. Name already in Blood, compare: `take`. Tests: `a_signed_element_is_read_with_its_sign` in `crates/edm-media/src/mkvmux.rs`.
- [ ] **I1.18** `crates/edm-media/src/mkvmux/codecs.rs` lines 118-193 → `blood/edm-media/edm/media/mkvmux_codecs.blood`. Write: `opus_samples`, `mp4_tracks`. Uses: files. Tests: `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mkvmux.rs`.
- [ ] **I1.19** `crates/edm-media/src/mkvmux/from_mp4.rs` lines 1-148 → `blood/edm-media/edm/media/mkvmux_from_mp4.blood`. Write: `read`, `first_bytes`, `first_entry`, `be16`, `be32`. Uses: files. Tests: `an_h264_picture_and_aac_sound_join_into_an_mkv_edm_reads_back` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `any_sample_entry_is_described_without_a_panic` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.20** `crates/edm-media/src/mkvmux/from_mp4.rs` lines 149-247 → `blood/edm-media/edm/media/mkvmux_from_mp4.blood`. Write: `be64`, `sound_entry`, `descriptor`, `esds_config`, `mpeg_audio`. Tests: `an_h264_picture_and_aac_sound_join_into_an_mkv_edm_reads_back` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `an_esds_is_read_past_its_flags_and_long_lengths` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `what_an_mkv_cannot_name_is_refused_in_words` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.21** `crates/edm-media/src/mkvmux/from_mp4.rs` lines 248-354 → `blood/edm-media/edm/media/mkvmux_from_mp4.blood`. Write: `describe`, `language`. Tests: `the_cues_placed_are_carried_at_their_times` in `crates/edm-media/src/mkvmux/placed.rs`, `what_an_mkv_cannot_name_is_refused_in_words` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `any_sample_entry_is_described_without_a_panic` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.22** `crates/edm-media/src/mkvmux/from_mp4.rs` lines 355-439 → `blood/edm-media/edm/media/mkvmux_from_mp4.blood`. Write: `entry_elements`, `block_times`. Tests: `show_times_come_from_the_tables_and_the_edit_list` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.23** `crates/edm-media/src/mkvmux/placed.rs` lines 1-87 → `blood/edm-media/edm/media/mkvmux_placed.blood`. Write: `join_placed`, `join_tagged_placed`, `zero_of`. Uses: files. Tests: `the_output_starts_at_the_earliest_input_that_says_where_it_starts` in `crates/edm-media/src/mkvmux/placed.rs`, `the_cues_placed_are_carried_at_their_times` in `crates/edm-media/src/mkvmux/placed.rs`.
- [ ] **I1.24** `crates/edm-media/src/mkvmux/probe.rs` lines 1-120 → `blood/edm-media/edm/media/mkvmux_probe.blood`. Write: `needs_matroska`, `is_webm`, `tags`, `read_tags`. Name already in Blood, compare: `find`. Uses: files. Tests: `vp8_or_vorbis_beside_an_mp4_is_joined_into_an_mkv` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `an_h264_picture_and_aac_sound_join_into_an_mkv_edm_reads_back` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `an_hevc_picture_and_ac3_sound_go_into_an_mkv` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.25** `crates/edm-media/src/mkvmux/read.rs` lines 1-107 → `blood/edm-media/edm/media/mkvmux_read.blood`. Write: `read_at`, `header`, `read_input`, `read_webm`. Uses: files. Tests: `av1_and_opus_from_an_mp4_come_back_as_the_webm_had_them` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `a_box_size_that_wraps_the_walk_ends_it_instead_of_looping` in `crates/edm-media/src/mp4mux/read/tests.rs`, `mpeg_audio_frames_of_every_version_and_layer_are_measured` in `crates/edm-media/src/tsmux/sound/tests.rs`.
- [ ] **I1.26** `crates/edm-media/src/mkvmux/read.rs` lines 108-146 → `blood/edm-media/edm/media/mkvmux_read.blood`. Write: `read_tracks`, `block_header`. Tests: `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mkvmux.rs`.
- [ ] **I1.27** `crates/edm-media/src/mkvmux/read.rs` lines 147-238 → `blood/edm-media/edm/media/mkvmux_read.blood`. Write: `read_cluster`. No Rust test found: write one from what the code says.
- [ ] **I1.28** `crates/edm-media/src/mkvmux/testing.rs` lines 1-110 → `blood/edm-media/edm/media/mkvmux_testing.blood`. Write: `tiny_webm`, `tiny_webm_at`, `opus_webm`, `cues_in`. Uses: files. Tests: `the_cues_placed_are_carried_at_their_times` in `crates/edm-media/src/mkvmux/placed.rs`, `vp8_or_vorbis_beside_an_mp4_is_joined_into_an_mkv` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `a_live_webm_picture_and_mp4_sound_stay_together` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.29** `crates/edm-media/src/mkvmux/to_mp4.rs` lines 1-86 → `blood/edm-media/edm/media/mkvmux_to_mp4.blood`. Write: `picture_track`. No Rust test found: write one from what the code says.
- [ ] **I1.30** `crates/edm-media/src/mkvmux/to_mp4.rs` lines 87-155 → `blood/edm-media/edm/media/mkvmux_to_mp4.blood`. Write: `opus_track`. No Rust test found: write one from what the code says.
- [ ] **I1.31** `crates/edm-media/src/mp4mux/read.rs` lines 1-47 → `blood/edm-media/edm/media/mp4mux_read.blood`. Write: `u16_at`, `u32_at`, `u64_at`, `boxes`, `child`. Tests: `a_cut_plays_the_part_alone_by_each_tracks_edit_list` in `crates/edm-media/src/mp4mux/tests.rs`, `a_fragmented_picture_and_a_plain_sound_join_sample_for_sample` in `crates/edm-media/src/mp4mux/tests.rs`, `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I1.32** `crates/edm-media/src/mp4mux/read.rs` lines 48-141 → `blood/edm-media/edm/media/mp4mux_read.blood`. Write: `child_whole`, `read_input`, `movie_timescale`. Tests: `av1_and_opus_from_an_mp4_come_back_as_the_webm_had_them` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `a_box_size_that_wraps_the_walk_ends_it_instead_of_looping` in `crates/edm-media/src/mp4mux/read/tests.rs`.
- [ ] **I1.33** `crates/edm-media/src/mp4mux/read.rs` lines 142-261 → `blood/edm-media/edm/media/mp4mux_read.blood`. Write: `tracks_of`, `read_edits`, `entries`, `claimed_samples`. Tests: `a_cut_plays_the_part_alone_by_each_tracks_edit_list` in `crates/edm-media/src/mp4mux/tests.rs`, `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mp4mux/tests.rs`, `boxed` in `crates/edm-media/src/mp4mux/read/tests.rs`.
- [ ] **I1.34** `crates/edm-media/src/mp4mux/read.rs` lines 262-381 → `blood/edm-media/edm/media/mp4mux_read.blood`. Write: `plain_samples`, `described_samples`, `trex_defaults`. Tests: `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mp4mux/tests.rs`, `a_table_of_one_size_cannot_claim_billions_of_samples` in `crates/edm-media/src/mp4mux/read/tests.rs`.
- [ ] **I1.35** `crates/edm-media/src/mp4mux/read.rs` lines 382-386 → `blood/edm-media/edm/media/mp4mux_read.blood`. Write: `is_sync`. No Rust test found: write one from what the code says.
- [ ] **I1.36** `crates/edm-media/src/mp4mux/read.rs` lines 387-540 → `blood/edm-media/edm/media/mp4mux_read.blood`. Write: `read_fragment`. Tests: `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mp4mux/tests.rs`, `boxed` in `crates/edm-media/src/mp4mux/read/tests.rs`.
- [ ] **I1.37** `crates/edm-media/src/subtitles.rs` lines 1-127 → `blood/edm-media/edm/media/subtitles.blood`. Name already in Blood, compare: `timestamp`, `parse_vtt`, `plain`. Tests: `a_webvtt_file_is_read_into_cues` in `crates/edm-media/src/subtitles.rs`, `any_text_is_read_without_a_panic` in `crates/edm-media/src/subtitles.rs`, `a_time_too_big_to_count_is_not_a_time` in `crates/edm-media/src/subtitles.rs`.
- [ ] **I1.38** `crates/edm-media/src/subtitles.rs` lines 128-227 → `blood/edm-media/edm/media/subtitles.blood`. Name already in Blood, compare: `iso639_2`, `beside`. Uses: files. Tests: `languages_are_named_as_containers_name_them` in `crates/edm-media/src/subtitles.rs`, `the_files_beside_a_video_are_found_by_its_name` in `crates/edm-media/src/subtitles.rs`, `any_text_is_read_without_a_panic` in `crates/edm-media/src/subtitles.rs`.
- [ ] **I1.39** `crates/edm-media/src/subtitles/write.rs` lines 1-96 → `blood/edm-media/edm/media/subtitles_write.blood`. Write: `extension`, `srt_text`. Name already in Blood, compare: `clock`, `kept`, `lines`. Tests: `what_is_written_as_webvtt_reads_back` in `crates/edm-media/src/subtitles/write/tests.rs`, `mpeg_audio_is_named_by_its_layer` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `inputs_that_say_when_they_start_line_up_at_zero` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.40** `crates/edm-media/src/subtitles/write.rs` lines 97-165 → `blood/edm-media/edm/media/subtitles_write.blood`. Write: `to_srt`, `to_vtt`, `write_beside`. Uses: files. Tests: `times_are_written_as_each_format_writes_them` in `crates/edm-media/src/subtitles/write/tests.rs`, `srt_keeps_the_simple_styles_and_reads_the_entities` in `crates/edm-media/src/subtitles/write/tests.rs`, `a_timing_arrow_or_an_empty_line_in_the_text_cannot_split_a_cue` in `crates/edm-media/src/subtitles/write/tests.rs`.
- [ ] **I1.41** `crates/edm-media/src/tsmux.rs` lines 1-120 → `blood/edm-media/edm/media/tsmux.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `per_frame`, `to_mp4`, `to_mp4_from`, `to_mp4_from_with_text`, `to_mp4_from_clear`. Uses: files. Tests: `what_is_not_a_transport_stream_is_refused` in `crates/edm-media/src/tsmux.rs`, `any_packets_are_read_without_a_panic` in `crates/edm-media/src/tsmux.rs`, `the_mp4_made_from_the_segments_is_the_one_made_through_scratch_files` in `crates/edm-media/src/tsmux/remux_tests.rs`.
- [ ] **I1.42** `crates/edm-media/src/tsmux.rs` lines 121-212 → `blood/edm-media/edm/media/tsmux.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `per_frame`, `to_mp4`, `to_mp4_from`, `to_mp4_from_with_text`, `to_mp4_from_clear`. Uses: files. Tests: `what_is_not_a_transport_stream_is_refused` in `crates/edm-media/src/tsmux.rs`, `any_packets_are_read_without_a_panic` in `crates/edm-media/src/tsmux.rs`, `the_mp4_made_from_the_segments_is_the_one_made_through_scratch_files` in `crates/edm-media/src/tsmux/remux_tests.rs`.
- [ ] **I1.43** `crates/edm-media/src/tsmux.rs` lines 213-283 → `blood/edm-media/edm/media/tsmux.blood`. Write: `to_mp4_clear`, `to_mp4_with_text`, `to_mp4_placed`, `hevc_picture_size`. No Rust test found: write one from what the code says.
- [ ] **I1.44** `crates/edm-media/src/tsmux/demux.rs` lines 1-118 → `blood/edm-media/edm/media/tsmux_demux.blood`. Write: `read_ts`, `read_ts_locked`. Name already in Blood, compare: `kind_of`, `new`, `finish`. Tests: `the_mp4_made_from_the_segments_is_the_one_made_through_scratch_files` in `crates/edm-media/src/tsmux/remux_tests.rs`.
- [ ] **I1.45** `crates/edm-media/src/tsmux/demux.rs` lines 119-188 → `blood/edm-media/edm/media/tsmux_demux.blood`. Write: `into_streams`, `drop_scratch`, `take_kept`, `resync`. Name already in Blood, compare: `step`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I1.46** `crates/edm-media/src/tsmux/demux.rs` lines 189-306 → `blood/edm-media/edm/media/tsmux_demux.blood`. Write: `take_packet`, `take_pmt`, `end`. Name already in Blood, compare: `open`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I1.47** `crates/edm-media/src/tsmux/demux.rs` lines 307-387 → `blood/edm-media/edm/media/tsmux_demux.blood`. Write: `section`, `read_pat`, `read_pmt`, `unwrap`. Name already in Blood, compare: `timestamp`. Tests: `frames_are_read_across_tags_and_chunks` in `crates/edm-media/src/tsmux/packed.rs`, `the_mp4_made_from_the_segments_is_the_one_made_through_scratch_files` in `crates/edm-media/src/tsmux/remux_tests.rs`, `segments_freed_as_they_are_read_keep_the_disk_near_the_stream` in `crates/edm-media/src/tsmux/remux_tests.rs`.
- [ ] **I1.48** `crates/edm-media/src/tsmux/demux.rs` lines 388-435 → `blood/edm-media/edm/media/tsmux_demux.blood`. Write: `take_pes`. Tests: `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/tsmux.rs`.
- [ ] **I1.49** `crates/edm-media/src/tsmux/headers.rs` lines 1-124 → `blood/edm-media/edm/media/tsmux_headers.blood`. Write: `picture_size`, `ue`, `se`. Name already in Blood, compare: `take`. Tests: `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/tsmux.rs`.
- [ ] **I1.50** `crates/edm-media/src/tsmux/headers.rs` lines 125-234 → `blood/edm-media/edm/media/tsmux_headers.blood`. Write: `hdlr`, `tkhd_tail`, `rbsp`, `hevc_sps`. No Rust test found: write one from what the code says.
- [ ] **I1.51** `crates/edm-media/src/tsmux/packed.rs` lines 1-84 → `blood/edm-media/edm/media/tsmux_packed.blood`. Write: `join_packed`, `join_packed_with_text`, `join_ts`, `join_ts_with_text`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I1.52** `crates/edm-media/src/tsmux/packed.rs` lines 85-170 → `blood/edm-media/edm/media/tsmux_packed.blood`. Write: `join_ts_clear_with_text`, `is_packed_aac`, `is_transport_stream`. Uses: files. Tests: `frames_are_read_across_tags_and_chunks` in `crates/edm-media/src/tsmux/packed.rs`.
- [ ] **I1.53** `crates/edm-media/src/tsmux/packed.rs` lines 171-259 → `blood/edm-media/edm/media/tsmux_packed.blood`. Write: `read_packed`, `id3_length`, `timestamp_in`. Uses: files. Tests: `a_tag_gives_its_length_and_the_start_it_states` in `crates/edm-media/src/tsmux/packed.rs`, `frames_are_read_across_tags_and_chunks` in `crates/edm-media/src/tsmux/packed.rs`.
- [ ] **I1.54** `crates/edm-media/src/tsmux/replay.rs` lines 1-159 → `blood/edm-media/edm/media/tsmux_replay.blood`. Write: `read`, `passed`. Name already in Blood, compare: `new`, `tell`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I1.55** `crates/edm-media/src/tsmux/replay.rs` lines 160-264 → `blood/edm-media/edm/media/tsmux_replay.blood`. Write: `reader_of`, `read`, `seek`. Name already in Blood, compare: `new`, `fill`. No Rust test found: write one from what the code says.
- [ ] **I1.56** `crates/edm-media/src/tsmux/replay.rs` lines 265-301 → `blood/edm-media/edm/media/tsmux_replay.blood`. Write: `remux`. Tests: `segments_freed_as_they_are_read_keep_the_disk_near_the_stream` in `crates/edm-media/src/tsmux/remux_tests.rs`.
- [ ] **I1.57** `crates/edm-media/src/tsmux/samples.rs` lines 1-120 → `blood/edm-media/edm/media/tsmux_samples.blood`. Write: `nal_units`, `take_picture`, `append_to_last`. Tests: `a_byte_stream_splits_into_its_units` in `crates/edm-media/src/tsmux.rs`, `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/tsmux.rs`.
- [ ] **I1.58** `crates/edm-media/src/tsmux/samples.rs` lines 121-134 → `blood/edm-media/edm/media/tsmux_samples.blood`. Write: `write`. No Rust test found: write one from what the code says.
- [ ] **I1.59** `crates/edm-media/src/tsmux/sound.rs` lines 1-99 → `blood/edm-media/edm/media/tsmux_sound.blood`. Write: `take_sound`, `adts_frame`. Tests: `adts_frames_with_and_without_a_checksum_are_measured` in `crates/edm-media/src/tsmux/sound/tests.rs`.
- [ ] **I1.60** `crates/edm-media/src/tsmux/sound.rs` lines 100-175 → `blood/edm-media/edm/media/tsmux_sound.blood`. Write: `mpeg_audio_frame`. Tests: `mpeg_audio_frames_of_every_version_and_layer_are_measured` in `crates/edm-media/src/tsmux/sound/tests.rs`.
- [ ] **I1.61** `crates/edm-media/src/tsmux/sound.rs` lines 176-250 → `blood/edm-media/edm/media/tsmux_sound.blood`. Write: `eac3_frame`. Tests: `eac3_frames_are_measured_and_their_shape_read` in `crates/edm-media/src/tsmux/sound/tests.rs`.
- [ ] **I1.62** `crates/edm-media/src/tsmux/sound.rs` lines 251-344 → `blood/edm-media/edm/media/tsmux_sound.blood`. Write: `ac3_frame`. Tests: `ac3_frames_are_measured_and_their_shape_read` in `crates/edm-media/src/tsmux/sound/tests.rs`.
- [ ] **I1.63** `crates/edm-media/src/tsmux/tracks.rs` lines 1-86 → `blood/edm-media/edm/media/tsmux_tracks.blood`. Write: `hevc_entry`, `video_track`, `avc_entry`. No Rust test found: write one from what the code says.
- [ ] **I1.64** `crates/edm-media/src/tsmux/tracks.rs` lines 87-171 → `blood/edm-media/edm/media/tsmux_tracks.blood`. Write: `picture_track`, `descriptor`. Tests: `an_esds_is_read_past_its_flags_and_long_lengths` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I1.65** `crates/edm-media/src/tsmux/tracks.rs` lines 172-282 → `blood/edm-media/edm/media/tsmux_tracks.blood`. Write: `audio_track`. No Rust test found: write one from what the code says.
- [ ] **I1.66** `crates/edm-media/src/tsmux/tracks.rs` lines 283-358 → `blood/edm-media/edm/media/tsmux_tracks.blood`. Write: `build`, `build_from`. Uses: files. Tests: `the_mp4_made_from_the_segments_is_the_one_made_through_scratch_files` in `crates/edm-media/src/tsmux/remux_tests.rs`.

#### Steps of I2. Writing one file

- [ ] **I2.01** `crates/edm-media/src/mp4mux/write.rs` lines 1-84 → `blood/edm-media/edm/media/mp4mux_write.blood`. Write: `boxed`, `full`, `scale`, `scale_up`, `chunks`. Tests: `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`, `inputs_that_say_when_they_start_line_up_at_zero` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `a_live_webm_picture_and_mp4_sound_stay_together` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I2.02** `crates/edm-media/src/mp4mux/write.rs` lines 85-199 → `blood/edm-media/edm/media/mp4mux_write.blood`. Write: `media_duration`, `cut_edit`, `presented_ms`, `edit_list`. Name already in Blood, compare: `shown`. Tests: `show_times_come_from_the_tables_and_the_edit_list` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I2.03** `crates/edm-media/src/mp4mux/write.rs` lines 200-281 → `blood/edm-media/edm/media/mp4mux_write.blood`. Write: `sample_table`. No Rust test found: write one from what the code says.
- [ ] **I2.04** `crates/edm-media/src/mp4mux/write.rs` lines 282-358 → `blood/edm-media/edm/media/mp4mux_write.blood`. Write: `trak`, `moov`. Tests: `a_cut_plays_the_part_alone_by_each_tracks_edit_list` in `crates/edm-media/src/mp4mux/tests.rs`, `a_fragmented_picture_and_a_plain_sound_join_sample_for_sample` in `crates/edm-media/src/mp4mux/tests.rs`, `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I2.05** `crates/edm-media/src/mp4mux/write.rs` lines 359-479 → `blood/edm-media/edm/media/mp4mux_write.blood`. Write: `moov_tables`, `user_data`. No Rust test found: write one from what the code says.
- [ ] **I2.06** `crates/edm-media/src/mp4mux/write.rs` lines 480-586 → `blood/edm-media/edm/media/mp4mux_write.blood`. Write: `chapter_list`, `write_output_tagged`, `copy_chunks`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I2.07** `crates/edm-core/src/mp4mux.rs` lines 1-69 → `blood/edm-media/edm/media/mp4mux.blood`. Write: `join_cut_async`, `join_cut_placed_async`, `join_cut_tagged_async`, `join_async`, `join_with_text_async`. No Rust test found: write one from what the code says.
- [ ] **I2.08** `crates/edm-media/src/mp4mux.rs` lines 1-120 → `blood/edm-media/edm/media/mp4mux.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `description_of`, `tracks_in_file`, `tracks_of_input`, `within`, `picture_kind`. Uses: files. Tests: `a_live_webm_picture_and_mp4_sound_stay_together` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `a_table_of_one_size_cannot_claim_billions_of_samples` in `crates/edm-media/src/mp4mux/read/tests.rs`.
- [ ] **I2.09** `crates/edm-media/src/mp4mux.rs` lines 121-169 → `blood/edm-media/edm/media/mp4mux.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `description_of`, `tracks_in_file`, `tracks_of_input`, `within`, `picture_kind`. Uses: files. Tests: `a_live_webm_picture_and_mp4_sound_stay_together` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `a_table_of_one_size_cannot_claim_billions_of_samples` in `crates/edm-media/src/mp4mux/read/tests.rs`.
- [ ] **I2.10** `crates/edm-media/src/mp4mux.rs` lines 170-288 → `blood/edm-media/edm/media/mp4mux.blood`. Write: `tags_of`, `moov_of`, `read_chapters`, `init_shape`. Uses: files. Tests: `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I2.11** `crates/edm-media/src/mp4mux.rs` lines 289-367 → `blood/edm-media/edm/media/mp4mux.blood`. Write: `join_with_text`, `join_cut`, `join_cut_tagged`, `join_cut_placed`. Name already in Blood, compare: `join`. Tests: `a_stream_with_no_key_frame_is_written_as_it_comes` in `crates/edm-media/src/fmp4.rs`, `what_is_not_a_webm_is_refused` in `crates/edm-media/src/mkvmux.rs`, `any_bytes_are_read_without_a_panic` in `crates/edm-media/src/mkvmux.rs`.
- [ ] **I2.12** `crates/edm-media/src/mp4mux.rs` lines 368-480 → `blood/edm-media/edm/media/mp4mux.blood`. Write: `read_inputs`, `write_with_text`, `write_with_text_from`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I2.13** `crates/edm-media/src/mp4mux/cenc.rs` lines 1-102 → `blood/edm-media/edm/media/mp4mux_cenc.blood`. Write: `clear_cbcs`, `offset_in`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I2.14** `crates/edm-media/src/mp4mux/cenc.rs` lines 103-209 → `blood/edm-media/edm/media/mp4mux_cenc.blood`. Write: `protection_of`, `protection`, `padded`. No Rust test found: write one from what the code says.
- [ ] **I2.15** `crates/edm-media/src/mp4mux/cenc.rs` lines 210-296 → `blood/edm-media/edm/media/mp4mux_cenc.blood`. Write: `sample_encryption`, `clear_fragment`. No Rust test found: write one from what the code says.
- [ ] **I2.16** `crates/edm-media/src/mp4mux/cenc.rs` lines 297-378 → `blood/edm-media/edm/media/mp4mux_cenc.blood`. Write: `clear_samples`, `clear_run`. No Rust test found: write one from what the code says.
- [ ] **I2.17** `crates/edm-media/src/mp4mux/in_place.rs` lines 1-89 → `blood/edm-media/edm/media/mp4mux_in_place.blood`. Write: `joining_mark`. Tests: `a_join_written_into_its_picture_holds_the_disk_under_1_3_times_the_file` in `crates/edm-media/src/mp4mux/in_place/tests.rs`, `with_no_room_or_nothing_to_join_into_nothing_is_changed` in `crates/edm-media/src/mp4mux/in_place/tests.rs`.
- [ ] **I2.18** `crates/edm-media/src/mp4mux/in_place.rs` lines 90-200 → `blood/edm-media/edm/media/mp4mux_in_place.blood`. Write: `join_in_place`, `largest_mp4`. Uses: files. Tests: `a_join_written_into_its_picture_holds_the_disk_under_1_3_times_the_file` in `crates/edm-media/src/mp4mux/in_place/tests.rs`, `with_no_room_or_nothing_to_join_into_nothing_is_changed` in `crates/edm-media/src/mp4mux/in_place/tests.rs`.
- [ ] **I2.19** `crates/edm-media/src/mp4mux/in_place.rs` lines 201-318 → `blood/edm-media/edm/media/mp4mux_in_place.blood`. Write: `host_boxes`, `crosses`, `brands`, `shortened_inputs`, `copy_order`. No Rust test found: write one from what the code says.
- [ ] **I2.20** `crates/edm-media/src/mp4mux/in_place.rs` lines 319-382 → `blood/edm-media/edm/media/mp4mux_in_place.blood`. Write: `land`, `bytes_of`, `tables`. Tests: `a_fragmented_picture_and_a_plain_sound_join_sample_for_sample` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I2.21** `crates/edm-media/src/mp4mux/in_place.rs` lines 383-458 → `blood/edm-media/edm/media/mp4mux_in_place.blood`. Write: `write_into`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **I2.22** `crates/edm-media/src/mp4mux/runs.rs` lines 1-76 → `blood/edm-media/edm/media/mp4mux_runs.blood`. Write: `handler`, `entries_of`, `nanos`, `ticks`, `empty_like`. Tests: `show_times_come_from_the_tables_and_the_edit_list` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `inputs_that_say_when_they_start_line_up_at_zero` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`.
- [ ] **I2.23** `crates/edm-media/src/mp4mux/runs.rs` lines 77-139 → `blood/edm-media/edm/media/mp4mux_runs.blood`. Write: `merge`. No Rust test found: write one from what the code says.
- [ ] **I2.24** `crates/edm-media/src/mp4mux/runs.rs` lines 140-205 → `blood/edm-media/edm/media/mp4mux_runs.blood`. Write: `append`. No Rust test found: write one from what the code says.
- [ ] **I2.25** `crates/edm-media/src/mp4mux/testing.rs` lines 1-83 → `blood/edm-media/edm/media/mp4mux_testing.blood`. Write: `moov_of`, `stsd`, `empty_stbl`, `fragmented`. Tests: `a_fragmented_picture_and_a_plain_sound_join_sample_for_sample` in `crates/edm-media/src/mp4mux/tests.rs`, `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`, `a_cut_plays_the_part_alone_by_each_tracks_edit_list` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I2.26** `crates/edm-media/src/mp4mux/testing.rs` lines 84-175 → `blood/edm-media/edm/media/mp4mux_testing.blood`. Write: `fragmented_from`. Name already in Blood, compare: `plain`. Uses: files. Tests: `a_cut_plays_the_part_alone_by_each_tracks_edit_list` in `crates/edm-media/src/mp4mux/tests.rs`, `a_fragmented_picture_and_a_plain_sound_join_sample_for_sample` in `crates/edm-media/src/mp4mux/tests.rs`, `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I2.27** `crates/edm-media/src/mp4mux/testing.rs` lines 176-237 → `blood/edm-media/edm/media/mp4mux_testing.blood`. Write: `samples_in`. Name already in Blood, compare: `read_back`. Uses: files. Tests: `a_fragmented_picture_and_a_plain_sound_join_sample_for_sample` in `crates/edm-media/src/mp4mux/tests.rs`, `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`, `a_cut_plays_the_part_alone_by_each_tracks_edit_list` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I2.28** `crates/edm-media/src/mp4mux/text.rs` lines 1-109 → `blood/edm-media/edm/media/mp4mux_text.blood`. Write: `text_track`. No Rust test found: write one from what the code says.
- [ ] **I2.29** `crates/edm-media/src/asked.rs` lines 1-77 → `blood/edm-media/edm/media/asked.blood`. Write: `container_of`, `caption_of`, `frame_rate_of`. Name already in Blood, compare: `named`, `format_of`. Tests: `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`, `files_are_written_beside_the_video_by_its_name` in `crates/edm-media/src/subtitles/write/tests.rs`.
- [ ] **I2.30** `crates/edm-media/src/asked.rs` lines 78-132 → `blood/edm-media/edm/media/asked.blood`. Write: `without_format`, `format_number`, `codec_rank`. Name already in Blood, compare: `word`, `speaks`. Tests: `a_language_is_spoken_by_its_regions_and_a_region_by_itself_alone` in `crates/edm-media/src/asked.rs`, `at_one_size_av1_ranks_over_vp9_over_h264` in `crates/edm-media/src/asked.rs`, `a_joined_file_carries_its_title_and_artist` in `crates/edm-media/src/mp4mux/tests.rs`.
- [ ] **I2.31** `crates/edm-media/src/asked.rs` lines 133-151 → `blood/edm-media/edm/media/asked.blood`. Write: `codec_word`, `is_hdr_transfer`. No Rust test found: write one from what the code says.
- [ ] **I2.32** `crates/edm-media/src/sealed.rs` lines 1-91 → `blood/edm-media/edm/media/sealed.blood`. Write: `any`, `blocks`, `clear_nal`. Name already in Blood, compare: `at`, `new`. Tests: `short_units_and_others_are_left_alone` in `crates/edm-media/src/sealed.rs`, `inputs_that_say_when_they_start_line_up_at_zero` in `crates/edm-media/src/mkvmux/from_mp4/tests.rs`, `eac3_frames_are_measured_and_their_shape_read` in `crates/edm-media/src/tsmux/sound/tests.rs`.
- [ ] **I2.33** `crates/edm-media/src/sealed.rs` lines 92-115 → `blood/edm-media/edm/media/sealed.blood`. Write: `clear_adts`, `unescape`. Tests: `emulation_prevention_comes_off` in `crates/edm-media/src/sealed.rs`.
- [ ] **I2.34** `crates/edm-core/src/sandbox.rs` lines 1-119 → `blood/edm-media/edm/media/sandbox.blood`. Write: `run_confined`, `imp_abi_for_tests`, `abi`, `abi_of_kernel`. Uses: C. Tests: `confined_work_opens_no_tcp_connection` in `crates/edm-core/src/sandbox/tests.rs`, `confined_work_reads_and_writes_what_it_was_given_and_no_more` in `crates/edm-core/src/sandbox/tests.rs`, `the_thread_that_asked_is_not_confined_and_a_read_only_folder_is_not_written` in `crates/edm-core/src/sandbox/tests.rs`.
- [ ] **I2.35** `crates/edm-core/src/sandbox.rs` lines 120-234 → `blood/edm-media/edm/media/sandbox.blood`. Write: `confine`. Name already in Blood, compare: `add`. Uses: C. No Rust test found: write one from what the code says.
- [ ] **I2.36** `crates/edm-core/src/sandbox.rs` lines 235-243 → `blood/edm-media/edm/media/sandbox.blood`. Write: `abi_of_kernel`. No Rust test found: write one from what the code says.
- [ ] **I2.37** `crates/edm-core/src/mkvmux.rs` lines 1-56 → `blood/edm-media/edm/media/mkvmux.blood`. Write: `join_async`, `join_with_text_async`, `join_tagged_async`, `join_placed_async`. No Rust test found: write one from what the code says.
- [ ] **I2.38** `crates/edm-core/src/tsmux.rs` lines 1-84 → `blood/edm-media/edm/media/tsmux.blood`. Write: `to_mp4_async`, `to_mp4_from_async`, `to_mp4_with_text_async`, `join_packed_with_text_async`, `join_ts_with_text_async`. No Rust test found: write one from what the code says.
- [ ] **I2.39** `crates/edm-core/src/tsmux.rs` lines 85-118 → `blood/edm-media/edm/media/tsmux.blood`. Write: `join_ts_clear_with_text_async`, `join_packed_async`, `join_ts_async`. No Rust test found: write one from what the code says.
- [ ] **I2.40** (written by hand) Join it to F6: a finished HLS and a finished DASH download, each one playable file

#### Steps of J1. The language

- [ ] **J1.001** The package `blood/edm-js`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **J1.002** `crates/edm-js/src/ast.rs` lines 1-120 → `blood/edm-js/edm/js/ast.blood`. Part 1 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **J1.003** `crates/edm-js/src/ast.rs` lines 121-240 → `blood/edm-js/edm/js/ast.blood`. Part 2 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **J1.004** `crates/edm-js/src/ast.rs` lines 241-360 → `blood/edm-js/edm/js/ast.blood`. Part 3 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **J1.005** `crates/edm-js/src/ast.rs` lines 361-416 → `blood/edm-js/edm/js/ast.blood`. Part 4 of 4 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **J1.006** `crates/edm-js/src/builtins.rs` lines 1-73 → `blood/edm-js/edm/js/builtins.blood`. Write: `arg`, `method`, `symbol_method`, `getter`, `constructor`. Tests: `the_language_edm_meets_is_read` in `crates/edm-js/src/parser.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `promises` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.007** `crates/edm-js/src/builtins.rs` lines 74-160 → `blood/edm-js/edm/js/builtins.blood`. Write: `global`, `own_data`, `with_data`, `int_arg`. Name already in Blood, compare: `fill`. Tests: `arrays` in `crates/edm-js/tests/builtins.rs`, `patterns_of_the_regexp_object` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.008** `crates/edm-js/src/builtins.rs` lines 161-263 → `blood/edm-js/edm/js/builtins.blood`. Write: `parse_int`, `parse_float`, `uri_malformed`. No Rust test found: write one from what the code says.
- [ ] **J1.009** `crates/edm-js/src/builtins.rs` lines 264-357 → `blood/edm-js/edm/js/builtins.blood`. Write: `escape`, `unescape`. Name already in Blood, compare: `encode`, `decode`, `t`. Tests: `global_functions` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.010** `crates/edm-js/src/builtins/array.rs` lines 1-109 → `blood/edm-js/edm/js/builtins_array.blood`. Write: `install`, `install_array`. No Rust test found: write one from what the code says.
- [ ] **J1.011** `crates/edm-js/src/builtins/array.rs` lines 110-224 → `blood/edm-js/edm/js/builtins_array.blood`. Write: `install_cutting`. No Rust test found: write one from what the code says.
- [ ] **J1.012** `crates/edm-js/src/builtins/array.rs` lines 225-356 → `blood/edm-js/edm/js/builtins_array.blood`. Write: `install_searching`. No Rust test found: write one from what the code says.
- [ ] **J1.013** `crates/edm-js/src/builtins/array.rs` lines 357-477 → `blood/edm-js/edm/js/builtins_array.blood`. Write: `install_callbacks`, `with_items`. Name already in Blood, compare: `length`. Tests: `the_language_edm_meets_is_read` in `crates/edm-js/src/parser.rs`, `arrays` in `crates/edm-js/tests/builtins.rs`, `strings` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.014** `crates/edm-js/src/builtins/array.rs` lines 478-577 → `blood/edm-js/edm/js/builtins_array.blood`. Write: `items_of`, `write_back`, `reduce`, `flatten`. Name already in Blood, compare: `each`. Tests: `arrays` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`, `the_built_in_objects` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.015** `crates/edm-js/src/builtins/array.rs` lines 578-655 → `blood/edm-js/edm/js/builtins_array.blood`. Write: `sort`, `merge_sort`. Tests: `arrays` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`, `the_built_in_objects` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.016** `crates/edm-js/src/builtins/collections.rs` lines 1-120 → `blood/edm-js/edm/js/builtins_collections.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `install`. No Rust test found: write one from what the code says.
- [ ] **J1.017** `crates/edm-js/src/builtins/collections.rs` lines 121-162 → `blood/edm-js/edm/js/builtins_collections.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `install`. No Rust test found: write one from what the code says.
- [ ] **J1.018** `crates/edm-js/src/builtins/collections.rs` lines 163-235 → `blood/edm-js/edm/js/builtins_collections.blood`. Write: `normal_key`, `make`, `with`, `iterator`. Tests: `symbols` in `crates/edm-js/tests/builtins.rs`, `iterators` in `crates/edm-js/tests/builtins.rs`, `global_functions` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.019** `crates/edm-js/src/builtins/date.rs` lines 1-114 → `blood/edm-js/edm/js/builtins_date.blood`. Write: `install`. No Rust test found: write one from what the code says.
- [ ] **J1.020** `crates/edm-js/src/builtins/date.rs` lines 115-229 → `blood/edm-js/edm/js/builtins_date.blood`. Write: `install_getters`, `install_setters`, `time`, `set_time`, `set_field`. Tests: `a_program_that_fills_the_memory_is_stopped` in `crates/edm-js/tests/hostile.rs`, `a_program_that_runs_too_long_is_stopped` in `crates/edm-js/tests/language.rs`, `a_real_script_is_read_whole` in `crates/edm-js/tests/real_scripts.rs`.
- [ ] **J1.021** `crates/edm-js/src/builtins/date.rs` lines 230-311 → `blood/edm-js/edm/js/builtins_date.blood`. Write: `from_parts`, `clip`, `days_from_civil`, `make_time`. Name already in Blood, compare: `parts`. No Rust test found: write one from what the code says.
- [ ] **J1.022** `crates/edm-js/src/builtins/date.rs` lines 312-372 → `blood/edm-js/edm/js/builtins_date.blood`. Write: `format_date`. Name already in Blood, compare: `parse`. Tests: `what_is_not_the_language_is_refused_with_its_line` in `crates/edm-js/src/parser.rs`, `a_line_end_is_a_semicolon_where_the_language_says` in `crates/edm-js/src/parser.rs`, `a_pattern_and_a_division_are_told_apart` in `crates/edm-js/src/parser.rs`.
- [ ] **J1.023** `crates/edm-js/src/builtins/generator.rs` lines 1-28 → `blood/edm-js/edm/js/builtins_generator.blood`. Write: `install`. Name already in Blood, compare: `start`. No Rust test found: write one from what the code says.
- [ ] **J1.024** `crates/edm-js/src/builtins/iterator.rs` lines 1-42 → `blood/edm-js/edm/js/builtins_iterator.blood`. Write: `install`, `result`. No Rust test found: write one from what the code says.
- [ ] **J1.025** `crates/edm-js/src/builtins/iterator.rs` lines 43-181 → `blood/edm-js/edm/js/builtins_iterator.blood`. Name already in Blood, compare: `step`. No Rust test found: write one from what the code says.
- [ ] **J1.026** `crates/edm-js/src/builtins/json.rs` lines 1-105 → `blood/edm-js/edm/js/builtins_json.blood`. Write: `install`, `revive`, `space`, `fail`. Name already in Blood, compare: `word`. No Rust test found: write one from what the code says.
- [ ] **J1.027** `crates/edm-js/src/builtins/json.rs` lines 106-193 → `blood/edm-js/edm/js/builtins_json.blood`. Write: `value`. Tests: `a_pattern_and_a_division_are_told_apart` in `crates/edm-js/src/parser.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `symbols` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.028** `crates/edm-js/src/builtins/json.rs` lines 194-245 → `blood/edm-js/edm/js/builtins_json.blood`. Write: `string`. Tests: `dates` in `crates/edm-js/tests/builtins.rs`, `errors` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.029** `crates/edm-js/src/builtins/json.rs` lines 246-369 → `blood/edm-js/edm/js/builtins_json.blood`. Write: `value`. Tests: `a_pattern_and_a_division_are_told_apart` in `crates/edm-js/src/parser.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `symbols` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.030** `crates/edm-js/src/builtins/json.rs` lines 370-396 → `blood/edm-js/edm/js/builtins_json.blood`. Write: `newline`, `quote`. No Rust test found: write one from what the code says.
- [ ] **J1.031** `crates/edm-js/src/builtins/number.rs` lines 1-118 → `blood/edm-js/edm/js/builtins_number.blood`. Write: `install`, `install_number`, `to_fixed`. No Rust test found: write one from what the code says.
- [ ] **J1.032** `crates/edm-js/src/builtins/number.rs` lines 119-205 → `blood/edm-js/edm/js/builtins_number.blood`. Write: `install_number_methods`. No Rust test found: write one from what the code says.
- [ ] **J1.033** `crates/edm-js/src/builtins/number.rs` lines 206-334 → `blood/edm-js/edm/js/builtins_number.blood`. Write: `install_math`. No Rust test found: write one from what the code says.
- [ ] **J1.034** `crates/edm-js/src/builtins/number.rs` lines 335-445 → `blood/edm-js/edm/js/builtins_number.blood`. Write: `install_bigint`, `this_number`. No Rust test found: write one from what the code says.
- [ ] **J1.035** `crates/edm-js/src/builtins/number.rs` lines 446-499 → `blood/edm-js/edm/js/builtins_number.blood`. Write: `this_bigint`, `in_radix`. No Rust test found: write one from what the code says.
- [ ] **J1.036** `crates/edm-js/src/builtins/object.rs` lines 1-41 → `blood/edm-js/edm/js/builtins_object.blood`. Write: `install`. No Rust test found: write one from what the code says.
- [ ] **J1.037** `crates/edm-js/src/builtins/object.rs` lines 42-161 → `blood/edm-js/edm/js/builtins_object.blood`. Write: `install_object`. No Rust test found: write one from what the code says.
- [ ] **J1.038** `crates/edm-js/src/builtins/object.rs` lines 162-278 → `blood/edm-js/edm/js/builtins_object.blood`. Write: `install_object_checks`. No Rust test found: write one from what the code says.
- [ ] **J1.039** `crates/edm-js/src/builtins/object.rs` lines 279-384 → `blood/edm-js/edm/js/builtins_object.blood`. Write: `install_object_prototype`. No Rust test found: write one from what the code says.
- [ ] **J1.040** `crates/edm-js/src/builtins/object.rs` lines 385-476 → `blood/edm-js/edm/js/builtins_object.blood`. Write: `make_error`, `this_symbol`, `this_bool`, `object_to_string`, `string_keys`. No Rust test found: write one from what the code says.
- [ ] **J1.041** `crates/edm-js/src/builtins/object.rs` lines 477-596 → `blood/edm-js/edm/js/builtins_object.blood`. Write: `lock`, `descriptor`, `define_property`, `define_properties`. No Rust test found: write one from what the code says.
- [ ] **J1.042** `crates/edm-js/src/builtins/object.rs` lines 597-637 → `blood/edm-js/edm/js/builtins_object.blood`. Write: `list_of`, `key_words`. Name already in Blood, compare: `t`. No Rust test found: write one from what the code says.
- [ ] **J1.043** `crates/edm-js/src/builtins/object/errors.rs` lines 1-120 → `blood/edm-js/edm/js/builtins_object_errors.blood`. Write: `install_errors`, `make_aggregate_error`, `install_boolean`. No Rust test found: write one from what the code says.
- [ ] **J1.044** `crates/edm-js/src/builtins/object/function.rs` lines 1-120 → `blood/edm-js/edm/js/builtins_object_function.blood`. Write: `install_function`. No Rust test found: write one from what the code says.
- [ ] **J1.045** `crates/edm-js/src/builtins/object/function.rs` lines 121-224 → `blood/edm-js/edm/js/builtins_object_function.blood`. Write: `install_symbol`. No Rust test found: write one from what the code says.
- [ ] **J1.046** `crates/edm-js/src/builtins/object/reflect.rs` lines 1-112 → `blood/edm-js/edm/js/builtins_object_reflect.blood`. Write: `install_reflect`. No Rust test found: write one from what the code says.
- [ ] **J1.047** `crates/edm-js/src/builtins/promise.rs` lines 1-135 → `blood/edm-js/edm/js/builtins_promise.blood`. Write: `install`, `this_promise`, `new_promise`, `resolved`. No Rust test found: write one from what the code says.
- [ ] **J1.048** `crates/edm-js/src/builtins/promise.rs` lines 136-229 → `blood/edm-js/edm/js/builtins_promise.blood`. Write: `rejected`, `resolvers`, `pending`, `resolve`, `reject`. Tests: `promises` in `crates/edm-js/tests/builtins.rs`, `promises_and_await` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.049** `crates/edm-js/src/builtins/promise.rs` lines 230-346 → `blood/edm-js/edm/js/builtins_promise.blood`. Write: `settle`, `queue`, `then`, `settled_value`. Tests: `promises` in `crates/edm-js/tests/builtins.rs`, `promises_and_await` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.050** `crates/edm-js/src/builtins/promise.rs` lines 347-460 → `blood/edm-js/edm/js/builtins_promise.blood`. Write: `all_rejected`, `combine`, `collected`. No Rust test found: write one from what the code says.
- [ ] **J1.051** `crates/edm-js/src/builtins/proxy.rs` lines 1-102 → `blood/edm-js/edm/js/builtins_proxy.blood`. Write: `install`, `trap`, `get`. Name already in Blood, compare: `set`, `has`. No Rust test found: write one from what the code says.
- [ ] **J1.052** `crates/edm-js/src/builtins/proxy.rs` lines 103-144 → `blood/edm-js/edm/js/builtins_proxy.blood`. Write: `construct`. Name already in Blood, compare: `apply`. Tests: `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `functions` in `crates/edm-js/tests/builtins.rs`, `proxies` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.053** `crates/edm-js/src/builtins/regexp.rs` lines 1-128 → `blood/edm-js/edm/js/builtins_regexp.blood`. Write: `install`. No Rust test found: write one from what the code says.
- [ ] **J1.054** `crates/edm-js/src/builtins/regexp.rs` lines 129-183 → `blood/edm-js/edm/js/builtins_regexp.blood`. Write: `this_pattern`, `make`, `is_pattern`, `coerce`. Name already in Blood, compare: `flag_of`. Tests: `global_functions` in `crates/edm-js/tests/builtins.rs`, `classes_and_functions_of_today` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.055** `crates/edm-js/src/builtins/regexp.rs` lines 184-287 → `blood/edm-js/edm/js/builtins_regexp.blood`. Write: `copy`, `exec`, `match_all_or_first`. Tests: `patterns_of_the_regexp_object` in `crates/edm-js/tests/builtins.rs`, `scripts_that_once_panicked_answer_as_a_browser_does` in `crates/edm-js/tests/builtins.rs`, `patterns` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.056** `crates/edm-js/src/builtins/regexp.rs` lines 288-347 → `blood/edm-js/edm/js/builtins_regexp.blood`. Name already in Blood, compare: `split`. Tests: `strings` in `crates/edm-js/tests/builtins.rs`, `symbols` in `crates/edm-js/tests/builtins.rs`, `the_built_in_objects` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.057** `crates/edm-js/src/builtins/regexp.rs` lines 348-425 → `blood/edm-js/edm/js/builtins_regexp.blood`. Write: `replace`. Tests: `strings` in `crates/edm-js/tests/builtins.rs`, `symbols` in `crates/edm-js/tests/builtins.rs`, `the_built_in_objects` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.058** `crates/edm-js/src/builtins/regexp.rs` lines 426-510 → `blood/edm-js/edm/js/builtins_regexp.blood`. Write: `expand`. No Rust test found: write one from what the code says.
- [ ] **J1.059** `crates/edm-js/src/builtins/string.rs` lines 1-92 → `blood/edm-js/edm/js/builtins_string.blood`. Write: `install`, `install_string`. No Rust test found: write one from what the code says.
- [ ] **J1.060** `crates/edm-js/src/builtins/string.rs` lines 93-202 → `blood/edm-js/edm/js/builtins_string.blood`. Write: `install_finding`. No Rust test found: write one from what the code says.
- [ ] **J1.061** `crates/edm-js/src/builtins/string.rs` lines 203-311 → `blood/edm-js/edm/js/builtins_string.blood`. Write: `install_shaping`. No Rust test found: write one from what the code says.
- [ ] **J1.062** `crates/edm-js/src/builtins/string.rs` lines 312-422 → `blood/edm-js/edm/js/builtins_string.blood`. Write: `install_patterns`. No Rust test found: write one from what the code says.
- [ ] **J1.063** `crates/edm-js/src/builtins/string.rs` lines 423-476 → `blood/edm-js/edm/js/builtins_string.blood`. Write: `this_str`, `this_text`, `not_pattern`, `map_case`. Name already in Blood, compare: `find`. Tests: `patterns_match_as_the_language_matches` in `crates/edm-js/src/regexp.rs`, `arrays` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.064** `crates/edm-js/src/builtins/string.rs` lines 477-564 → `blood/edm-js/edm/js/builtins_string.blood`. Write: `pad`, `replace_plain`. Name already in Blood, compare: `is_space`, `trim`. Tests: `strings` in `crates/edm-js/tests/builtins.rs`, `the_built_in_objects` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.065** `crates/edm-js/src/builtins/typed.rs` lines 1-91 → `blood/edm-js/edm/js/builtins_typed.blood`. Write: `install`, `install_array_buffer`. No Rust test found: write one from what the code says.
- [ ] **J1.066** `crates/edm-js/src/builtins/typed.rs` lines 92-170 → `blood/edm-js/edm/js/builtins_typed.blood`. Write: `install_typed_reading`. No Rust test found: write one from what the code says.
- [ ] **J1.067** `crates/edm-js/src/builtins/typed.rs` lines 171-284 → `blood/edm-js/edm/js/builtins_typed.blood`. Write: `install_typed_methods`. No Rust test found: write one from what the code says.
- [ ] **J1.068** `crates/edm-js/src/builtins/typed.rs` lines 285-366 → `blood/edm-js/edm/js/builtins_typed.blood`. Write: `install_typed_kinds`, `of_values`. Name already in Blood, compare: `view`, `typed`. No Rust test found: write one from what the code says.
- [ ] **J1.069** `crates/edm-js/src/builtins/typed.rs` lines 367-443 → `blood/edm-js/edm/js/builtins_typed.blood`. Write: `make`. Tests: `global_functions` in `crates/edm-js/tests/builtins.rs`, `classes_and_functions_of_today` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.070** `crates/edm-js/src/builtins/typed.rs` lines 444-552 → `blood/edm-js/edm/js/builtins_typed.blood`. Write: `install_data_view`. No Rust test found: write one from what the code says.
- [ ] **J1.071** `crates/edm-js/src/builtins/typed.rs` lines 553-605 → `blood/edm-js/edm/js/builtins_typed.blood`. Write: `dv_bytes`, `dv_get`, `dv_set`. No Rust test found: write one from what the code says.
- [ ] **J1.072** `crates/edm-js/src/interp.rs` lines 1-156 → `blood/edm-js/edm/js/interp.blood`. Write: `values`. Name already in Blood, compare: `new`. Tests: `arrays` in `crates/edm-js/tests/builtins.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.073** `crates/edm-js/src/interp.rs` lines 157-229 → `blood/edm-js/edm/js/interp.blood`. Write: `run_jobs`, `error_of`, `type_error`, `range_error`. Name already in Blood, compare: `run`. No Rust test found: write one from what the code says.
- [ ] **J1.074** `crates/edm-js/src/interp.rs` lines 230-277 → `blood/edm-js/edm/js/interp.blood`. Write: `reference_error`, `syntax_error`, `in_time`, `room`. Name already in Blood, compare: `step`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **J1.075** `crates/edm-js/src/interp.rs` lines 278-326 → `blood/edm-js/edm/js/interp.blood`. Write: `room_to_say`, `not_too_deep`, `append`, `room_for_values`, `count_made`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **J1.076** `crates/edm-js/src/interp.rs` lines 327-402 → `blood/edm-js/edm/js/interp.blood`. Write: `scope_in`, `declare_var`, `lookup`. Name already in Blood, compare: `declare`, `find`. Tests: `patterns_match_as_the_language_matches` in `crates/edm-js/src/regexp.rs`, `arrays` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.077** `crates/edm-js/src/interp.rs` lines 403-431 → `blood/edm-js/edm/js/interp.blood`. Write: `assign_name`. No Rust test found: write one from what the code says.
- [ ] **J1.078** `crates/edm-js/src/interp.rs` lines 432-560 → `blood/edm-js/edm/js/interp.blood`. Write: `looped`. No Rust test found: write one from what the code says.
- [ ] **J1.079** `crates/edm-js/src/interp.rs` lines 561-599 → `blood/edm-js/edm/js/interp.blood`. Write: `switched`. No Rust test found: write one from what the code says.
- [ ] **J1.080** `crates/edm-js/src/interp/bind.rs` lines 1-116 → `blood/edm-js/edm/js/interp_bind.blood`. Write: `bind`. Tests: `functions` in `crates/edm-js/tests/builtins.rs`, `nesting_does_not_run_out_of_stack` in `crates/edm-js/tests/hostile.rs`, `objects_prototypes_and_this` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.081** `crates/edm-js/src/interp/bind.rs` lines 117-210 → `blood/edm-js/edm/js/interp_bind.blood`. Write: `iterate`, `array_iterator`, `code_points`. No Rust test found: write one from what the code says.
- [ ] **J1.082** `crates/edm-js/src/interp/call.rs` lines 1-97 → `blood/edm-js/edm/js/interp_call.blood`. Write: `make_function`, `set_home`. No Rust test found: write one from what the code says.
- [ ] **J1.083** `crates/edm-js/src/interp/call.rs` lines 98-210 → `blood/edm-js/edm/js/interp_call.blood`. Write: `call`, `call_script`. Tests: `a_line_end_is_a_semicolon_where_the_language_says` in `crates/edm-js/src/parser.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `functions` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.084** `crates/edm-js/src/interp/call.rs` lines 211-270 → `blood/edm-js/edm/js/interp_call.blood`. Write: `run_body`. No Rust test found: write one from what the code says.
- [ ] **J1.085** `crates/edm-js/src/interp/call.rs` lines 271-375 → `blood/edm-js/edm/js/interp_call.blood`. Write: `construct`, `prototype_for`. Tests: `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `proxies` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.086** `crates/edm-js/src/interp/call.rs` lines 376-429 → `blood/edm-js/edm/js/interp_call.blood`. Write: `super_call`, `super_get`, `await_value`. No Rust test found: write one from what the code says.
- [ ] **J1.087** `crates/edm-js/src/interp/call.rs` lines 430-534 → `blood/edm-js/edm/js/interp_call.blood`. Write: `make_class`. No Rust test found: write one from what the code says.
- [ ] **J1.088** `crates/edm-js/src/interp/call.rs` lines 535-651 → `blood/edm-js/edm/js/interp_call.blood`. Write: `class_parents`, `class_methods`, `init_fields`. No Rust test found: write one from what the code says.
- [ ] **J1.089** `crates/edm-js/src/interp/call.rs` lines 652-704 → `blood/edm-js/edm/js/interp_call.blood`. Write: `function_source`, `native`. No Rust test found: write one from what the code says.
- [ ] **J1.090** `crates/edm-js/src/interp/eval.rs` lines 1-30 → `blood/edm-js/edm/js/interp_eval.blood`. Write: `eval_named`. No Rust test found: write one from what the code says.
- [ ] **J1.091** `crates/edm-js/src/interp/eval.rs` lines 31-180 → `blood/edm-js/edm/js/interp_eval.blood`. Write: `eval`. Tests: `global_functions` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.092** `crates/edm-js/src/interp/eval.rs` lines 181-296 → `blood/edm-js/edm/js/interp_eval.blood`. Write: `find_local`, `this_value`, `chain`, `chain_part`, `chain_callee`. No Rust test found: write one from what the code says.
- [ ] **J1.093** `crates/edm-js/src/interp/eval.rs` lines 297-408 → `blood/edm-js/edm/js/interp_eval.blood`. Write: `callee`, `member_key`, `arguments`, `object_literal`, `copy_own`. Tests: `functions` in `crates/edm-js/tests/builtins.rs`, `scopes_closures_and_hoisting` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.094** `crates/edm-js/src/interp/eval.rs` lines 409-529 → `blood/edm-js/edm/js/interp_eval.blood`. Write: `prop_key`, `unary`, `assignment`, `read_place`. No Rust test found: write one from what the code says.
- [ ] **J1.095** `crates/edm-js/src/interp/eval.rs` lines 530-570 → `blood/edm-js/edm/js/interp_eval.blood`. Write: `assign_to`, `key_text`, `array`. No Rust test found: write one from what the code says.
- [ ] **J1.096** `crates/edm-js/src/interp/exec.rs` lines 1-108 → `blood/edm-js/edm/js/interp_exec.blood`. Write: `hoist`, `exec_all`, `block`, `assign_outer_var`. No Rust test found: write one from what the code says.
- [ ] **J1.097** `crates/edm-js/src/interp/exec.rs` lines 109-201 → `blood/edm-js/edm/js/interp_exec.blood`. Write: `exec`, `labeled`. Tests: `patterns_of_the_regexp_object` in `crates/edm-js/tests/builtins.rs`, `scripts_that_once_panicked_answer_as_a_browser_does` in `crates/edm-js/tests/builtins.rs`, `patterns` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.098** `crates/edm-js/src/interp/exec.rs` lines 202-232 → `blood/edm-js/edm/js/interp_exec.blood`. Write: `try_statement`. No Rust test found: write one from what the code says.
- [ ] **J1.099** `crates/edm-js/src/interp/names.rs` lines 1-122 → `blood/edm-js/edm/js/interp_names.blood`. Write: `var_names`, `pattern_names`, `pattern_expr`. Name already in Blood, compare: `pattern_name`. No Rust test found: write one from what the code says.
- [ ] **J1.100** `crates/edm-js/src/interp/names.rs` lines 123-200 → `blood/edm-js/edm/js/interp_names.blood`. Write: `describe`, `names_arguments`, `in_stmt`, `in_pattern`, `in_args`. No Rust test found: write one from what the code says.
- [ ] **J1.101** `crates/edm-js/src/interp/names.rs` lines 201-237 → `blood/edm-js/edm/js/interp_names.blood`. Write: `in_expr`, `in_key`. No Rust test found: write one from what the code says.
- [ ] **J1.102** `crates/edm-js/src/interp/ops.rs` lines 1-118 → `blood/edm-js/edm/js/interp_ops.blood`. Write: `to_primitive`, `to_number`, `to_numeric`, `to_text`, `to_rust_string`. Tests: `promises_and_await` in `crates/edm-js/tests/language.rs`, `a_program_that_runs_too_long_is_stopped` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.103** `crates/edm-js/src/interp/ops.rs` lines 119-218 → `blood/edm-js/edm/js/interp_ops.blood`. Write: `to_key`, `to_object`, `loose_equals`, `less_than`. No Rust test found: write one from what the code says.
- [ ] **J1.104** `crates/edm-js/src/interp/ops.rs` lines 219-334 → `blood/edm-js/edm/js/interp_ops.blood`. Write: `binary`, `arithmetic`. No Rust test found: write one from what the code says.
- [ ] **J1.105** `crates/edm-js/src/interp/ops.rs` lines 335-419 → `blood/edm-js/edm/js/interp_ops.blood`. Write: `relation`, `instance_of`, `shifted_up`, `js_rem`, `js_pow`. No Rust test found: write one from what the code says.
- [ ] **J1.106** `crates/edm-js/src/interp/props.rs` lines 1-89 → `blood/edm-js/edm/js/interp_props.blood`. Write: `plain_object`, `has_property`, `get_of`, `proto_of_primitive`, `get`. No Rust test found: write one from what the code says.
- [ ] **J1.107** `crates/edm-js/src/interp/props.rs` lines 90-189 → `blood/edm-js/edm/js/interp_props.blood`. Write: `get_from`, `room_to_grow`. Name already in Blood, compare: `set`. No Rust test found: write one from what the code says.
- [ ] **J1.108** `crates/edm-js/src/interp/props.rs` lines 190-217 → `blood/edm-js/edm/js/interp_props.blood`. Write: `for_in_keys`. No Rust test found: write one from what the code says.
- [ ] **J1.109** `crates/edm-js/src/lexer.rs` lines 1-121 → `blood/edm-js/edm/js/lexer.blood`. Write: `text`, `source`, `error`, `peek`. Name already in Blood, compare: `new`. Tests: `a_slash_is_read_again_as_a_pattern_when_asked` in `crates/edm-js/src/lexer.rs`, `strings_read_their_escapes_as_utf16` in `crates/edm-js/src/lexer.rs`, `strings_read_as_numbers_as_number_reads_them` in `crates/edm-js/src/value.rs`.
- [ ] **J1.110** `crates/edm-js/src/lexer.rs` lines 122-219 → `blood/edm-js/edm/js/lexer.blood`. Write: `char_here`, `skip_space`, `next_token`, `read`. Tests: `a_slash_is_read_again_as_a_pattern_when_asked` in `crates/edm-js/src/lexer.rs`, `a_template_comes_in_pieces` in `crates/edm-js/src/lexer.rs`, `a_line_end_before_a_token_is_told` in `crates/edm-js/src/lexer.rs`.
- [ ] **J1.111** `crates/edm-js/src/lexer.rs` lines 220-272 → `blood/edm-js/edm/js/lexer.blood`. Name already in Blood, compare: `name`. Tests: `errors` in `crates/edm-js/tests/builtins.rs`, `functions` in `crates/edm-js/tests/builtins.rs`, `promises` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.112** `crates/edm-js/src/lexer.rs` lines 273-381 → `blood/edm-js/edm/js/lexer.blood`. Write: `unicode_escape`. Name already in Blood, compare: `number`. Tests: `dates` in `crates/edm-js/tests/builtins.rs`, `json` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.113** `crates/edm-js/src/lexer.rs` lines 382-490 → `blood/edm-js/edm/js/lexer.blood`. Write: `escape`, `string`. Tests: `dates` in `crates/edm-js/tests/builtins.rs`, `errors` in `crates/edm-js/tests/builtins.rs`, `global_functions` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.114** `crates/edm-js/src/lexer.rs` lines 491-608 → `blood/edm-js/edm/js/lexer.blood`. Write: `template_piece`, `pattern_at`, `template_after`, `rewind`. Name already in Blood, compare: `mark`. Tests: `a_slash_is_read_again_as_a_pattern_when_asked` in `crates/edm-js/src/lexer.rs`, `a_template_comes_in_pieces` in `crates/edm-js/src/lexer.rs`.
- [ ] **J1.115** `crates/edm-js/src/lexer.rs` lines 609-643 → `blood/edm-js/edm/js/lexer.blood`. Write: `is_name_start_byte`, `is_name_byte`, `big_in_base`. No Rust test found: write one from what the code says.
- [ ] **J1.116** `crates/edm-js/src/lib.rs` lines 1-71 → `blood/edm-js/edm/js/js.blood`. Write: `evaluate`. Uses: clock. Tests: `a_program_that_lets_go_of_what_it_builds_is_not_stopped` in `crates/edm-js/tests/hostile.rs`, `a_program_that_runs_too_long_is_stopped` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.117** `crates/edm-js/src/number.rs` lines 1-51 → `blood/edm-js/edm/js/number.blood`. Write: `to_string`. Tests: `numbers_read_as_javascript_writes_them` in `crates/edm-js/src/number.rs`.
- [ ] **J1.118** `crates/edm-js/src/object.rs` lines 1-101 → `blood/edm-js/edm/js/object.blood`. Write: `free_all`, `text_holds`, `value_holds`. Name already in Blood, compare: `held`. Tests: `a_program_that_fills_the_memory_is_stopped` in `crates/edm-js/tests/hostile.rs`.
- [ ] **J1.119** `crates/edm-js/src/object.rs` lines 139-215 → `blood/edm-js/edm/js/object.blood`. Write: `borrow`, `borrow_mut`. Name already in Blood, compare: `holds`, `empty`, `new`. Tests: `a_program_that_runs_too_long_is_stopped` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.120** `crates/edm-js/src/object.rs` lines 216-252 → `blood/edm-js/edm/js/object.blood`. Write: `proxied`, `set_proto`, `same`, `is_callable`, `proto`. No Rust test found: write one from what the code says.
- [ ] **J1.121** `crates/edm-js/src/object.rs` lines 253-373 → `blood/edm-js/edm/js/object.blood`. Write: `own`, `set_own`, `set_hidden`, `define`, `delete`. Tests: `the_language_edm_meets_is_read` in `crates/edm-js/src/parser.rs`, `objects_prototypes_and_this` in `crates/edm-js/tests/language.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.122** `crates/edm-js/src/object.rs` lines 374-491 → `blood/edm-js/edm/js/object.blood`. Write: `own_keys`. Name already in Blood, compare: `find`. Tests: `patterns_match_as_the_language_matches` in `crates/edm-js/src/regexp.rs`, `arrays` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.123** `crates/edm-js/src/object.rs` lines 492-619 → `blood/edm-js/edm/js/object.blood`. Write: `size`. Tests: `maps_and_sets` in `crates/edm-js/tests/builtins.rs`, `the_built_in_objects` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.124** `crates/edm-js/src/object.rs` lines 620-683 → `blood/edm-js/edm/js/object.blood`. Write: `data`, `writable`, `get`, `insert`, `remove`. Tests: `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.125** `crates/edm-js/src/object.rs` lines 684-689 → `blood/edm-js/edm/js/object.blood`. Write: `iter`. No Rust test found: write one from what the code says.
- [ ] **J1.126** `crates/edm-js/src/parser.rs` lines 1-148 → `blood/edm-js/edm/js/parser.blood`. Write: `error`, `unexpected`, `link`. Name already in Blood, compare: `parse`, `new`. Tests: `what_is_not_the_language_is_refused_with_its_line` in `crates/edm-js/src/parser.rs`, `a_line_end_is_a_semicolon_where_the_language_says` in `crates/edm-js/src/parser.rs`, `a_pattern_and_a_division_are_told_apart` in `crates/edm-js/src/parser.rs`.
- [ ] **J1.127** `crates/edm-js/src/parser.rs` lines 149-188 → `blood/edm-js/edm/js/parser.blood`. Write: `advance`, `peek`, `is`, `is_word`, `eat`. No Rust test found: write one from what the code says.
- [ ] **J1.128** `crates/edm-js/src/parser.rs` lines 189-234 → `blood/edm-js/edm/js/parser.blood`. Write: `eat_word`, `expect`, `expect_word`, `semicolon`, `identifier`. No Rust test found: write one from what the code says.
- [ ] **J1.129** `crates/edm-js/src/parser.rs` lines 235-294 → `blood/edm-js/edm/js/parser.blood`. Write: `at_identifier`, `key_name`, `begins_strict`, `line_of`. Name already in Blood, compare: `member`. No Rust test found: write one from what the code says.
- [ ] **J1.130** `crates/edm-js/src/parser.rs` lines 295-303 → `blood/edm-js/edm/js/parser.blood`. Write: `lex_error`. No Rust test found: write one from what the code says.
- [ ] **J1.131** `crates/edm-js/src/parser/expression.rs` lines 1-113 → `blood/edm-js/edm/js/parser_expression.blood`. Write: `expression`, `assignment`. Name already in Blood, compare: `restore`. No Rust test found: write one from what the code says.
- [ ] **J1.132** `crates/edm-js/src/parser/expression.rs` lines 114-232 → `blood/edm-js/edm/js/parser_expression.blood`. Write: `arrow_params`, `arrow`, `to_pattern`, `conditional`. No Rust test found: write one from what the code says.
- [ ] **J1.133** `crates/edm-js/src/parser/expression.rs` lines 233-340 → `blood/edm-js/edm/js/parser_expression.blood`. Write: `binary_op`, `binary`, `unary`. No Rust test found: write one from what the code says.
- [ ] **J1.134** `crates/edm-js/src/parser/expression.rs` lines 341-461 → `blood/edm-js/edm/js/parser_expression.blood`. Write: `left_hand`, `inner_expression`, `dot`, `left_hand_calls`, `arguments`. Tests: `functions` in `crates/edm-js/tests/builtins.rs`, `scopes_closures_and_hoisting` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.135** `crates/edm-js/src/parser/expression.rs` lines 462-511 → `blood/edm-js/edm/js/parser_expression.blood`. Write: `primary_or_new`, `template`. No Rust test found: write one from what the code says.
- [ ] **J1.136** `crates/edm-js/src/parser/expression.rs` lines 512-646 → `blood/edm-js/edm/js/parser_expression.blood`. Write: `primary`. No Rust test found: write one from what the code says.
- [ ] **J1.137** `crates/edm-js/src/parser/expression.rs` lines 647-729 → `blood/edm-js/edm/js/parser_expression.blood`. Write: `object`. Tests: `strings` in `crates/edm-js/tests/builtins.rs`, `numbers_and_math` in `crates/edm-js/tests/builtins.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.138** `crates/edm-js/src/parser/statement.rs` lines 1-33 → `blood/edm-js/edm/js/parser_statement.blood`. Write: `statements_until_end`, `block_body`. No Rust test found: write one from what the code says.
- [ ] **J1.139** `crates/edm-js/src/parser/statement.rs` lines 34-177 → `blood/edm-js/edm/js/parser_statement.blood`. Write: `statement`. No Rust test found: write one from what the code says.
- [ ] **J1.140** `crates/edm-js/src/parser/statement.rs` lines 178-279 → `blood/edm-js/edm/js/parser_statement.blood`. Write: `let_declares`, `declarations`, `binding_target`, `binding_element`. No Rust test found: write one from what the code says.
- [ ] **J1.141** `crates/edm-js/src/parser/statement.rs` lines 280-399 → `blood/edm-js/edm/js/parser_statement.blood`. Write: `for_statement`, `try_statement`. No Rust test found: write one from what the code says.
- [ ] **J1.142** `crates/edm-js/src/parser/statement.rs` lines 400-488 → `blood/edm-js/edm/js/parser_statement.blood`. Write: `switch_statement`, `function`, `function_rest`. Tests: `the_language_edm_meets_is_read` in `crates/edm-js/src/parser.rs`, `what_is_not_the_language_is_refused_with_its_line` in `crates/edm-js/src/parser.rs`, `json` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.143** `crates/edm-js/src/parser/statement.rs` lines 489-571 → `blood/edm-js/edm/js/parser_statement.blood`. Write: `class`. Tests: `the_language_edm_meets_is_read` in `crates/edm-js/src/parser.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `errors` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.144** `crates/edm-js/src/parser/statement.rs` lines 572-653 → `blood/edm-js/edm/js/parser_statement.blood`. Write: `property_key`. Name already in Blood, compare: `member`. No Rust test found: write one from what the code says.
- [ ] **J1.145** `crates/edm-js/src/realm.rs` lines 1-120 → `blood/edm-js/edm/js/realm.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `symbol`, `make`. Name already in Blood, compare: `fill`. Tests: `arrays` in `crates/edm-js/tests/builtins.rs`, `symbols` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.146** `crates/edm-js/src/realm.rs` lines 121-179 → `blood/edm-js/edm/js/realm.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `symbol`, `make`. Name already in Blood, compare: `fill`. Tests: `arrays` in `crates/edm-js/tests/builtins.rs`, `symbols` in `crates/edm-js/tests/builtins.rs`, `typed_arrays_and_buffers` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.147** `crates/edm-js/src/regexp.rs` lines 1-120 → `blood/edm-js/edm/js/regexp.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `fold`, `emit`. Name already in Blood, compare: `has`. No Rust test found: write one from what the code says.
- [ ] **J1.148** `crates/edm-js/src/regexp.rs` lines 121-166 → `blood/edm-js/edm/js/regexp.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `fold`, `emit`. Name already in Blood, compare: `has`. No Rust test found: write one from what the code says.
- [ ] **J1.149** `crates/edm-js/src/regexp.rs` lines 167-311 → `blood/edm-js/edm/js/regexp.blood`. Write: `node`. No Rust test found: write one from what the code says.
- [ ] **J1.150** `crates/edm-js/src/regexp.rs` lines 312-422 → `blood/edm-js/edm/js/regexp.blood`. Write: `exec_at`, `word_at`, `same`, `back_ref`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **J1.151** `crates/edm-js/src/regexp.rs` lines 423-561 → `blood/edm-js/edm/js/regexp.blood`. Name already in Blood, compare: `run`. No Rust test found: write one from what the code says.
- [ ] **J1.152** `crates/edm-js/src/regexp/look.rs` lines 1-94 → `blood/edm-js/edm/js/regexp_look.blood`. Write: `sub`, `run_to`. Name already in Blood, compare: `look`. No Rust test found: write one from what the code says.
- [ ] **J1.153** `crates/edm-js/src/regexp/parse.rs` lines 1-66 → `blood/edm-js/edm/js/regexp_parse.blood`. Write: `peek`, `eat`, `alternation`, `sequence`. Name already in Blood, compare: `number`. Tests: `dates` in `crates/edm-js/tests/builtins.rs`, `json` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.154** `crates/edm-js/src/regexp/parse.rs` lines 67-144 → `blood/edm-js/edm/js/regexp_parse.blood`. Write: `quantified`, `atom`, `literal`. No Rust test found: write one from what the code says.
- [ ] **J1.155** `crates/edm-js/src/regexp/parse.rs` lines 145-234 → `blood/edm-js/edm/js/regexp_parse.blood`. Write: `group`, `class`. Tests: `the_language_edm_meets_is_read` in `crates/edm-js/src/parser.rs`, `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`, `errors` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.156** `crates/edm-js/src/regexp/parse.rs` lines 235-286 → `blood/edm-js/edm/js/regexp_parse.blood`. Write: `class_atom`. Name already in Blood, compare: `hex`. No Rust test found: write one from what the code says.
- [ ] **J1.157** `crates/edm-js/src/regexp/parse.rs` lines 287-376 → `blood/edm-js/edm/js/regexp_parse.blood`. Write: `escape`. Tests: `global_functions` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.158** `crates/edm-js/src/stack.rs` lines 1-32 → `blood/edm-js/edm/js/stack.blood`. Write: `measure`, `low`, `here`. Tests: `a_real_script_is_read_whole` in `crates/edm-js/tests/real_scripts.rs`.
- [ ] **J1.159** `crates/edm-js/src/typed.rs` lines 1-94 → `blood/edm-js/edm/js/typed.blood`. Write: `size`, `get`. Name already in Blood, compare: `set`. Tests: `maps_and_sets` in `crates/edm-js/tests/builtins.rs`, `the_built_in_objects` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.160** `crates/edm-js/src/value.rs` lines 1-92 → `blood/edm-js/edm/js/value.blood`. Write: `str`, `type_of`, `truthy`, `is_nullish`, `as_object`. Tests: `objects_and_reflection` in `crates/edm-js/tests/builtins.rs`.
- [ ] **J1.161** `crates/edm-js/src/value.rs` lines 93-164 → `blood/edm-js/edm/js/value.blood`. Write: `strict_equals`, `same_value_zero`, `str`, `index`, `as_index`. Tests: `strings` in `crates/edm-js/tests/builtins.rs`, `patterns_of_the_regexp_object` in `crates/edm-js/tests/builtins.rs`, `patterns` in `crates/edm-js/tests/language.rs`.
- [ ] **J1.162** `crates/edm-js/src/value.rs` lines 165-245 → `blood/edm-js/edm/js/value.blood`. Write: `to_value`, `index_of`, `string_to_number`, `to_int32`, `to_uint32`. Tests: `whole_numbers_wrap_as_the_bit_operators_wrap_them` in `crates/edm-js/src/value.rs`, `strings_read_as_numbers_as_number_reads_them` in `crates/edm-js/src/value.rs`, `only_a_canonical_index_is_an_index` in `crates/edm-js/src/value.rs`.
- [ ] **J1.163** `crates/edm-js/src/value.rs` lines 246-267 → `blood/edm-js/edm/js/value.blood`. Write: `to_integer`, `relative_index`. No Rust test found: write one from what the code says.

#### Steps of J2. Proxy scripts

- [ ] **J2.01** `crates/edm-net/src/pac.rs` lines 1-117 → `blood/edm-net/edm/net/pac.blood`. Write: `parse_result`, `sh_exp_match`, `go`, `dns_domain_is`, `is_plain_host_name`. Tests: `the_helpers_answer_as_a_script_expects` in `crates/edm-net/src/pac/tests.rs`, `answers_are_read_in_order_with_their_kinds` in `crates/edm-net/src/pac/tests.rs`, `an_answer_that_is_not_one_is_refused` in `crates/edm-net/src/pac/tests.rs`.
- [ ] **J2.02** `crates/edm-net/src/pac.rs` lines 118-232 → `blood/edm-net/edm/net/pac.blood`. Write: `local_host_or_domain_is`, `is_in_net`, `evaluate_here`, `forget_all`. Name already in Blood, compare: `refused`. Tests: `a_kind_is_saved_as_a_word_and_read_back_and_an_unknown_word_is_other` in `crates/edm-net/src/error.rs`, `an_old_sentence_gives_the_kind_its_words_were_matched_for` in `crates/edm-net/src/error.rs`, `a_secure_address_is_not_followed_to_a_plain_one` in `crates/edm-net/src/http_client.rs`.
- [ ] **J2.03** `crates/edm-net/src/pac.rs` lines 233-325 → `blood/edm-net/edm/net/pac.blood`. Write: `site_of`, `refusal`, `way_to`, `first_way`. Uses: network. Tests: `a_certificate_trusted_beside_the_public_roots_is_answered` in `crates/edm-net/src/http_client.rs`, `a_network_error_says_why_not_only_that_it_failed` in `crates/edm-net/src/tests.rs`, `a_redirect_to_a_name_that_resolves_inside_is_refused_and_typed_it_is_not` in `crates/edm-net/src/dns/tests.rs`.
- [ ] **J2.04** `crates/edm-net/src/pac.rs` lines 326-378 → `blood/edm-net/edm/net/pac.blood`. Write: `text_of`. Uses: files, network. Tests: `a_script_is_read_from_the_web_or_a_file_and_one_that_is_none_is_refused` in `crates/edm-net/src/pac/tests.rs`.
- [ ] **J2.05** `crates/edm-net/src/javascript.rs` lines 1-135 → `blood/edm-net/edm/net/javascript.blood`. Write: `set_host`, `host_command`, `in_host`. Name already in Blood, compare: `run`. Uses: a program. No Rust test found: write one from what the code says.

#### Steps of K2. Video pages

- [ ] **K2.01** `crates/edm-core/src/videopage.rs` lines 1-91 → `blood/edm-host/edm/host/videopage.blood`. Write: `is_watch_page`, `finish_dm`. Name already in Blood, compare: `is_page`, `parts_of`. Uses: files. Tests: `streams_that_cannot_be_joined_fail_in_words` in `crates/edm-core/src/videopage/coverage_tests.rs`, `a_missing_file_is_said_in_words` in `crates/edm-core/src/videopage/coverage_tests.rs`, `a_pair_no_mp4_holds_is_saved_as_an_mkv` in `crates/edm-core/src/videopage/coverage_tests.rs`.
- [ ] **K2.02** `crates/edm-core/src/videopage.rs` lines 92-204 → `blood/edm-host/edm/host/videopage.blood`. Write: `finish_edm_tagged`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **K2.03** `crates/edm-core/src/videopage.rs` lines 205-275 → `blood/edm-host/edm/host/videopage.blood`. Write: `is_transport_stream`, `remove_staging`. Name already in Blood, compare: `place`. Uses: files, clock. Tests: `a_made_category_comes_before_the_built_in_kinds_and_stays_one_folder` in `crates/edm-core/src/category/tests.rs`, `a_new_one_answers_a_link` in `crates/edm-core/src/connectors/template/tests.rs`, `a_join_with_no_room_beside_its_tracks_is_written_into_the_picture` in `crates/edm-core/src/download/dash/tests/in_place.rs`.
- [ ] **K2.04** `crates/edm-core/src/videopage/choices.rs` lines 1-127 → `blood/edm-host/edm/host/choices.blood`. Name already in Blood, compare: `choices`. Tests: `renditions_without_codecs_are_listed_by_height` in `crates/edm-core/src/videopage/tests.rs`, `the_list_offers_mp4_where_there_is_one_as_youtube_lists_webm_bigger` in `crates/edm-core/src/videopage/tests.rs`, `sizes_too_big_to_add_are_no_panic` in `crates/edm-core/src/videopage/tests.rs`.
- [ ] **K2.05** `crates/edm-core/src/videopage/choices.rs` lines 128-229 → `blood/edm-host/edm/host/choices.blood`. Write: `choice_of`, `audio_choices`, `size_of`, `is`. Name already in Blood, compare: `has`. Tests: `a_server_that_speaks_http2_alone_is_downloaded_whole` in `crates/edm-core/tests/http2_only.rs`.
- [ ] **K2.06** `crates/edm-core/src/videopage/choices.rs` lines 230-322 → `blood/edm-host/edm/host/choices.blood`. Write: `of_player_format`, `with_format`, `shown_label`, `class_name`. Name already in Blood, compare: `words`. Tests: `with_no_room_beside_them_the_parts_are_joined_into_the_picture` in `crates/edm-core/src/videopage/coverage_tests.rs`, `a_file_address_is_refused` in `crates/edm-core/src/connectors/resolved/tests.rs`, `what_is_no_site_is_refused` in `crates/edm-core/src/connectors/template/tests.rs`.
- [ ] **K2.07** `crates/edm-core/src/videopage/choices.rs` lines 323-396 → `blood/edm-host/edm/host/choices.blood`. Write: `list_choices`, `list_choices_previewed`, `list_from_reading`, `list_choices_fast`. Tests: `off_a_page_is_a_page` in `crates/edm-core/tests/pages.rs`, `the_line_picked_is_fetched_by_its_format_number_else_the_nearest` in `crates/edm-core/tests/youtube_format_match.rs`, `a_page_without_player_data_is_listed_from_dms_own_reading` in `crates/edm-core/tests/youtube_format_match.rs`.
- [ ] **K2.08** `crates/edm-core/src/videopage/fetch.rs` lines 1-156 → `blood/edm-host/edm/host/fetch.blood`. Write: `download_page`. Uses: files, network. Tests: `a_playlist_that_cannot_be_read_says_why` in `crates/edm-core/tests/youtube_cover.rs`, `a_video_is_fetched_joined_and_its_progress_summed` in `crates/edm-core/tests/youtube_cover.rs`, `a_stream_already_fetched_is_not_fetched_again` in `crates/edm-core/tests/youtube_cover.rs`.
- [ ] **K2.09** `crates/edm-core/src/videopage/fetch.rs` lines 157-269 → `blood/edm-host/edm/host/fetch.blood`. Write: `fetch_renewing`, `renewed`, `fetched_any`. Name already in Blood, compare: `new`. Uses: files, network, clock. Tests: `a_refusal_at_the_first_ask_is_not_read_again` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `bytes_fetched_are_told_by_the_engines_ledgers` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`.
- [ ] **K2.10** `crates/edm-core/src/videopage/fetch.rs` lines 270-280 → `blood/edm-host/edm/host/fetch.blood`. Write: `available_at`. Tests: `the_wait_for_a_stream_to_be_served_ends_on_time_or_on_a_cancel` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `a_reading_says_when_its_streams_are_served` in `crates/edm-core/src/videopage/fetch/tests.rs`.
- [ ] **K2.11** `crates/edm-core/src/videopage/fetch.rs` lines 281-396 → `blood/edm-host/edm/host/fetch.blood`. Write: `wait_until_available`. Uses: clock. Tests: `the_wait_for_a_stream_to_be_served_ends_on_time_or_on_a_cancel` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`.
- [ ] **K2.12** `crates/edm-core/src/videopage/fetch.rs` lines 397-511 → `blood/edm-host/edm/host/fetch.blood`. Write: `range_of`, `chunk`, `expired`, `same_streams`. Name already in Blood, compare: `plan`. Uses: network, clock. Tests: `the_same_streams_are_told_by_id_file_and_size` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `a_refusal_at_the_first_ask_is_not_read_again` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `a_chunk_size_is_read_where_given_and_ignored_where_odd` in `crates/edm-core/src/videopage/fetch/tests.rs`.
- [ ] **K2.13** `crates/edm-core/src/videopage/fetch.rs` lines 512-621 → `blood/edm-host/edm/host/fetch.blood`. Write: `live_plan`, `planned`. Tests: `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`, `a_recorded_plan_reads_back_as_it_was_written` in `crates/edm-core/src/plan/tests.rs`, `every_windows_device_name_is_kept_off_and_a_cut_ends_cleanly` in `crates/edm-core/src/probe/tests.rs`.
- [ ] **K2.14** `crates/edm-core/src/videopage/fetch.rs` lines 622-657 → `blood/edm-host/edm/host/fetch.blood`. Write: `unnumbered`. No Rust test found: write one from what the code says.
- [ ] **K2.15** `crates/edm-core/src/videopage/fetch/live.rs` lines 1-56 → `blood/edm-host/edm/host/fetch_live.blood`. Write: `record`. Uses: network. Tests: `a_recorded_plan_reads_back_as_it_was_written` in `crates/edm-core/src/plan/tests.rs`, `a_record_reads_back_as_written_and_is_always_as_long` in `crates/edm-core/src/youtube/framed/record.rs`, `a_file_is_taken_up_only_where_its_record_agrees` in `crates/edm-core/src/youtube/framed/record.rs`.
- [ ] **K2.16** `crates/edm-core/src/videopage/fetch/premiere.rs` lines 1-155 → `blood/edm-host/edm/host/fetch_premiere.blood`. Write: `waits_for_premiere`, `premiere_note`, `unix_now`, `waited`. Name already in Blood, compare: `waiting`. Uses: clock. Tests: `a_premieres_notes_are_known_as_its_and_no_others_are` in `crates/edm-core/src/videopage/fetch/premiere.rs`, `the_time_left_is_said_in_hours_minutes_or_a_moment` in `crates/edm-core/src/videopage/fetch/premiere.rs`, `the_wait_for_a_stream_to_be_served_ends_on_time_or_on_a_cancel` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`.
- [ ] **K2.17** `crates/edm-core/src/videopage/fetch/premiere.rs` lines 156-183 → `blood/edm-host/edm/host/fetch_premiere.blood`. Write: `too_far`. Name already in Blood, compare: `say`. Tests: `one_more_than_a_week_away_is_refused_saying_when` in `crates/edm-core/src/videopage/fetch/premiere.rs`.
- [ ] **K2.18** `crates/edm-core/src/videopage/fetch/streams.rs` lines 1-112 → `blood/edm-host/edm/host/fetch_streams.blood`. Write: `resolve`, `fetch`, `say_named`, `framed_wanted`. Uses: network. Tests: `the_table_of_agents_is_bounded` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`, `a_manifest_of_nothing_fetchable_says_so` in `crates/edm-core/src/dash/tests.rs`.
- [ ] **K2.19** `crates/edm-core/src/videopage/fetch/streams.rs` lines 113-233 → `blood/edm-host/edm/host/fetch_streams.blood`. Write: `join_and_place`, `fetch_stream`, `iso_day`, `cover`. Uses: files, network. Tests: `a_readings_day_is_written_as_tags_write_one` in `crates/edm-core/src/videopage/fetch/tests.rs`, `a_connection_near_its_peers_or_alone_or_in_a_trickle_is_kept` in `crates/edm-core/src/download/ranged/helping.rs`, `a_recorded_plan_reads_back_as_it_was_written` in `crates/edm-core/src/plan/tests.rs`.
- [ ] **K2.20** `crates/edm-core/src/videopage/fetch/streams.rs` lines 234-330 → `blood/edm-host/edm/host/fetch_streams.blood`. Write: `subtitles`, `merge_progress`. Uses: files, network. Tests: `the_same_streams_are_told_by_id_file_and_size` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `the_subtitles_named_are_left_beside_the_video` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `a_streams_retry_is_passed_on_and_its_name_is_not` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`.
- [ ] **K2.21** `crates/edm-core/src/videopage/fetch/streams.rs` lines 331-374 → `blood/edm-host/edm/host/fetch_streams.blood`. Write: `sum`, `interned`. Tests: `the_table_of_agents_is_bounded` in `crates/edm-core/src/videopage/fetch/coverage_tests.rs`, `an_agent_is_kept_once` in `crates/edm-core/src/videopage/fetch/tests.rs`.
- [ ] **K2.22** `crates/edm-core/src/videopage/page_data.rs` lines 1-90 → `blood/edm-host/edm/host/page_data.blood`. Write: `is_watch_page`, `watch_address`, `is_own_watch_page`, `fetch_choices`, `fetch_page`. Tests: `only_watch_pages_are_read_this_way` in `crates/edm-core/src/videopage/page_data/tests.rs`, `a_watch_page_is_told_from_another_page` in `crates/edm-core/tests/videopage_cover.rs`.
- [ ] **K2.23** `crates/edm-core/src/videopage/page_data.rs` lines 91-232 → `blood/edm-host/edm/host/page_data.blood`. Write: `choices_of_player`. Tests: `each_caption_track_is_a_line_after_the_sound` in `crates/edm-core/src/videopage/page_data/tests.rs`, `a_height_at_two_frame_rates_is_two_lines_from_the_pages_own_data` in `crates/edm-core/src/videopage/page_data/tests.rs`, `a_pages_own_data_gives_the_list` in `crates/edm-core/src/videopage/page_data/tests.rs`.
- [ ] **K2.24** `crates/edm-core/src/videopage/page_data.rs` lines 233-261 → `blood/edm-host/edm/host/page_data.blood`. Write: `caption_lines`. No Rust test found: write one from what the code says.
- [ ] **K2.25** `crates/edm-core/src/videopage/playlist.rs` lines 1-113 → `blood/edm-host/edm/host/playlist.blood`. Write: `playlist_of`, `read_playlist`. Tests: `a_flat_playlist_lists_its_videos_by_their_own_addresses` in `crates/edm-core/src/videopage/playlist.rs`, `one_video_or_garbage_is_no_playlist` in `crates/edm-core/src/videopage/playlist.rs`, `a_player_edm_cannot_cut_is_not_run` in `crates/edm-core/tests/youtube_cover.rs`.
- [ ] **K2.26** `crates/edm-core/src/videopage/preview.rs` lines 1-156 → `blood/edm-host/edm/host/preview.blood`. Write: `of_player`, `of_described`, `picture_of`, `picture_format`, `fetch_picture`. Uses: network. Tests: `a_players_card_names_its_title_length_and_a_fitting_picture` in `crates/edm-core/src/videopage/preview.rs`, `a_player_with_no_title_has_no_card_and_small_pictures_give_the_widest` in `crates/edm-core/src/videopage/preview.rs`, `a_described_page_gives_its_card` in `crates/edm-core/src/videopage/preview.rs`.
- [ ] **K2.27** `crates/edm-core/src/videopage/provider.rs` lines 1-40 → `blood/edm-host/edm/host/provider.blood`. Write: `is_list`, `is_live_playlist`, `list_beside`, `video_address`. Name already in Blood, compare: `matches`. Tests: `a_cancel_stops_the_digest_of_a_large_file` in `crates/edm-core/src/checksum/tests.rs`, `three_ends_in_a_minute_is_broken` in `crates/edm-core/src/connectors/registry/tests.rs`, `a_copy_to_another_drive_is_held_to_its_span_and_stops_part_way_on_a_cancel` in `crates/edm-core/src/download/assemble/across.rs`.
- [ ] **K2.28** `crates/edm-core/src/videopage/provider.rs` lines 41-79 → `blood/edm-host/edm/host/provider.blood`. Write: `player`, `read_for_list`, `read`, `playlist`. Name already in Blood, compare: `matches`. Tests: `a_flat_playlist_lists_its_videos_by_their_own_addresses` in `crates/edm-core/src/videopage/playlist.rs`, `one_video_or_garbage_is_no_playlist` in `crates/edm-core/src/videopage/playlist.rs`, `a_players_card_names_its_title_length_and_a_fitting_picture` in `crates/edm-core/src/videopage/preview.rs`.
- [ ] **K2.29** `crates/edm-core/src/videopage/provider.rs` lines 80-103 → `blood/edm-host/edm/host/provider.blood`. Write: `is_list`, `is_live_playlist`, `list_beside`, `video_address`, `player`. Tests: `a_players_card_names_its_title_length_and_a_fitting_picture` in `crates/edm-core/src/videopage/preview.rs`, `a_player_with_no_title_has_no_card_and_small_pictures_give_the_widest` in `crates/edm-core/src/videopage/preview.rs`, `an_encrypted_hls_pair_cut_by_byte_ranges_is_fetched_decrypted_and_joined` in `crates/edm-core/src/download/dash/tests/hls_pairs.rs`.
- [ ] **K2.30** `crates/edm-core/src/videopage/provider.rs` lines 104-160 → `blood/edm-host/edm/host/provider.blood`. Write: `read_for_list`, `read`, `playlist`, `read_for_without_numbered`, `read_for`. Tests: `a_flat_playlist_lists_its_videos_by_their_own_addresses` in `crates/edm-core/src/videopage/playlist.rs`, `one_video_or_garbage_is_no_playlist` in `crates/edm-core/src/videopage/playlist.rs`, `a_download_reads_through_its_proxy` in `crates/edm-core/tests/youtube_cover.rs`.
- [ ] **K2.31** `crates/edm-core/src/videopage/provider.rs` lines 161-235 → `blood/edm-host/edm/host/provider.blood`. Write: `read_with`, `worded`. Name already in Blood, compare: `plain`, `set`, `asked`. Tests: `a_pair_no_mp4_holds_is_saved_as_an_mkv` in `crates/edm-core/src/videopage/coverage_tests.rs`, `a_pages_formats_become_one_choice_per_height_and_the_sound_alone` in `crates/edm-core/src/videopage/tests.rs`, `piece` in `crates/edm-core/tests/hls.rs`.
- [ ] **K2.32** `crates/edm-core/src/videopage/provider.rs` lines 236-327 → `blood/edm-host/edm/host/provider.blood`. Write: `as_error`, `read`, `read_at`, `read_playlist`, `for_page`. Tests: `a_broadcast_standing_still_a_few_pieces_is_read_again` in `crates/edm-core/src/youtube/framed/session/live/tests.rs`, `mp4_only_and_a_codec_asked_keep_the_pictures_to_them` in `crates/edm-core/tests/youtube_cover.rs`, `a_caption_line_reads_its_track_from_the_page` in `crates/edm-core/tests/youtube_cover.rs`.
- [ ] **K2.33** `crates/edm-core/src/videopage/provider.rs` lines 328-355 → `blood/edm-host/edm/host/provider.blood`. Write: `for_list`, `is_list`, `list_beside`, `is_live_playlist`. Name already in Blood, compare: `is_page`. Tests: `a_page_is_told_by_its_type` in `crates/edm-core/src/videopage/coverage_tests.rs`.
- [ ] **K2.34** `crates/edm-connector-video/src/pagemedia.rs` lines 1-120 → `blood/edm-host/edm/host/pagemedia.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `unescaped`, `names_media`, `tags`. Name already in Blood, compare: `find`, `attribute`. Tests: `a_picture_listed_by_its_format_number_alone_is_read_from_the_table` in `crates/edm-connector-video/src/youtube/tests.rs`, `json_ld_names_the_video_first` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `open_graph_names_a_file_but_not_a_players_page` in `crates/edm-connector-video/src/pagemedia/tests.rs`.
- [ ] **K2.35** `crates/edm-connector-video/src/pagemedia.rs` lines 121-186 → `blood/edm-host/edm/host/pagemedia.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `unescaped`, `names_media`, `tags`. Name already in Blood, compare: `find`, `attribute`. Tests: `a_picture_listed_by_its_format_number_alone_is_read_from_the_table` in `crates/edm-connector-video/src/youtube/tests.rs`, `json_ld_names_the_video_first` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `open_graph_names_a_file_but_not_a_players_page` in `crates/edm-connector-video/src/pagemedia/tests.rs`.
- [ ] **K2.36** `crates/edm-connector-video/src/pagemedia.rs` lines 187-270 → `blood/edm-host/edm/host/pagemedia.blood`. Write: `scripts`, `json_ld_media`, `search`, `meta`, `meta_media`. Tests: `json_ld_names_the_video_first` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `open_graph_names_a_file_but_not_a_players_page` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `a_pages_card_is_read_from_its_open_graph_tags` in `crates/edm-connector-video/src/pagemedia/tests.rs`.
- [ ] **K2.37** `crates/edm-connector-video/src/pagemedia.rs` lines 271-344 → `blood/edm-host/edm/host/pagemedia.blood`. Write: `tag_media`, `quoted_after`, `values_of`, `values_at`, `player_media`. No Rust test found: write one from what the code says.
- [ ] **K2.38** `crates/edm-connector-video/src/pagemedia.rs` lines 345-456 → `blood/edm-host/edm/host/pagemedia.blood`. Write: `title_before`, `clean_title`, `quoted_media`, `title_of`, `file_name`. Tests: `json_ld_names_the_video_first` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `a_players_data_in_a_script_is_read_with_its_caption` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `a_quoted_media_address_is_the_last_resort` in `crates/edm-connector-video/src/pagemedia/tests.rs`.
- [ ] **K2.39** `crates/edm-connector-video/src/pagemedia.rs` lines 457-511 → `blood/edm-host/edm/host/pagemedia.blood`. Write: `cookies_set`, `card_of`, `card_at`. Uses: network. Tests: `the_cookies_set_make_a_cookie_header` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `a_pages_card_is_read_from_its_open_graph_tags` in `crates/edm-connector-video/src/pagemedia/tests.rs`.
- [ ] **K2.40** `crates/edm-connector-video/src/pagemedia.rs` lines 512-611 → `blood/edm-host/edm/host/pagemedia.blood`. Write: `page_at`, `media_at`. Uses: network. No Rust test found: write one from what the code says.

#### Steps of K3. YouTube

- [ ] **K3.01** The package `blood/edm-video`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **K3.02** `crates/edm-connector-video/src/youtube.rs` lines 1-120 → `blood/edm-video/edm/video/youtube.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `seconds`, `start_of`, `text_capped`, `initial_data`, `client_version`. Uses: network. Tests: `a_playlist_pages_videos_and_its_next_page_are_gathered` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_pages_card_is_read_from_its_open_graph_tags` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `a_link_says_where_it_starts_in_each_of_youtubes_ways` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.03** `crates/edm-connector-video/src/youtube.rs` lines 121-228 → `blood/edm-video/edm/video/youtube.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `seconds`, `start_of`, `text_capped`, `initial_data`, `client_version`. Uses: network. Tests: `a_playlist_pages_videos_and_its_next_page_are_gathered` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_pages_card_is_read_from_its_open_graph_tags` in `crates/edm-connector-video/src/pagemedia/tests.rs`, `a_link_says_where_it_starts_in_each_of_youtubes_ways` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.04** `crates/edm-connector-video/src/youtube.rs` lines 229-322 → `blood/edm-video/edm/video/youtube.blood`. Write: `walk`, `for_player`, `page_facts`, `player_path`. Tests: `the_pages_facts_are_read_from_its_config` in `crates/edm-connector-video/src/youtube/tests.rs`, `only_youtubes_own_player_script_is_fetched` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_session_is_one_that_names_a_sapisid` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.05** `crates/edm-connector-video/src/youtube.rs` lines 323-435 → `blood/edm-video/edm/video/youtube.blood`. Write: `json_object_at`, `sts_in_player`. Tests: `the_pages_facts_are_read_from_its_config` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.06** `crates/edm-connector-video/src/youtube.rs` lines 436-507 → `blood/edm-video/edm/video/youtube.blood`. Write: `read_asked`. Name already in Blood, compare: `of`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **K3.07** `crates/edm-connector-video/src/youtube.rs` lines 508-641 → `blood/edm-video/edm/video/youtube.blood`. Write: `read_within`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **K3.08** `crates/edm-connector-video/src/youtube.rs` lines 642-693 → `blood/edm-video/edm/video/youtube.blood`. Write: `unlock`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **K3.09** `crates/edm-connector-video/src/youtube/broadcast.rs` lines 1-90 → `blood/edm-video/edm/video/broadcast.blood`. Write: `reading`, `framed_formats`. Uses: network. Tests: `translated_tracks_are_listed_from_the_first_translatable_chosen_track` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_caption_line_is_its_track_as_a_ttml_file` in `crates/edm-connector-video/src/youtube/tests.rs`, `the_line_picked_names_the_frame_rate_fetched` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.10** `crates/edm-connector-video/src/youtube/captions.rs` lines 1-121 → `blood/edm-video/edm/video/captions.blood`. Write: `captions_named`, `captions_chosen`, `translations_named`. Tests: `translated_tracks_are_listed_from_the_first_translatable_chosen_track` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_videos_written_captions_are_named_as_webvtt` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.11** `crates/edm-connector-video/src/youtube/captions.rs` lines 122-197 → `blood/edm-video/edm/video/captions.blood`. Write: `caption_address`, `caption_reading`. Tests: `a_caption_line_is_its_track_as_a_ttml_file` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.12** `crates/edm-connector-video/src/youtube/chapters.rs` lines 1-86 → `blood/edm-video/edm/video/chapters.blood`. Write: `largest_thumbnail`, `chapters_in`, `seconds`, `publish_date`. Tests: `a_descriptions_chapters_are_read_by_youtubes_rules` in `crates/edm-connector-video/src/youtube/chapters.rs`, `a_time_too_big_to_count_is_not_a_chapter` in `crates/edm-connector-video/src/youtube/chapters.rs`, `the_watch_pages_day_is_the_videos_date` in `crates/edm-connector-video/src/youtube/chapters.rs`.
- [ ] **K3.13** `crates/edm-connector-video/src/youtube/choosing.rs` lines 1-124 → `blood/edm-video/edm/video/choosing.blood`. Write: `set_dubs_aside`, `played_from_playlist`, `ended_stream_playlist`, `xtags`. Tests: `a_picture_listed_by_its_format_number_alone_is_read_from_the_table` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_stream_just_ended_is_played_from_its_hls_playlist` in `crates/edm-connector-video/src/youtube/tests.rs`, `where_no_original_is_named_the_track_marked_to_play_is_the_videos_own` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.14** `crates/edm-connector-video/src/youtube/choosing.rs` lines 125-239 → `blood/edm-video/edm/video/choosing.blood`. Write: `ext`. Name already in Blood, compare: `of`. No Rust test found: write one from what the code says.
- [ ] **K3.15** `crates/edm-connector-video/src/youtube/choosing.rs` lines 240-355 → `blood/edm-video/edm/video/choosing.blood`. Name already in Blood, compare: `choose`. Tests: `with_h264_preferred_the_best_download_is_the_tallest_h264_picture` in `crates/edm-connector-video/src/youtube/codec_tests.rs`, `a_picture_listed_by_its_format_number_alone_is_read_from_the_table` in `crates/edm-connector-video/src/youtube/tests.rs`, `the_quality_asked_chooses_the_stream_it_names` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.16** `crates/edm-connector-video/src/youtube/choosing.rs` lines 356-438 → `blood/edm-video/edm/video/choosing.blood`. Write: `audio_in_m4a`, `choose_named`, `xtag_pairs`. Tests: `with_h264_preferred_the_best_download_is_the_tallest_h264_picture` in `crates/edm-connector-video/src/youtube/codec_tests.rs`, `the_line_picked_is_taken_by_its_format_number_else_the_nearest` in `crates/edm-connector-video/src/youtube/tests.rs`, `xtags_written_as_the_stream_writes_them_are_read` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.17** `crates/edm-connector-video/src/youtube/clients.rs` lines 1-60 → `blood/edm-video/edm/video/clients.blood`. Write: `set_served`, `page_agent`, `web_version`, `or_own`, `note_unsolved`. Tests: `the_next_client_is_asked_where_one_is_not_served` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.18** `crates/edm-connector-video/src/youtube/clients.rs` lines 61-130 → `blood/edm-video/edm/video/clients.blood`. Write: `take_unsolved_players`, `own_client`, `player_clients`, `ask_player`, `ask_player_as`. Uses: network. Tests: `the_next_client_is_asked_where_one_is_not_served` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.19** `crates/edm-connector-video/src/youtube/clients.rs` lines 131-249 → `blood/edm-video/edm/video/clients.blood`. Write: `player_answer`, `sapisid_hash`, `unix_now`. Name already in Blood, compare: `plays`, `wants_sign_in`. Uses: network, clock. Tests: `the_reading_is_in_the_shape_the_downloader_reads` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_sapisid_hash_is_the_time_and_its_sha1` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_refusal_for_want_of_a_sign_in_is_told_from_others` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.20** `crates/edm-connector-video/src/youtube/clients.rs` lines 250-262 → `blood/edm-video/edm/video/clients.blood`. Write: `signed_in_clients`. Tests: `a_signed_in_read_asks_the_tv_client_then_the_web_one_at_the_pages_version` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.21** `crates/edm-connector-video/src/youtube/framing.rs` lines 1-85 → `blood/edm-video/edm/video/framing.blood`. Write: `session_of`, `same_quality`, `keep_framed`, `pick_of`. Name already in Blood, compare: `named`. Tests: `framed_formats_are_kept_only_where_nothing_with_an_address_is_the_same` in `crates/edm-connector-video/src/youtube/framing.rs`, `with_h264_preferred_the_best_download_is_the_tallest_h264_picture` in `crates/edm-connector-video/src/youtube/codec_tests.rs`, `a_videos_written_captions_are_named_as_webvtt` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.22** `crates/edm-connector-video/src/youtube/framing.rs` lines 86-116 → `blood/edm-video/edm/video/framing.blood`. Write: `mark_reading`. No Rust test found: write one from what the code says.
- [ ] **K3.23** `crates/edm-connector-video/src/youtube/itags.rs` lines 1-135 → `blood/edm-video/edm/video/itags.blood`. Write: `video`, `audio`, `describe`. Tests: `the_well_known_pictures_are_what_youtube_documents` in `crates/edm-connector-video/src/youtube/itags.rs`, `sounds_and_direct_files_are_told_apart` in `crates/edm-connector-video/src/youtube/itags.rs`, `an_unknown_number_is_none_and_no_picture_has_a_bitrate` in `crates/edm-connector-video/src/youtube/itags.rs`.
- [ ] **K3.24** `crates/edm-connector-video/src/youtube/kept.rs` lines 1-96 → `blood/edm-video/edm/video/kept.blood`. Write: `kept_script`, `keep_script`, `cut_program`, `set_kept_players`. Name already in Blood, compare: `key_of`. Uses: files. Tests: `a_cut_player_is_kept_on_the_disk_between_sessions` in `crates/edm-connector-video/src/youtube/kept.rs`, `a_player_that_could_not_be_cut_is_kept_for_looking_at` in `crates/edm-connector-video/src/youtube/kept.rs`, `a_page_is_read_again_by_the_same_ask_within_its_time` in `crates/edm-connector-video/src/youtube/pages.rs`.
- [ ] **K3.25** `crates/edm-connector-video/src/youtube/kept.rs` lines 97-150 → `blood/edm-video/edm/video/kept.blood`. Write: `kept_players`, `keep_on_disk`, `keep_failed`. Uses: files. Tests: `a_cut_player_is_kept_on_the_disk_between_sessions` in `crates/edm-connector-video/src/youtube/kept.rs`.
- [ ] **K3.26** `crates/edm-connector-video/src/youtube/pages.rs` lines 1-74 → `blood/edm-video/edm/video/pages.blood`. Write: `expire`, `forget`. Name already in Blood, compare: `find`, `keep`, `key_of`. Tests: `a_page_forgotten_or_too_large_is_asked_again` in `crates/edm-connector-video/src/youtube/pages.rs`, `a_page_is_read_again_by_the_same_ask_within_its_time` in `crates/edm-connector-video/src/youtube/pages.rs`, `a_page_asked_with_other_cookies_is_not_read` in `crates/edm-connector-video/src/youtube/pages.rs`.
- [ ] **K3.27** `crates/edm-connector-video/src/youtube/pages.rs` lines 75-101 → `blood/edm-video/edm/video/pages.blood`. Write: `kept_page`, `keep_page`, `forget_pages`. Uses: clock. Tests: `a_page_forgotten_or_too_large_is_asked_again` in `crates/edm-connector-video/src/youtube/pages.rs`.
- [ ] **K3.28** `crates/edm-connector-video/src/youtube/player.rs` lines 1-109 → `blood/edm-video/edm/video/player.blood`. Write: `text`, `name_byte`, `is`, `is_word`, `depth_change`. Tests: `a_playlist_pages_videos_and_its_next_page_are_gathered` in `crates/edm-connector-video/src/youtube/tests.rs`, `xtags_written_as_the_stream_writes_them_are_read` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_page_with_no_media_names_none` in `crates/edm-connector-video/src/pagemedia/tests.rs`.
- [ ] **K3.29** `crates/edm-connector-video/src/youtube/player.rs` lines 110-221 → `blood/edm-video/edm/video/player.blood`. Write: `statements`, `left_out`. Tests: `calls_made_while_loading_are_left_out_and_definitions_kept` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `an_unended_string_or_a_stray_bracket_is_an_error` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `inherits_is_found_by_its_shape_and_only_its_two_name_calls_kept` in `crates/edm-connector-video/src/youtube/player/tests.rs`.
- [ ] **K3.30** `crates/edm-connector-video/src/youtube/player.rs` lines 222-298 → `blood/edm-video/edm/video/player.blood`. Write: `past_group`, `defined`. Name already in Blood, compare: `says`. Tests: `a_picture_listed_by_its_format_number_alone_is_read_from_the_table` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_player_s_string_table_and_its_global_key_are_read` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `the_cut_player_answers_both_checks_in_the_computers_own_engine` in `crates/edm-connector-video/src/youtube/player/tests.rs`.
- [ ] **K3.31** `crates/edm-connector-video/src/youtube/player.rs` lines 299-399 → `blood/edm-video/edm/video/player.blood`. Write: `sets_alr_yes`, `splits_and_joins`. No Rust test found: write one from what the code says.
- [ ] **K3.32** `crates/edm-connector-video/src/youtube/player.rs` lines 400-432 → `blood/edm-video/edm/video/player.blood`. Write: `makes_a_subclass`. Tests: `inherits_is_found_by_its_shape_and_only_its_two_name_calls_kept` in `crates/edm-connector-video/src/youtube/player/tests.rs`.
- [ ] **K3.33** `crates/edm-connector-video/src/youtube/player.rs` lines 433-547 → `blood/edm-video/edm/video/player.blood`. Write: `inherits_call`. Tests: `inherits_is_found_by_its_shape_and_only_its_two_name_calls_kept` in `crates/edm-connector-video/src/youtube/player/tests.rs`.
- [ ] **K3.34** `crates/edm-connector-video/src/youtube/player.rs` lines 548-656 → `blood/edm-video/edm/video/player.blood`. Write: `program`. Tests: `a_cut_player_is_kept_on_the_disk_between_sessions` in `crates/edm-connector-video/src/youtube/kept.rs`, `a_player_s_string_table_and_its_global_key_are_read` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `a_player_behind_a_table_answers_as_the_plain_one_does` in `crates/edm-connector-video/src/youtube/player/tests.rs`.
- [ ] **K3.35** `crates/edm-connector-video/src/youtube/player.rs` lines 657-670 → `blood/edm-video/edm/video/player.blood`. Write: `call`. Tests: `a_player_s_string_table_and_its_global_key_are_read` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `a_player_behind_a_table_answers_as_the_plain_one_does` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `the_player_is_cut_to_its_definitions_and_its_address_function_found` in `crates/edm-connector-video/src/youtube/player/tests.rs`.
- [ ] **K3.36** `crates/edm-connector-video/src/youtube/player/lexing.rs` lines 1-61 → `blood/edm-video/edm/video/player_lexing.blood`. Write: `wide_space`, `pattern_allowed`. No Rust test found: write one from what the code says.
- [ ] **K3.37** `crates/edm-connector-video/src/youtube/player/lexing.rs` lines 62-184 → `blood/edm-video/edm/video/player_lexing.blood`. Write: `tokens`. Tests: `an_unended_string_or_a_stray_bracket_is_an_error` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `calls_made_while_loading_are_left_out_and_definitions_kept` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `inherits_is_found_by_its_shape_and_only_its_two_name_calls_kept` in `crates/edm-connector-video/src/youtube/player/tests.rs`.
- [ ] **K3.38** `crates/edm-connector-video/src/youtube/player/scan.rs` lines 1-59 → `blood/edm-video/edm/video/player_scan.blood`. Write: `pattern_end`, `number_end`. No Rust test found: write one from what the code says.
- [ ] **K3.39** `crates/edm-connector-video/src/youtube/player/table.rs` lines 1-135 → `blood/edm-video/edm/video/player_table.blood`. Write: `string_table`, `reading`. Tests: `a_player_s_string_table_and_its_global_key_are_read` in `crates/edm-connector-video/src/youtube/player/tests.rs`, `translated_tracks_are_listed_from_the_first_translatable_chosen_track` in `crates/edm-connector-video/src/youtube/tests.rs`, `a_caption_line_is_its_track_as_a_ttml_file` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.40** `crates/edm-connector-video/src/youtube/player/table.rs` lines 136-209 → `blood/edm-video/edm/video/player_table.blood`. Write: `sets_alr_yes`, `key_from_global`. No Rust test found: write one from what the code says.
- [ ] **K3.41** `crates/edm-connector-video/src/youtube/playlist.rs` lines 1-97 → `blood/edm-video/edm/video/playlist.blood`. Write: `channel_id_in`, `read_playlist`, `read_channel_id`. Uses: network. Tests: `a_channels_address_and_its_tabs_are_told_from_other_pages` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.42** `crates/edm-connector-video/src/youtube/playlist.rs` lines 98-208 → `blood/edm-video/edm/video/playlist.blood`. Write: `read_playlist_within`, `playlist_title`, `text_of`. Uses: network. Tests: `a_playlist_pages_videos_and_its_next_page_are_gathered` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.43** `crates/edm-connector-video/src/youtube/playlist.rs` lines 209-319 → `blood/edm-video/edm/video/playlist.blood`. Write: `gather`. Tests: `a_playlist_pages_videos_and_its_next_page_are_gathered` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.44** `crates/edm-connector-video/src/youtube/premiere.rs` lines 1-90 → `blood/edm-video/edm/video/premiere.blood`. Write: `scheduled_start`, `has_streams`, `seconds`, `premiere_reading`. Tests: `the_offline_slates_time_is_read_as_digits_or_a_number` in `crates/edm-connector-video/src/youtube/premiere.rs`, `the_broadcasts_start_is_read_where_no_slate_names_one` in `crates/edm-connector-video/src/youtube/premiere.rs`, `a_video_that_plays_or_names_no_time_is_no_premiere` in `crates/edm-connector-video/src/youtube/premiere.rs`.
- [ ] **K3.45** `crates/edm-connector-video/src/youtube/reading.rs` lines 1-117 → `blood/edm-video/edm/video/reading.blood`. Write: `watch_address_of`, `watch_page`, `watch_page_of`, `player_script`, `fetch_script`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **K3.46** `crates/edm-connector-video/src/youtube/reading.rs` lines 118-210 → `blood/edm-video/edm/video/reading.blood`. Write: `formats_of`, `cuttable_of`, `chosen_of`. No Rust test found: write one from what the code says.
- [ ] **K3.47** `crates/edm-connector-video/src/youtube/reading.rs` lines 211-280 → `blood/edm-video/edm/video/reading.blood`. Write: `reading_of`. No Rust test found: write one from what the code says.
- [ ] **K3.48** `crates/edm-connector-video/src/youtube/solving.rs` lines 1-95 → `blood/edm-video/edm/video/solving.blood`. Write: `unescaped`, `has_n`, `unlocked`, `n_solved`, `parsed`. Tests: `an_escaped_ampersand_is_decoded_once` in `crates/edm-connector-video/src/youtube/solving.rs`, `an_address_is_unlocked_by_what_the_solver_answered` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.49** `crates/edm-connector-video/src/youtube/solving.rs` lines 96-189 → `blood/edm-video/edm/video/solving.blood`. Write: `plain_build`, `solve`, `answers`. Name already in Blood, compare: `answer`. Tests: `a_cut_player_is_kept_on_the_disk_between_sessions` in `crates/edm-connector-video/src/youtube/kept.rs`, `a_picture_listed_by_its_format_number_alone_is_read_from_the_table` in `crates/edm-connector-video/src/youtube/tests.rs`, `an_address_is_unlocked_by_what_the_solver_answered` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.50** `crates/edm-connector-video/src/youtube/solving.rs` lines 190-271 → `blood/edm-video/edm/video/solving.blood`. Write: `reading_json`. Tests: `the_reading_is_in_the_shape_the_downloader_reads` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.51** `crates/edm-connector-video/src/youtube/titles.rs` lines 1-60 → `blood/edm-video/edm/video/titles.blood`. Write: `player_in`, `page_title`, `safe_title`. Tests: `the_title_comes_from_the_page_where_the_api_gives_none` in `crates/edm-connector-video/src/youtube/tests.rs`, `the_reading_is_in_the_shape_the_downloader_reads` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.52** `crates/edm-connector-video/src/program.rs` lines 1-99 → `blood/edm-video/edm/video/program.blood`. Write: `read_lines`, `linked`, `welcome`, `take_served`. Name already in Blood, compare: `run`. No Rust test found: write one from what the code says.
- [ ] **K3.53** `crates/edm-connector-video/src/program.rs` lines 100-199 → `blood/edm-video/edm/video/program.blood`. Write: `unsolved`, `answer_all`, `write`. Name already in Blood, compare: `say`, `new`. No Rust test found: write one from what the code says.
- [ ] **K3.54** `crates/edm-connector-video/src/program.rs` lines 200-314 → `blood/edm-video/edm/video/program.blood`. Write: `client`, `resolve`, `other_page`, `not_read`, `as_json`. Uses: network. Tests: `the_pages_facts_are_read_from_its_config` in `crates/edm-connector-video/src/youtube/tests.rs`, `the_reading_is_in_the_shape_the_downloader_reads` in `crates/edm-connector-video/src/youtube/tests.rs`, `the_next_client_is_asked_where_one_is_not_served` in `crates/edm-connector-video/src/youtube/tests.rs`.
- [ ] **K3.55** `crates/edm-connector-video/src/program.rs` lines 315-321 → `blood/edm-video/edm/video/program.blood`. Name already in Blood, compare: `failed`. No Rust test found: write one from what the code says.
- [ ] **K3.56** `crates/edm-core/src/youtube/framed.rs` lines 1-48 → `blood/edm-video/edm/video/framed.blood`. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **K3.57** `crates/edm-core/src/youtube/framed/context.rs` lines 1-120 → `blood/edm-video/edm/video/framed_context.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `read`, `numbers`, `update`. Name already in Blood, compare: `take`. Tests: `context_updates_are_kept_by_type_as_their_write_policy_says` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_message_reads_back_by_field_number` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_sending_policy_starts_stops_and_forgets_types` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **K3.58** `crates/edm-core/src/youtube/framed/context.rs` lines 121-167 → `blood/edm-video/edm/video/framed_context.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `read`, `numbers`, `update`. Name already in Blood, compare: `take`. Tests: `context_updates_are_kept_by_type_as_their_write_policy_says` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_message_reads_back_by_field_number` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_sending_policy_starts_stops_and_forgets_types` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **K3.59** `crates/edm-core/src/youtube/framed/context.rs` lines 168-197 → `blood/edm-video/edm/video/framed_context.blood`. Write: `follow`, `unsent`. Name already in Blood, compare: `sent`. Tests: `a_request_names_the_formats_what_is_held_and_the_config` in `crates/edm-core/src/youtube/framed/tests.rs`, `context_updates_are_kept_by_type_as_their_write_policy_says` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_sending_policy_starts_stops_and_forgets_types` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **K3.60** `crates/edm-core/src/youtube/framed/messages.rs` lines 1-148 → `blood/edm-video/edm/video/framed_messages.blood`. Write: `put_format`, `read`, `media_of`. Name already in Blood, compare: `format_of`. Tests: `the_stream_s_messages_are_read_by_their_numbers` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_recorded_plan_reads_back_as_it_was_written` in `crates/edm-core/src/plan/tests.rs`, `a_queue_file_and_journal_from_before_the_numbers_read_as_they_did` in `crates/edm-core/src/queue/journal/tests.rs`.
- [ ] **K3.61** `crates/edm-core/src/youtube/framed/messages.rs` lines 149-245 → `blood/edm-video/edm/video/framed_messages.blood`. Write: `read`, `redirect_of`, `error_of`, `protection_of`. Tests: `the_stream_s_messages_are_read_by_their_numbers` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_framed_answer_of_anything_is_read_or_refused` in `crates/edm-core/tests/fuzz.rs`.
- [ ] **K3.62** `crates/edm-core/src/youtube/framed/messages.rs` lines 246-303 → `blood/edm-video/edm/video/framed_messages.blood`. Write: `body`. Tests: `a_request_names_the_formats_what_is_held_and_the_config` in `crates/edm-core/src/youtube/framed/tests.rs`, `matroska_asked_passes_over_a_picture_and_sound_it_cannot_hold` in `crates/edm-core/src/dash/codecs/tests.rs`, `a_sound_alone_is_one_an_m4a_holds` in `crates/edm-core/src/dash/codecs/tests.rs`.
- [ ] **K3.63** `crates/edm-core/src/youtube/framed/record.rs` lines 1-139 → `blood/edm-video/edm/video/framed_record.blood`. Write: `text`, `fields`. Name already in Blood, compare: `of`, `parse`, `check`. Tests: `a_record_reads_back_as_written_and_is_always_as_long` in `crates/edm-core/src/youtube/framed/record.rs`, `a_file_is_taken_up_only_where_its_record_agrees` in `crates/edm-core/src/youtube/framed/record.rs`, `a_message_reads_back_by_field_number` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **K3.64** `crates/edm-core/src/youtube/framed/record.rs` lines 140-186 → `blood/edm-video/edm/video/framed_record.blood`. Write: `taken_up`. Name already in Blood, compare: `path_of`, `put`. Uses: files. Tests: `a_file_is_taken_up_only_where_its_record_agrees` in `crates/edm-core/src/youtube/framed/record.rs`.
- [ ] **K3.65** `crates/edm-core/src/youtube/framed/session.rs` lines 1-120 → `blood/edm-video/edm/video/framed_session.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `done`, `before_start`. Name already in Blood, compare: `takes`, `track_of`. Uses: files, network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `no_connector_changes_nothing` in `crates/edm-core/tests/connectors.rs`, `a_paused_download_stops_and_keeps_what_it_had` in `crates/edm-core/tests/download.rs`.
- [ ] **K3.66** `crates/edm-core/src/youtube/framed/session.rs` lines 121-187 → `blood/edm-video/edm/video/framed_session.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `done`, `before_start`. Name already in Blood, compare: `takes`, `track_of`. Uses: files, network. Tests: `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`, `no_connector_changes_nothing` in `crates/edm-core/tests/connectors.rs`, `a_paused_download_stops_and_keeps_what_it_had` in `crates/edm-core/tests/download.rs`.
- [ ] **K3.67** `crates/edm-core/src/youtube/framed/session.rs` lines 188-245 → `blood/edm-video/edm/video/framed_session.blood`. Write: `fetch`. Uses: files, network, clock. Tests: `live_empty_and_protected_manifests_are_refused_by_name` in `crates/edm-core/src/dash/tests.rs`, `a_manifest_of_nothing_fetchable_says_so` in `crates/edm-core/src/dash/tests.rs`, `another_size_or_etag_is_not_asked_about` in `crates/edm-core/src/download/same/tests.rs`.
- [ ] **K3.68** `crates/edm-core/src/youtube/framed/session.rs` lines 246-350 → `blood/edm-video/edm/video/framed_session.blood`. Write: `ask_until_whole`, `again`, `wait`, `read_again_asked`, `config_of`. Uses: clock. Tests: `a_file_is_taken_up_only_where_its_record_agrees` in `crates/edm-core/src/youtube/framed/record.rs`, `only_a_limit_on_how_often_holds_the_next_request_back` in `crates/edm-core/src/download/ranged/limits.rs`, `a_byte_that_comes_sends_every_waiting_connection_at_once` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **K3.69** `crates/edm-core/src/youtube/framed/session.rs` lines 351-456 → `blood/edm-video/edm/video/framed_session.blood`. Write: `player_time`, `ask_of`, `answered`. Uses: network. Tests: `a_page_where_a_videos_stream_should_be_is_that_streams_failure` in `crates/edm-core/src/download/tests.rs`, `a_shared_folder_is_published_file_by_file` in `crates/edm-core/src/torrent/republish/tests.rs`, `a_sha_256_digest_and_a_nonce_that_expires_are_answered` in `crates/edm-core/tests/auth.rs`.
- [ ] **K3.70** `crates/edm-core/src/youtube/framed/session.rs` lines 457-529 → `blood/edm-video/edm/video/framed_session.blood`. Write: `write_piece`, `progress`, `of_itag`. Tests: `a_row_taken_in_touches_no_file_here` in `crates/edm-core/src/queue/adopt.rs`, `a_row_forgets_its_sign_in` in `crates/edm-core/src/queue/preview_tests.rs`, `rows_with_nothing_rare_share_one_block_and_are_saved_as_before` in `crates/edm-core/src/queue/rare.rs`.
- [ ] **K3.71** `crates/edm-core/src/youtube/framed/session.rs` lines 530-636 → `blood/edm-video/edm/video/framed_session.blood`. Name already in Blood, compare: `take`. Tests: `context_updates_are_kept_by_type_as_their_write_policy_says` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_sending_policy_starts_stops_and_forgets_types` in `crates/edm-core/src/youtube/framed/tests.rs`, `blood_answers_as_rust_does` in `crates/edm-core/src/blood_parity.rs`.
- [ ] **K3.72** `crates/edm-core/src/youtube/framed/session/live.rs` lines 1-126 → `blood/edm-video/edm/video/framed_session_live.blood`. Write: `nothing_recorded`, `piece`, `still`. Name already in Blood, compare: `new`, `heard`. Tests: `a_broadcast_standing_still_a_few_pieces_is_read_again` in `crates/edm-core/src/youtube/framed/session/live/tests.rs`, `a_piece_s_length_is_guessed_until_the_stream_names_one` in `crates/edm-core/src/youtube/framed/session/live/tests.rs`, `each_retry_is_told_with_its_number` in `crates/edm-core/src/retry/tests.rs`.
- [ ] **K3.73** `crates/edm-core/src/youtube/framed/session/live.rs` lines 127-204 → `blood/edm-video/edm/video/framed_session_live.blood`. Write: `record_live`. Name already in Blood, compare: `placed`. Uses: files, network, clock. Tests: `two_files_finishing_at_once_never_share_a_name` in `crates/edm-core/src/download/tests.rs`, `a_stream_is_named_after_the_pages_title_not_its_playlists_folder` in `crates/edm-core/src/stream/tests.rs`, `with_no_room_beside_them_the_parts_are_joined_into_the_picture` in `crates/edm-core/src/videopage/coverage_tests.rs`.
- [ ] **K3.74** `crates/edm-core/src/youtube/framed/session/live.rs` lines 205-339 → `blood/edm-video/edm/video/framed_session_live.blood`. Write: `record_until_end`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **K3.75** `crates/edm-core/src/youtube/framed/session/live.rs` lines 340-388 → `blood/edm-video/edm/video/framed_session_live.blood`. Write: `live_player_time`, `tell_missed`, `take_what_comes`. No Rust test found: write one from what the code says.
- [ ] **K3.76** `crates/edm-core/src/youtube/framed/ump.rs` lines 1-98 → `blood/edm-video/edm/video/framed_ump.blood`. Write: `put_part`. Name already in Blood, compare: `varint`, `put_varint`, `part`, `new`. Tests: `parts_are_read_whole_however_the_answer_is_cut` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_varint_reads_back_as_written` in `crates/edm-core/src/youtube/framed/tests.rs`, `ump_numbers_take_the_bytes_their_first_byte_says` in `crates/edm-core/src/youtube/framed/tests.rs`.
- [ ] **K3.77** `crates/edm-core/src/youtube/framed/ump.rs` lines 99-158 → `blood/edm-video/edm/video/framed_ump.blood`. Write: `push`, `next_part`, `left`, `verify_ump_varint_any_bytes`, `verify_ump_varint_round_trip`. Tests: `parts_are_read_whole_however_the_answer_is_cut` in `crates/edm-core/src/youtube/framed/tests.rs`, `a_framed_answer_of_anything_is_read_or_refused` in `crates/edm-core/tests/fuzz.rs`, `the_time_left_holds_steady_through_a_slow_moment` in `crates/edm-core/src/progress/tests.rs`.
- [ ] **K3.78** `crates/edm-core/src/youtube/framed/ump.rs` lines 159-181 → `blood/edm-video/edm/video/framed_ump.blood`. Write: `no_words`, `verify_ump_part_any_bytes`. No Rust test found: write one from what the code says.
- [ ] **K3.79** `crates/edm-core/src/youtube.rs` lines 1-64 → `blood/edm-video/edm/video/youtube.blood`. Write: `set_served`, `served`, `note_unsolved`, `unsolved_players`, `take_unsolved_player`. Tests: `a_player_not_answered_for_one_client_passes_on_to_the_next_and_is_noted` in `crates/edm-core/tests/youtube_cover.rs`, `media_with_no_extension_is_sorted_by_what_the_server_called_it` in `crates/edm-core/src/category/tests.rs`, `an_encrypted_hls_pair_cut_by_byte_ranges_is_fetched_decrypted_and_joined` in `crates/edm-core/src/download/dash/tests/hls_pairs.rs`.

#### Steps of L1. EDM's side

- [ ] **L1.01** `crates/edm-core/src/torrent.rs` lines 1-160 → `blood/edm-host/edm/host/torrent.blood`. Write: `leechers`, `shared`, `sharing`. Name already in Blood, compare: `of`, `wanted`. Tests: `a_peer_blocklist_keeps_its_peers_away_and_one_unread_stops_the_torrent` in `crates/edm-core/tests/torrent_features.rs`, `a_finished_torrent_kept_shared_serves_another_peer_and_stops_at_its_ratio` in `crates/edm-core/tests/torrent_features.rs`, `a_shared_torrent_announces_again_when_the_network_changes_and_waits_out_a_hold` in `crates/edm-core/tests/torrent_network.rs`.
- [ ] **L1.02** `crates/edm-core/src/torrent.rs` lines 161-233 → `blood/edm-host/edm/host/torrent.blood`. Write: `sharing_any`, `stop_sharing`, `is_normal`, `tiers`. Name already in Blood, compare: `fetched`. Tests: `files_are_fetched_high_then_normal_then_low_and_those_left_out_never` in `crates/edm-core/src/torrent/tests.rs`, `a_finished_torrent_kept_shared_serves_another_peer_and_stops_at_its_ratio` in `crates/edm-core/tests/torrent_features.rs`, `a_join_the_disk_cannot_hold_is_refused_before_it_starts_and_its_tracks_kept` in `crates/edm-core/src/download/dash/tests.rs`.
- [ ] **L1.03** `crates/edm-core/src/torrent.rs` lines 234-288 → `blood/edm-host/edm/host/torrent.blood`. Write: `only_files`, `merged_files`, `is_magnet`, `local_file`. Name already in Blood, compare: `is_torrent`. Tests: `a_blocklist_on_the_web_is_fetched_once_a_day_and_kept_beside_the_parts` in `crates/edm-core/src/torrent/tests.rs`, `a_blocklist_on_this_computer_is_handed_over_as_a_file_address` in `crates/edm-core/src/torrent/tests.rs`, `magnets_and_torrent_files_are_for_the_torrent_engine` in `crates/edm-core/src/torrent/tests.rs`.
- [ ] **L1.04** `crates/edm-core/src/torrent.rs` lines 289-330 → `blood/edm-host/edm/host/torrent.blood`. Write: `file_url`, `ends_with_ignoring_case`, `strip_query`, `refused_here`. Tests: `a_torrent_is_fetched_from_a_real_swarm` in `crates/edm-core/tests/torrent.rs`, `a_torrent_started_again_counts_what_is_on_disk` in `crates/edm-core/tests/torrent.rs`, `a_torrent_naming_a_drive_makes_no_file_on_it` in `crates/edm-core/tests/torrent_names.rs`.
- [ ] **L1.05** `crates/edm-core/src/torrent.rs` lines 331-427 → `blood/edm-host/edm/host/torrent.blood`. Write: `download_torrent`. Uses: network. Tests: `two_rows_do_not_mix` in `crates/edm-core/tests/connectors.rs`, `ended_halfway_it_goes_on_from_its_bytes` in `crates/edm-core/tests/connectors.rs`, `an_old_status_does_not_end_the_next_files` in `crates/edm-core/tests/connectors.rs`.
- [ ] **L1.06** `crates/edm-core/src/torrent.rs` lines 428-504 → `blood/edm-host/edm/host/torrent.blood`. Write: `run_to_end`, `keep_sharing`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **L1.07** `crates/edm-core/src/torrent.rs` lines 505-593 → `blood/edm-host/edm/host/torrent.blood`. Write: `share_until`, `high_water`, `download_cap`. Uses: clock. Tests: `reported_progress_never_goes_back` in `crates/edm-core/src/torrent/tests.rs`.
- [ ] **L1.08** `crates/edm-core/src/torrent.rs` lines 594-663 → `blood/edm-host/edm/host/torrent.blood`. Write: `fetch_metainfo`, `plain_torrent_path`. Uses: network. Tests: `a_torrent_file_path_must_stay_inside_its_folder` in `crates/edm-core/src/torrent.rs`, `windows_drives_streams_and_devices_are_refused` in `crates/edm-core/src/torrent.rs`.
- [ ] **L1.09** `crates/edm-core/src/torrent/blocklist.rs` lines 1-97 → `blood/edm-host/edm/host/torrent_blocklist.blood`. Write: `blocklist_file`, `fnv`. Uses: files, network. Tests: `a_blocklist_on_the_web_is_fetched_once_a_day_and_kept_beside_the_parts` in `crates/edm-core/src/torrent/tests.rs`, `a_blocklist_that_cannot_be_read_is_an_error_not_no_list` in `crates/edm-core/src/torrent/tests.rs`, `a_blocklist_on_this_computer_is_handed_over_as_a_file_address` in `crates/edm-core/src/torrent/tests.rs`.
- [ ] **L1.10** `crates/edm-core/src/torrent/engine.rs` lines 1-124 → `blood/edm-host/edm/host/torrent_engine.blood`. Write: `done`, `ask`, `stats`. Name already in Blood, compare: `start`, `failed`. Uses: files. Tests: `reported_progress_never_goes_back` in `crates/edm-core/src/torrent/tests.rs`, `a_move_across_disks_is_whole_or_absent_and_a_leftover_is_only_noted` in `crates/edm-core/src/torrent/tests.rs`, `a_paused_download_goes_on_from_its_range_files` in `crates/edm-core/tests/by_range.rs`.
- [ ] **L1.11** `crates/edm-core/src/torrent/engine.rs` lines 125-164 → `blood/edm-host/edm/host/torrent_engine.blood`. Write: `download_bps`, `set_download_bps`, `ask_for`, `forget`. Name already in Blood, compare: `pause`. Uses: clock. Tests: `nonsense_is_not_a_checksum` in `crates/edm-core/src/checksum/tests.rs`, `a_cancel_stops_the_digest_of_a_large_file` in `crates/edm-core/src/checksum/tests.rs`, `a_one_file_track_stopped_part_way_goes_on_from_its_pieces` in `crates/edm-core/src/download/dash/tests/listed.rs`.
- [ ] **L1.12** `crates/edm-core/src/torrent/engine.rs` lines 165-177 → `blood/edm-host/edm/host/torrent_engine.blood`. Write: `reannounce`. Name already in Blood, compare: `resume`. Tests: `a_staged_file_takes_its_room_only_as_bytes_land` in `crates/edm-core/src/download/files/tests.rs`, `a_cap_smaller_than_the_floor_is_raised_to_it` in `crates/edm-core/src/download/tests/capped.rs`, `a_paused_capped_download_resumes_byte_exact` in `crates/edm-core/src/download/tests/capped.rs`.
- [ ] **L1.13** `crates/edm-core/src/torrent/follow.rs` lines 1-68 → `blood/edm-host/edm/host/torrent_follow.blood`. Write: `hold_sharing`, `sharing_held`, `ask_announce`, `take_ask`. Name already in Blood, compare: `new`. Tests: `an_announce_asked_for_a_torrent_is_made_once` in `crates/edm-core/src/torrent/tests.rs`.
- [ ] **L1.14** `crates/edm-core/src/torrent/follow.rs` lines 69-87 → `blood/edm-host/edm/host/torrent_follow.blood`. Write: `settle`, `follow`. Tests: `an_announce_asked_for_a_torrent_is_made_once` in `crates/edm-core/src/torrent/tests.rs`, `alike_periods_are_joined_in_order_each_later_ones_first_boxes_kept_at_its_seam` in `crates/edm-core/src/dash/tests.rs`, `a_torn_end_after_a_files_own_zeros_is_not_followed_back_through_them` in `crates/edm-core/tests/download.rs`.
- [ ] **L1.15** `crates/edm-core/src/torrent/placing.rs` lines 1-120 → `blood/edm-host/edm/host/torrent_placing.blood`. Write: `folder_name`, `move_tree`, `copy_across`. Name already in Blood, compare: `place`. Uses: files. Tests: `a_move_across_disks_is_whole_or_absent_and_a_leftover_is_only_noted` in `crates/edm-core/src/torrent/tests.rs`, `a_torrents_own_name_cannot_lead_out_of_the_download_folder` in `crates/edm-core/src/torrent/tests.rs`, `a_made_category_comes_before_the_built_in_kinds_and_stays_one_folder` in `crates/edm-core/src/category/tests.rs`.
- [ ] **L1.16** `crates/edm-core/src/torrent/placing.rs` lines 121-134 → `blood/edm-host/edm/host/torrent_placing.blood`. Write: `copy_tree`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **L1.17** `crates/edm-core/src/torrent/republish.rs` lines 1-82 → `blood/edm-host/edm/host/torrent_republish.blood`. Write: `leave`, `take_moved`, `record`, `publish`, `after_sharing`. Tests: `the_strongest_digest_offered_is_the_one_kept` in `crates/edm-core/src/metalink/tests.rs`, `a_recorded_plan_reads_back_as_it_was_written` in `crates/edm-core/src/plan/tests.rs`, `a_shared_file_is_published_and_its_move_kept_for_the_row` in `crates/edm-core/src/torrent/republish/tests.rs`.
- [ ] **L1.18** `crates/edm-core/src/torrent/republish.rs` lines 83-105 → `blood/edm-host/edm/host/torrent_republish.blood`. Write: `after_sharing`, `on_phone`. No Rust test found: write one from what the code says.
- [ ] **L1.19** `crates/edm-core/src/torrent/run.rs` lines 1-112 → `blood/edm-host/edm/host/torrent_run.blood`. Write: `metainfo_of`, `tell_magnet`, `check_files`, `tiered_total`. Uses: files, network. No Rust test found: write one from what the code says.
- [ ] **L1.20** `crates/edm-core/src/torrent/run.rs` lines 113-238 → `blood/edm-host/edm/host/torrent_run.blood`. Write: `transfer`. Uses: clock. Tests: `no_eta_is_offered_when_there_is_nothing_to_base_one_on` in `crates/edm-core/src/progress/tests.rs`, `a_dropped_ftp_transfer_is_tried_again_from_where_it_stopped` in `crates/edm-core/tests/ftp.rs`, `a_download_folder_that_cannot_be_written_is_said_before_fetching` in `crates/edm-core/tests/integrity.rs`.
- [ ] **L1.21** `crates/edm-core/src/torrent/run.rs` lines 239-301 → `blood/edm-host/edm/host/torrent_run.blood`. Write: `finished_files`, `share_finished`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **L1.22** `crates/edm-core/src/torrent/staging.rs` lines 1-42 → `blood/edm-host/edm/host/torrent_staging.blood`. Write: `staging`. Uses: files. Tests: `what_the_last_release_staged_is_moved_in` in `crates/edm-core/src/torrent/staging.rs`, `a_move_across_disks_is_whole_or_absent_and_a_leftover_is_only_noted` in `crates/edm-core/src/torrent/tests.rs`, `a_page_is_told_by_its_type` in `crates/edm-core/src/videopage/coverage_tests.rs`.
- [ ] **L1.23** `crates/edm-torrent/src/follow.rs` lines 1-70 → `blood/edm-host/edm/host/follow.blood`. Write: `add_following`, `retried_on_move`. Tests: `a_magnet_waiting_for_its_metadata_asks_again_when_the_network_moves` in `crates/edm-torrent/src/follow/tests.rs`, `a_magnet_whose_network_stays_is_added_once` in `crates/edm-torrent/src/follow/tests.rs`, `a_failed_add_ends_the_wait_and_is_not_asked_again` in `crates/edm-torrent/src/follow/tests.rs`.
- [ ] **L1.24** `crates/edm-connector-torrent/src/program.rs` lines 1-108 → `blood/edm-host/edm/host/program.blood`. Write: `linked`, `read_lines`. Name already in Blood, compare: `run`. No Rust test found: write one from what the code says.
- [ ] **L1.25** `crates/edm-connector-torrent/src/program.rs` lines 109-228 → `blood/edm-host/edm/host/program.blood`. Write: `answer_all`. No Rust test found: write one from what the code says.
- [ ] **L1.26** `crates/edm-connector-torrent/src/program.rs` lines 229-332 → `blood/edm-host/edm/host/program.blood`. Write: `some`, `begin`, `remove`. Name already in Blood, compare: `row_of`. Uses: files. Tests: `two_programs_fetch_from_one_another` in `crates/edm-connector-torrent/tests/program.rs`, `through_a_proxy_it_does_not_listen` in `crates/edm-connector-torrent/tests/program.rs`.
- [ ] **L1.27** `crates/edm-connector-torrent/src/program.rs` lines 333-398 → `blood/edm-host/edm/host/program.blood`. Write: `ask`, `welcome`. Name already in Blood, compare: `status`, `say`, `notice`. No Rust test found: write one from what the code says.
- [ ] **L1.28** `crates/edm-connector-torrent/src/program.rs` lines 399-413 → `blood/edm-host/edm/host/program.blood`. Write: `unwritten`, `as_json`. Name already in Blood, compare: `failed`. No Rust test found: write one from what the code says.
- [ ] **L1.29** `crates/edm-torrent/src/error.rs` lines 1-21 → `blood/edm-host/edm/host/error.blood`. Write: `as_str`. Tests: `only_a_socks5_proxy_can_carry_a_swarm` in `crates/edm-torrent/src/trackers/tests.rs`.
- [ ] **L1.30** `crates/edm-torrent/src/lib.rs` lines 1-104 → `blood/edm-host/edm/host/torrent.blood`. Write: `read_peer_message`, `session_trackers`, `bootstrap_from`. Tests: `a_peers_message_is_read_or_refused_never_a_panic` in `crates/edm-torrent/src/lib.rs`, `a_public_session_announces_to_every_public_tracker` in `crates/edm-torrent/src/lib.rs`, `a_private_session_or_one_behind_a_proxy_adds_none` in `crates/edm-torrent/src/lib.rs`.
- [ ] **L1.31** `crates/edm-torrent/src/lib.rs` lines 105-203 → `blood/edm-host/edm/host/torrent.blood`. Write: `keep_nodes`, `plain_peer_id`. Uses: files. Tests: `a_plain_peer_id_names_no_client_and_differs_each_time` in `crates/edm-torrent/src/lib.rs`, `the_nodes_kept_are_read_back_and_no_more_than_the_most` in `crates/edm-torrent/src/lib.rs`.
- [ ] **L1.32** `crates/edm-torrent/src/lib.rs` lines 204-322 → `blood/edm-host/edm/host/torrent.blood`. Write: `download_bps`, `set_download_bps`, `set_upload_bps`. Name already in Blood, compare: `start`, `add`. Uses: files, clock. No Rust test found: write one from what the code says.
- [ ] **L1.33** `crates/edm-torrent/src/lib.rs` lines 323-382 → `blood/edm-host/edm/host/torrent.blood`. Write: `ask_for`, `forget`, `reannounce`. Name already in Blood, compare: `pause`, `resume`. No Rust test found: write one from what the code says.
- [ ] **L1.34** `crates/edm-torrent/src/lib.rs` lines 383-461 → `blood/edm-host/edm/host/torrent.blood`. Write: `listen_addr`, `id`, `info_hash`, `output_folder`. Name already in Blood, compare: `name`. Tests: `a_session_held_to_an_adapter_binds_to_it_or_does_not_start` in `crates/edm-torrent/src/lib.rs`, `a_torrents_magnet_link_names_its_hash_its_name_and_its_trackers` in `crates/edm-torrent/src/magnet_tests.rs`, `behind_a_proxy_only_http_trackers_are_kept` in `crates/edm-torrent/src/trackers/tests.rs`.
- [ ] **L1.35** `crates/edm-torrent/src/lib.rs` lines 462-570 → `blood/edm-host/edm/host/torrent.blood`. Write: `files`, `stats`, `magnet`, `encoded`, `metainfo`. Tests: `a_number_too_big_for_its_type_is_refused_not_overflowed` in `crates/edm-torrent/src/lib.rs`, `a_torrents_magnet_link_names_its_hash_its_name_and_its_trackers` in `crates/edm-torrent/src/magnet_tests.rs`, `behind_a_proxy_only_http_trackers_are_kept` in `crates/edm-torrent/src/trackers/tests.rs`.
- [ ] **L1.36** `crates/edm-torrent/src/trackers.rs` lines 1-77 → `blood/edm-host/edm/host/trackers.blood`. Write: `magnet`, `link`, `swarm_proxy`, `read`. Name already in Blood, compare: `file`. Tests: `the_nodes_kept_are_read_back_and_no_more_than_the_most` in `crates/edm-torrent/src/lib.rs`, `a_torrents_magnet_link_names_its_hash_its_name_and_its_trackers` in `crates/edm-torrent/src/magnet_tests.rs`, `behind_a_proxy_only_http_trackers_are_kept` in `crates/edm-torrent/src/trackers/tests.rs`.
- [ ] **L1.37** `crates/edm-torrent/src/trackers.rs` lines 78-145 → `blood/edm-host/edm/host/trackers.blood`. Write: `tcp_tracker`, `no_tracker_behind_proxy`, `tcp_trackers_of_magnet`, `tcp_trackers_of`, `with_trackers`. Tests: `behind_a_proxy_only_http_trackers_are_kept` in `crates/edm-torrent/src/trackers/tests.rs`, `a_torrent_with_only_udp_trackers_or_none_is_refused_behind_a_proxy` in `crates/edm-torrent/src/trackers/tests.rs`, `trackers_added_to_a_row_stand_beside_its_own` in `crates/edm-torrent/src/trackers/tests.rs`.
- [ ] **L1.38** `crates/edm-torrent/src/trackers.rs` lines 146-182 → `blood/edm-host/edm/host/trackers.blood`. Write: `magnet_with_trackers`, `rebuilt`. Tests: `trackers_added_to_a_row_stand_beside_its_own` in `crates/edm-torrent/src/trackers/tests.rs`.

#### Steps of L2. The engine

- [ ] **L2.001** The package `blood/edm-torrent`: is it there? If not, make it as "How to make a new package" says, with one small test, and add it to the lists in "The checks" and in `scripts/check-blood.sh`. If it is there, tick this.
- [ ] **L2.002** `vendor/librqbit-bencode/src/bencode_value.rs` lines 1-61 → `blood/edm-torrent/edm/torrent/bencode_value.blood`. Write: `dyn_from_bytes`, `serialize`, `deserialize`, `expecting`, `visit_i64`. Tests: `nested` in `vendor/librqbit-bencode/src/deserialize.rs`, `test_nesting_unbalanced_deep_no_overflow` in `vendor/librqbit-bencode/src/deserialize.rs`.
- [ ] **L2.003** `vendor/librqbit-bencode/src/bencode_value.rs` lines 62-169 → `blood/edm-torrent/edm/torrent/bencode_value.blood`. Write: `visit_seq`, `visit_borrowed_bytes`, `visit_map`, `clone_to_owned`, `serialize`. No Rust test found: write one from what the code says.
- [ ] **L2.004** `vendor/librqbit-bencode/src/bencode_value.rs` lines 170-179 → `blood/edm-torrent/edm/torrent/bencode_value.blood`. Write: `deserialize`. Tests: `nested` in `vendor/librqbit-bencode/src/deserialize.rs`, `test_nesting_unbalanced_deep_no_overflow` in `vendor/librqbit-bencode/src/deserialize.rs`.
- [ ] **L2.005** `vendor/librqbit-bencode/src/deserialize.rs` lines 1-90 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `new_from_buf`, `with_max_depth`, `into_remaining`, `parse_first_byte`, `parse_integer`. Tests: `nested` in `vendor/librqbit-bencode/src/deserialize.rs`, `test_nesting_unbalanced_deep_no_overflow` in `vendor/librqbit-bencode/src/deserialize.rs`.
- [ ] **L2.006** `vendor/librqbit-bencode/src/deserialize.rs` lines 91-190 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `parse_bytes`, `enter_container`, `from_bytes`, `from_bytes_with_rest`. Name already in Blood, compare: `kind`. Uses: C. Tests: `nested` in `vendor/librqbit-bencode/src/deserialize.rs`, `test_deserialize_error_context` in `vendor/librqbit-bencode/src/deserialize.rs`, `test_int` in `vendor/librqbit-bencode/src/deserialize.rs`.
- [ ] **L2.007** `vendor/librqbit-bencode/src/deserialize.rs` lines 191-246 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `into_kind`, `into_anyhow`, `source`, `custom`, `deserialize_any`. No Rust test found: write one from what the code says.
- [ ] **L2.008** `vendor/librqbit-bencode/src/deserialize.rs` lines 247-285 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `deserialize_bool`, `deserialize_i8`, `deserialize_i16`, `deserialize_i32`, `deserialize_i64`. No Rust test found: write one from what the code says.
- [ ] **L2.009** `vendor/librqbit-bencode/src/deserialize.rs` lines 286-320 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `deserialize_u8`, `deserialize_u16`, `deserialize_u32`, `deserialize_u64`, `deserialize_f32`. No Rust test found: write one from what the code says.
- [ ] **L2.010** `vendor/librqbit-bencode/src/deserialize.rs` lines 321-358 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `deserialize_f64`, `deserialize_char`, `deserialize_str`, `deserialize_string`, `deserialize_bytes`. No Rust test found: write one from what the code says.
- [ ] **L2.011** `vendor/librqbit-bencode/src/deserialize.rs` lines 359-407 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `deserialize_byte_buf`, `deserialize_option`, `deserialize_unit`, `deserialize_unit_struct`, `deserialize_newtype_struct`. No Rust test found: write one from what the code says.
- [ ] **L2.012** `vendor/librqbit-bencode/src/deserialize.rs` lines 408-460 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `deserialize_seq`, `deserialize_tuple`, `deserialize_tuple_struct`, `deserialize_map`, `deserialize_struct`. No Rust test found: write one from what the code says.
- [ ] **L2.013** `vendor/librqbit-bencode/src/deserialize.rs` lines 461-529 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `deserialize_enum`, `deserialize_identifier`, `deserialize_ignored_any`, `next_key_seed`, `next_value_seed`. No Rust test found: write one from what the code says.
- [ ] **L2.014** `vendor/librqbit-bencode/src/deserialize.rs` lines 530-612 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `next_element_seed`, `deserialize_any`, `deserialize_bytes`, `deserialize_byte_buf`. No Rust test found: write one from what the code says.
- [ ] **L2.015** `vendor/librqbit-bencode/src/deserialize.rs` lines 613-678 → `blood/edm-torrent/edm/torrent/deserialize.blood`. Write: `clone_to_owned`, `serialize`, `deserialize`, `expecting`, `visit_seq`. Tests: `nested` in `vendor/librqbit-bencode/src/deserialize.rs`, `test_nesting_unbalanced_deep_no_overflow` in `vendor/librqbit-bencode/src/deserialize.rs`.
- [ ] **L2.016** `vendor/librqbit-bencode/src/raw_value.rs` lines 1-29 → `blood/edm-torrent/edm/torrent/raw_value.blood`. Write: `serialize`. No Rust test found: write one from what the code says.
- [ ] **L2.017** `vendor/librqbit-bencode/src/serialize.rs` lines 1-44 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `custom`, `write_raw`, `write_fmt`, `write_byte`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.018** `vendor/librqbit-bencode/src/serialize.rs` lines 45-90 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `write_number`, `write_bytes`, `serialize_element`, `end`. No Rust test found: write one from what the code says.
- [ ] **L2.019** `vendor/librqbit-bencode/src/serialize.rs` lines 91-160 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `end`, `serialize_key`, `serialize_value`, `serialize_field`. No Rust test found: write one from what the code says.
- [ ] **L2.020** `vendor/librqbit-bencode/src/serialize.rs` lines 161-197 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `end`, `serialize_bool`, `serialize_i8`, `serialize_i16`, `serialize_i32`. No Rust test found: write one from what the code says.
- [ ] **L2.021** `vendor/librqbit-bencode/src/serialize.rs` lines 198-217 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `serialize_i64`, `serialize_u8`, `serialize_u16`, `serialize_u32`, `serialize_u64`. No Rust test found: write one from what the code says.
- [ ] **L2.022** `vendor/librqbit-bencode/src/serialize.rs` lines 218-237 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `serialize_f32`, `serialize_f64`, `serialize_char`, `serialize_str`, `serialize_bytes`. No Rust test found: write one from what the code says.
- [ ] **L2.023** `vendor/librqbit-bencode/src/serialize.rs` lines 238-265 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `serialize_none`, `serialize_some`, `serialize_unit`, `serialize_unit_struct`, `serialize_unit_variant`. No Rust test found: write one from what the code says.
- [ ] **L2.024** `vendor/librqbit-bencode/src/serialize.rs` lines 266-312 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `serialize_newtype_struct`, `serialize_newtype_variant`, `serialize_seq`, `serialize_tuple`, `serialize_tuple_struct`. No Rust test found: write one from what the code says.
- [ ] **L2.025** `vendor/librqbit-bencode/src/serialize.rs` lines 313-364 → `blood/edm-torrent/edm/torrent/serialize.blood`. Write: `serialize_tuple_variant`, `serialize_map`, `serialize_struct`, `serialize_struct_variant`, `bencode_serialize_to_writer`. Tests: `test_serialize_torrent_dyn` in `vendor/librqbit-bencode/src/bencode_value.rs`, `test_serialize_struct_with_option` in `vendor/librqbit-bencode/src/bencode_value.rs`.
- [ ] **L2.026** **Blood has none and the source is not here:** the crates `librqbit-core`, `librqbit-peer-protocol` and `librqbit-dht`. Read BEP 3, 10 and 9 at bittorrent.org. Write `info.blood`: the reader of a `.torrent` and its info hash. Needs the bencode steps below: do those first.
- [ ] **L2.027** `peer_messages.blood`: the handshake and its 68 bytes (BEP 3). A test with a message cut off at every byte.
- [ ] **L2.028** `peer_messages.blood`: the messages `choke` to `cancel` (BEP 3). A length over 16 KB + 13 for a piece is refused.
- [ ] **L2.029** `peer_messages.blood`: the extended handshake (BEP 10) and asking for the metadata (BEP 9).
- [ ] **L2.030** `dht_messages.blood`: `ping`, `find_node`, `get_peers`, `announce_peer` (BEP 5), no socket.
- [ ] **L2.031** `dht_table.blood`: the table of nodes and its buckets (BEP 5), with a clock moved by hand.
- [ ] **L2.032** `dht.blood`: asking on a socket, on 127.0.0.1 only in the tests.
- [ ] **L2.033** `vendor/librqbit-tracker-comms/src/tracker_comms.rs` lines 1-148 → `blood/edm-torrent/edm/torrent/tracker_comms.blood`. Write: `get_left_to_download_bytes`, `is_completed`, `get`, `udp_tracker_to_socket_addrs`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **L2.034** `vendor/librqbit-tracker-comms/src/tracker_comms.rs` lines 149-245 → `blood/edm-torrent/edm/torrent/tracker_comms.blood`. Write: `add_tracker`. Name already in Blood, compare: `start`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **L2.035** `vendor/librqbit-tracker-comms/src/tracker_comms.rs` lines 246-344 → `blood/edm-torrent/edm/torrent/tracker_comms.blood`. Write: `task_single_tracker_monitor_http`, `tracker_one_request_http`. Uses: network, clock. No Rust test found: write one from what the code says.
- [ ] **L2.036** `vendor/librqbit-tracker-comms/src/tracker_comms.rs` lines 345-463 → `blood/edm-torrent/edm/torrent/tracker_comms.blood`. Write: `task_single_tracker_monitor_udp`, `tracker_one_request_udp`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.037** `vendor/librqbit-tracker-comms/src/tracker_comms_http.rs` lines 1-158 → `blood/edm-torrent/edm/torrent/tracker_comms_http.blood`. Write: `iter`, `deserialize`, `expecting`, `visit_seq`, `visit_borrowed_bytes`. Tests: `parse_peers_dict` in `vendor/librqbit-tracker-comms/src/tracker_comms_http.rs`.
- [ ] **L2.038** `vendor/librqbit-tracker-comms/src/tracker_comms_http.rs` lines 159-207 → `blood/edm-torrent/edm/torrent/tracker_comms_http.blood`. Write: `iter_peers`, `as_querystring`. Tests: `test_serialize` in `vendor/librqbit-tracker-comms/src/tracker_comms_http.rs`, `test_parse_tracker_response_compact` in `vendor/librqbit-tracker-comms/src/tracker_comms_http.rs`.
- [ ] **L2.039** `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs` lines 1-135 → `blood/edm-torrent/edm/torrent/tracker_comms_udp.blood`. Write: `new_transaction_id`, `serialize`, `extend_from_slice`, `split_slice`, `s_to_arr`. Uses: network. Tests: `test_announce` in `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs`.
- [ ] **L2.040** `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs` lines 136-175 → `blood/edm-torrent/edm/torrent/tracker_comms_udp.blood`. Write: `parse_num`. Name already in Blood, compare: `parse`. Tests: `test_parse_announce` in `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs`, `test_announce` in `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs`, `test_serialize` in `vendor/librqbit-tracker-comms/src/tracker_comms_http.rs`.
- [ ] **L2.041** `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs` lines 176-296 → `blood/edm-torrent/edm/torrent/tracker_comms_udp.blood`. Write: `parse_response`. Name already in Blood, compare: `new`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **L2.042** `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs` lines 297-404 → `blood/edm-torrent/edm/torrent/tracker_comms_udp.blood`. Write: `get_connection_id`, `request`, `reserve_transaction_id`. Name already in Blood, compare: `run`. Uses: network, clock. Tests: `test_announce` in `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs`, `test_serialize` in `vendor/librqbit-tracker-comms/src/tracker_comms_http.rs`.
- [ ] **L2.043** `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs` lines 405-420 → `blood/edm-torrent/edm/torrent/tracker_comms_udp.blood`. Write: `announce`. Tests: `test_parse_announce` in `vendor/librqbit-tracker-comms/src/tracker_comms_udp.rs`.
- [ ] **L2.044** `vendor/librqbit/src/ip_ranges.rs` lines 1-90 → `blood/edm-torrent/edm/torrent/ip_ranges.blood`. Write: `interval_tree`, `len`, `load_from_url`, `load_from_file`. Name already in Blood, compare: `new`. Uses: files, network. Tests: `test_list_real_url` in `vendor/librqbit/src/ip_ranges.rs`, `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.045** `vendor/librqbit/src/ip_ranges.rs` lines 91-182 → `blood/edm-torrent/edm/torrent/ip_ranges.blood`. Write: `create_from_stream`, `create_from_decoded_stream`, `parse_ip_range`. Name already in Blood, compare: `has`. Tests: `test_list_gzipped` in `vendor/librqbit/src/ip_ranges.rs`, `test_list_plaintext` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.046** `vendor/librqbit/src/bitv.rs` lines 1-28 → `blood/edm-torrent/edm/torrent/bitv.blood`. Write: `as_slice`, `as_slice_mut`, `into_dyn`, `as_bytes`, `flush`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`.
- [ ] **L2.047** `vendor/librqbit/src/bitv.rs` lines 47-122 → `blood/edm-torrent/edm/torrent/bitv.blood`. Write: `as_slice`, `as_slice_mut`, `as_bytes`, `flush`. Name already in Blood, compare: `new`. Uses: files. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`, `test_list_gzipped` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.048** `vendor/librqbit/src/bitv.rs` lines 123-147 → `blood/edm-torrent/edm/torrent/bitv.blood`. Write: `into_dyn`, `as_slice`, `as_slice_mut`, `as_bytes`, `flush`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`.
- [ ] **L2.049** `vendor/librqbit/src/bitv.rs` lines 148-169 → `blood/edm-torrent/edm/torrent/bitv.blood`. Write: `into_dyn`, `as_slice`, `as_slice_mut`, `as_bytes`, `flush`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`.
- [ ] **L2.050** `vendor/librqbit/src/bitv.rs` lines 170-174 → `blood/edm-torrent/edm/torrent/bitv.blood`. Write: `into_dyn`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`.
- [ ] **L2.051** `vendor/librqbit/src/bitv_factory.rs` lines 1-25 → `blood/edm-torrent/edm/torrent/bitv_factory.blood`. Write: `load`, `store_initial_check`. Name already in Blood, compare: `clear`. No Rust test found: write one from what the code says.
- [ ] **L2.052** `vendor/librqbit/src/bitv_factory.rs` lines 26-34 → `blood/edm-torrent/edm/torrent/bitv_factory.blood`. Write: `store_initial_check`. No Rust test found: write one from what the code says.
- [ ] **L2.053** `vendor/librqbit/src/chunk_tracker.rs` lines 1-115 → `blood/edm-torrent/edm/torrent/chunk_tracker.blood`. Write: `progress`, `total`, `compute_chunk_have_status`, `compute_queued_pieces_unchecked`. Name already in Blood, compare: `finished`. Tests: `test_compute_chunk_status` in `vendor/librqbit/src/chunk_tracker.rs`, `test_is_bare_info_hash` in `vendor/librqbit/src/session.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.054** `vendor/librqbit/src/chunk_tracker.rs` lines 116-204 → `blood/edm-torrent/edm/torrent/chunk_tracker.blood`. Write: `compute_queued_pieces`, `compute_selected_pieces`, `recalculate_per_file_bytes`, `get_lengths`. Name already in Blood, compare: `new`. Tests: `test_priority_pieces_checked_first` in `vendor/librqbit/src/piece_tracker.rs`, `test_take_inflight_nonexistent_piece_returns_none` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.055** `vendor/librqbit/src/chunk_tracker.rs` lines 205-235 → `blood/edm-torrent/edm/torrent/chunk_tracker.blood`. Write: `get_have_pieces`, `get_have_pieces_mut`, `reserve_needed_piece`, `get_hns`, `calc_hns`. Tests: `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.056** `vendor/librqbit/src/chunk_tracker.rs` lines 236-296 → `blood/edm-torrent/edm/torrent/chunk_tracker.blood`. Write: `iter_queued_pieces`, `is_piece_have`, `mark_piece_broken_if_not_have`, `mark_piece_downloaded`, `is_chunk_ready_to_upload`. Tests: `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `test_reserve_filters_by_peer_has_piece` in `vendor/librqbit/src/piece_tracker.rs`, `test_complete_piece` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.057** `vendor/librqbit/src/chunk_tracker.rs` lines 297-385 → `blood/edm-torrent/edm/torrent/chunk_tracker.blood`. Write: `get_remaining_bytes`, `mark_chunk_downloaded`, `update_only_files`, `get_selected_pieces`, `is_file_finished`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`.
- [ ] **L2.058** `vendor/librqbit/src/chunk_tracker.rs` lines 386-411 → `blood/edm-torrent/edm/torrent/chunk_tracker.blood`. Write: `is_finished`, `per_file_have_bytes`, `update_file_have_on_piece_completed`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_e2e_download_duplicate_pad_filenames` in `vendor/librqbit/src/tests/e2e_padded_files.rs`.
- [ ] **L2.059** `vendor/librqbit/src/piece_tracker.rs` lines 1-120 → `blood/edm-torrent/edm/torrent/piece_tracker.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `chunks`, `into_chunks`, `acquire_piece`, `reserve_piece`. Name already in Blood, compare: `new`. Uses: clock. Tests: `test_into_chunks_requeues_inflight` in `vendor/librqbit/src/piece_tracker.rs`, `test_reserve_piece_from_queue` in `vendor/librqbit/src/piece_tracker.rs`, `test_reserve_filters_by_peer_has_piece` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.060** `vendor/librqbit/src/piece_tracker.rs` lines 121-178 → `blood/edm-torrent/edm/torrent/piece_tracker.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `chunks`, `into_chunks`, `acquire_piece`, `reserve_piece`. Name already in Blood, compare: `new`. Uses: clock. Tests: `test_into_chunks_requeues_inflight` in `vendor/librqbit/src/piece_tracker.rs`, `test_reserve_piece_from_queue` in `vendor/librqbit/src/piece_tracker.rs`, `test_reserve_filters_by_peer_has_piece` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.061** `vendor/librqbit/src/piece_tracker.rs` lines 179-264 → `blood/edm-torrent/edm/torrent/piece_tracker.blood`. Write: `try_steal`, `take_inflight`, `mark_piece_hash_ok`, `mark_piece_hash_failed`, `release_pieces_owned_by`. Uses: clock. Tests: `test_complete_piece` in `vendor/librqbit/src/piece_tracker.rs`, `test_fail_piece_requeues` in `vendor/librqbit/src/piece_tracker.rs`, `test_release_pieces_owned_by_peer` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.062** `vendor/librqbit/src/piece_tracker.rs` lines 265-300 → `blood/edm-torrent/edm/torrent/piece_tracker.blood`. Write: `get_inflight`, `is_inflight`, `inflight_count`, `mark_chunk_downloaded`, `update_only_files`. Tests: `test_reserve_piece_from_queue` in `vendor/librqbit/src/piece_tracker.rs`, `test_release_pieces_owned_by_peer` in `vendor/librqbit/src/piece_tracker.rs`, `test_new_piece_tracker` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.063** `vendor/librqbit/src/piece_tracker.rs` lines 301-318 → `blood/edm-torrent/edm/torrent/piece_tracker.blood`. Write: `update_file_have_on_piece_completed`, `flush_have_pieces`. No Rust test found: write one from what the code says.
- [ ] **L2.064** `vendor/librqbit/src/file_ops.rs` lines 1-92 → `blood/edm-torrent/edm/torrent/file_ops.blood`. Write: `update_hash_from_file`, `initial_check`, `remaining`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.065** `vendor/librqbit/src/file_ops.rs` lines 93-185 → `blood/edm-torrent/edm/torrent/file_ops.blood`. Write: `mark_processed_bytes`. No Rust test found: write one from what the code says.
- [ ] **L2.066** `vendor/librqbit/src/file_ops.rs` lines 186-262 → `blood/edm-torrent/edm/torrent/file_ops.blood`. Write: `check_piece`. No Rust test found: write one from what the code says.
- [ ] **L2.067** `vendor/librqbit/src/file_ops.rs` lines 263-364 → `blood/edm-torrent/edm/torrent/file_ops.blood`. Write: `read_chunk`, `write_chunk`. No Rust test found: write one from what the code says.
- [ ] **L2.068** `vendor/librqbit/src/storage/filesystem/fs.rs` lines 1-76 → `blood/edm-torrent/edm/torrent/storage_filesystem_fs.blood`. Write: `create`, `clone_box`, `take_fs`, `pread_exact`, `pwrite_all`. Uses: files. Tests: `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`, `test_is_type_id_survives_boxing` in `vendor/librqbit/src/storage/mod.rs`.
- [ ] **L2.069** `vendor/librqbit/src/storage/filesystem/fs.rs` lines 77-124 → `blood/edm-torrent/edm/torrent/storage_filesystem_fs.blood`. Write: `pwrite_all_vectored`, `remove_file`, `ensure_file_length`, `remove_directory_if_empty`. Name already in Blood, compare: `take`. Uses: files. Tests: `test_pwrite_all_vectored` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`, `test_pwrite_all_vectored_past_2gib` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`, `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.070** `vendor/librqbit/src/storage/filesystem/fs.rs` lines 125-202 → `blood/edm-torrent/edm/torrent/storage_filesystem_fs.blood`. Write: `plain_relative`. Name already in Blood, compare: `init`. Uses: files. Tests: `a_torrents_file_name_must_stay_in_its_folder` in `vendor/librqbit/src/storage/filesystem/fs.rs`, `state_flattens_to_string_with_optional_paused` in `vendor/librqbit/src/torrent_state/stats.rs`.
- [ ] **L2.071** `vendor/librqbit/src/storage/filesystem/opened_file.rs` lines 1-63 → `blood/edm-torrent/edm/torrent/storage_filesystem_opened_file.blood`. Write: `pwrite_all_vectored`, `pread_exact`, `pwrite_all`. Uses: files, C. Tests: `test_pwrite_all_vectored` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`, `test_pwrite_all_vectored_past_2gib` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`.
- [ ] **L2.072** `vendor/librqbit/src/storage/filesystem/opened_file.rs` lines 64-111 → `blood/edm-torrent/edm/torrent/storage_filesystem_opened_file.blood`. Write: `pread_exact`, `pwrite_all`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **L2.073** `vendor/librqbit/src/storage/filesystem/opened_file.rs` lines 112-185 → `blood/edm-torrent/edm/torrent/storage_filesystem_opened_file.blood`. Write: `pwrite_all`, `pwrite_all_unvectored`, `new_dummy`, `take_clone`. Name already in Blood, compare: `new`. Tests: `test_pwrite_all_unvectored_past_2gib` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`.
- [ ] **L2.074** `vendor/librqbit/src/storage/filesystem/opened_file.rs` lines 186-221 → `blood/edm-torrent/edm/torrent/storage_filesystem_opened_file.blood`. Write: `lock_read`, `lock_write`, `try_mark_sparse`. No Rust test found: write one from what the code says.
- [ ] **L2.075** `vendor/librqbit/src/storage/filesystem/sparse.rs` lines 1-13 → `blood/edm-torrent/edm/torrent/storage_filesystem_sparse.blood`. Write: `mark_file_sparse`. Uses: files, C. No Rust test found: write one from what the code says.
- [ ] **L2.076** `vendor/librqbit/src/storage/middleware/write_through_cache.rs` lines 1-91 → `blood/edm-torrent/edm/torrent/storage_middleware_write_through_cache.blood`. Write: `create`, `is_type_id`, `clone_box`, `pread_exact`. Name already in Blood, compare: `new`. Tests: `test_is_type_id_survives_boxing` in `vendor/librqbit/src/storage/mod.rs`, `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.077** `vendor/librqbit/src/storage/middleware/write_through_cache.rs` lines 92-132 → `blood/edm-torrent/edm/torrent/storage_middleware_write_through_cache.blood`. Write: `pwrite_all`, `remove_file`, `ensure_file_length`, `remove_directory_if_empty`. Name already in Blood, compare: `take`. Tests: `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`, `test_take_inflight_nonexistent_piece_returns_none` in `vendor/librqbit/src/piece_tracker.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.078** `vendor/librqbit/src/storage/middleware/write_through_cache.rs` lines 133-146 → `blood/edm-torrent/edm/torrent/storage_middleware_write_through_cache.blood`. Write: `on_piece_completed`. Name already in Blood, compare: `init`. Tests: `state_flattens_to_string_with_optional_paused` in `vendor/librqbit/src/torrent_state/stats.rs`.
- [ ] **L2.079** `vendor/librqbit/src/storage/mod.rs` lines 1-81 → `blood/edm-torrent/edm/torrent/storage.blood`. Write: `create`, `create_and_init`, `is_type_id`, `clone_box`, `boxed`. Uses: files. Tests: `test_is_type_id_survives_boxing` in `vendor/librqbit/src/storage/mod.rs`, `test_the_defaulted_methods_survive_boxing` in `vendor/librqbit/src/storage/mod.rs`, `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.080** `vendor/librqbit/src/storage/mod.rs` lines 82-122 → `blood/edm-torrent/edm/torrent/storage.blood`. Write: `boxed`, `create`, `is_type_id`, `clone_box`. Tests: `test_is_type_id_survives_boxing` in `vendor/librqbit/src/storage/mod.rs`, `test_the_defaulted_methods_survive_boxing` in `vendor/librqbit/src/storage/mod.rs`, `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.081** `vendor/librqbit/src/storage/mod.rs` lines 123-147 → `blood/edm-torrent/edm/torrent/storage.blood`. Write: `is_type_id`, `clone_box`, `pread_exact`, `pwrite_all`. Name already in Blood, compare: `init`. Tests: `test_is_type_id_survives_boxing` in `vendor/librqbit/src/storage/mod.rs`, `state_flattens_to_string_with_optional_paused` in `vendor/librqbit/src/torrent_state/stats.rs`.
- [ ] **L2.082** `vendor/librqbit/src/storage/mod.rs` lines 148-177 → `blood/edm-torrent/edm/torrent/storage.blood`. Write: `pwrite_all_vectored`, `remove_file`, `remove_directory_if_empty`, `ensure_file_length`. Name already in Blood, compare: `take`. Tests: `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`, `test_take_inflight_nonexistent_piece_returns_none` in `vendor/librqbit/src/piece_tracker.rs`, `test_pwrite_all_vectored` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`.
- [ ] **L2.083** `vendor/librqbit/src/storage/mod.rs` lines 178-206 → `blood/edm-torrent/edm/torrent/storage.blood`. Write: `on_piece_completed`, `pread_exact`, `pwrite_all`, `pwrite_all_vectored`, `remove_file`. Tests: `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`, `test_pwrite_all_vectored` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`, `test_pwrite_all_vectored_past_2gib` in `vendor/librqbit/src/storage/filesystem/opened_file.rs`.
- [ ] **L2.084** `vendor/librqbit/src/storage/mod.rs` lines 207-232 → `blood/edm-torrent/edm/torrent/storage.blood`. Write: `ensure_file_length`, `remove_directory_if_empty`, `on_piece_completed`. Name already in Blood, compare: `take`, `init`. Tests: `test_take_inflight_nonexistent_piece_returns_none` in `vendor/librqbit/src/piece_tracker.rs`, `state_flattens_to_string_with_optional_paused` in `vendor/librqbit/src/torrent_state/stats.rs`.
- [ ] **L2.085** `vendor/librqbit/src/read_buf.rs` lines 1-128 → `blood/edm-torrent/edm/torrent/read_buf.blood`. Write: `read_handshake`, `is_contiguous`, `make_contiguous`, `as_slice_ranges`. Name already in Blood, compare: `new`. Tests: `test_ringbuf_make_contiguous` in `vendor/librqbit/src/read_buf.rs`, `test_ringbuf_ranges` in `vendor/librqbit/src/read_buf.rs`, `test_ringbuf_advance` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.086** `vendor/librqbit/src/read_buf.rs` lines 129-219 → `blood/edm-torrent/edm/torrent/read_buf.blood`. Write: `advance`, `is_full`, `unfilled_ioslices`, `read_message`. Uses: C. Tests: `test_ringbuf_advance` in `vendor/librqbit/src/read_buf.rs`, `offset` in `vendor/librqbit/src/read_buf.rs`, `can_read_long_metainfo_correctly` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.087** `vendor/librqbit/src/mse.rs` lines 1-97 → `blood/edm-torrent/edm/torrent/mse.blood`. Write: `prime`, `to_key_bytes`, `key_pair`, `shared_secret`, `cipher`. Tests: `the_constants_are_the_specifications` in `vendor/librqbit/src/mse.rs`, `an_encrypted_connection_for_another_torrent_is_refused` in `vendor/librqbit/src/mse.rs`.
- [ ] **L2.088** `vendor/librqbit/src/mse.rs` lines 98-144 → `blood/edm-torrent/edm/torrent/mse.blood`. Write: `padding`, `more`, `plaintext_refused`. Name already in Blood, compare: `find`, `fill`. Tests: `test_compute_chunk_status` in `vendor/librqbit/src/chunk_tracker.rs`, `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`.
- [ ] **L2.089** `vendor/librqbit/src/mse.rs` lines 145-216 → `blood/edm-torrent/edm/torrent/mse.blood`. Write: `initiate`. Tests: `an_encrypted_connection_carries_both_ways` in `vendor/librqbit/src/mse.rs`, `an_encrypted_connection_for_another_torrent_is_refused` in `vendor/librqbit/src/mse.rs`.
- [ ] **L2.090** `vendor/librqbit/src/mse.rs` lines 217-335 → `blood/edm-torrent/edm/torrent/mse.blood`. Write: `accept`. Tests: `an_encrypted_connection_carries_both_ways` in `vendor/librqbit/src/mse.rs`, `a_plaintext_handshake_is_passed_through_or_refused` in `vendor/librqbit/src/mse.rs`, `an_encrypted_connection_for_another_torrent_is_refused` in `vendor/librqbit/src/mse.rs`.
- [ ] **L2.091** `vendor/librqbit/src/mse.rs` lines 336-437 → `blood/edm-torrent/edm/torrent/mse.blood`. Write: `give_early`, `poll_read`, `poll_read_vectored`. Name already in Blood, compare: `new`. Tests: `poll_read` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.092** `vendor/librqbit/src/mse.rs` lines 438-492 → `blood/edm-torrent/edm/torrent/mse.blood`. Write: `drain`, `poll_write`, `poll_flush`, `poll_shutdown`. No Rust test found: write one from what the code says.
- [ ] **L2.093** `vendor/librqbit/src/peer_connection.rs` lines 1-44 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Write: `on_connected`, `should_send_bitfield`, `serialize_bitfield_message_to_buf`, `on_handshake`, `on_extended_handshake`. No Rust test found: write one from what the code says.
- [ ] **L2.094** `vendor/librqbit/src/peer_connection.rs` lines 45-54 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Write: `on_received_message`, `should_transmit_have`, `on_uploaded_bytes`, `read_chunk`, `update_my_extended_handshake`. No Rust test found: write one from what the code says.
- [ ] **L2.095** `vendor/librqbit/src/peer_connection.rs` lines 55-168 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Write: `client_name_and_version`, `with_timeout`. Name already in Blood, compare: `new`, `count`. Tests: `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `full_bitfield_counts_as_seeder_and_is_uncounted_on_disconnect` in `vendor/librqbit/src/torrent_state/live/peers/mod.rs`.
- [ ] **L2.096** `vendor/librqbit/src/peer_connection.rs` lines 169-248 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Write: `manage_peer_incoming`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.097** `vendor/librqbit/src/peer_connection.rs` lines 249-299 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Write: `manage_peer_outgoing`. No Rust test found: write one from what the code says.
- [ ] **L2.098** `vendor/librqbit/src/peer_connection.rs` lines 300-370 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Write: `connect_and_handshake`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.099** `vendor/librqbit/src/peer_connection.rs` lines 371-490 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `manage_peer`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.100** `vendor/librqbit/src/peer_connection.rs` lines 491-610 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `manage_peer`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.101** `vendor/librqbit/src/peer_connection.rs` lines 611-615 → `blood/edm-torrent/edm/torrent/peer_connection.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `manage_peer`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.102** `vendor/librqbit/src/peer_info_reader/mod.rs` lines 1-110 → `blood/edm-torrent/edm/torrent/peer_info_reader.blood`. Write: `read_metainfo_from_peer`, `piece_size`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.103** `vendor/librqbit/src/peer_info_reader/mod.rs` lines 111-223 → `blood/edm-torrent/edm/torrent/peer_info_reader.blood`. Write: `record_piece`, `should_send_bitfield`, `serialize_bitfield_message_to_buf`, `on_handshake`, `on_received_message`. No Rust test found: write one from what the code says.
- [ ] **L2.104** `vendor/librqbit/src/peer_info_reader/mod.rs` lines 224-270 → `blood/edm-torrent/edm/torrent/peer_info_reader.blood`. Write: `on_uploaded_bytes`, `read_chunk`, `on_extended_handshake`, `should_transmit_have`, `client_name_and_version`. Tests: `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`.
- [ ] **L2.105** `vendor/librqbit/src/torrent_state/initializing.rs` lines 1-75 → `blood/edm-torrent/edm/torrent/initializing.blood`. Write: `get_checked_bytes`, `request_pause`, `clear_pause_request`, `is_pause_requested`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.106** `vendor/librqbit/src/torrent_state/initializing.rs` lines 76-188 → `blood/edm-torrent/edm/torrent/initializing.blood`. Write: `try_start_check`, `finish_check`, `validate_fastresume`. No Rust test found: write one from what the code says.
- [ ] **L2.107** `vendor/librqbit/src/torrent_state/initializing.rs` lines 189-305 → `blood/edm-torrent/edm/torrent/initializing.blood`. Name already in Blood, compare: `check`. Uses: clock. Tests: `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `test_complete_piece` in `vendor/librqbit/src/piece_tracker.rs`, `test_fail_piece_requeues` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.108** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1-120 → `blood/edm-torrent/edm/torrent/live.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `make_piece_bitfield`, `get_chunks`, `get_pieces`, `get_pieces_mut`, `try_flush_bitv`. No Rust test found: write one from what the code says.
- [ ] **L2.109** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 121-220 → `blood/edm-torrent/edm/torrent/live.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `make_piece_bitfield`, `get_chunks`, `get_pieces`, `get_pieces_mut`, `try_flush_bitv`. No Rust test found: write one from what the code says.
- [ ] **L2.110** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 221-228 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `max_request_window`. No Rust test found: write one from what the code says.
- [ ] **L2.111** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 229-353 → `blood/edm-torrent/edm/torrent/live.blood`. Name already in Blood, compare: `new`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.112** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 354-444 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `spawn`, `down_speed_estimator`, `up_speed_estimator`, `add_incoming_peer`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.113** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 445-539 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `task_upload_scheduler`, `task_manage_incoming_peer`. No Rust test found: write one from what the code says.
- [ ] **L2.114** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 540-615 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `task_manage_outgoing_peer`. No Rust test found: write one from what the code says.
- [ ] **L2.115** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 616-690 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `task_peer_adder`, `torrent`, `info`, `info_hash`, `peer_id`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`, `handshake_split_across_reads_is_reassembled` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.116** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 691-716 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `file_ops`, `lock_read`, `lock_write`, `set_peer_live`, `get_uploaded_bytes`. No Rust test found: write one from what the code says.
- [ ] **L2.117** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 717-750 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `get_downloaded_bytes`, `get_approx_have_bytes`, `get_hns`, `transmit_haves`, `add_peer_if_not_seen`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.118** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 751-819 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `stats_snapshot`, `per_peer_stats_snapshot`, `wait_until_completed`, `on_fatal_error`. Name already in Blood, compare: `pause`. Tests: `test_into_chunks_requeues_inflight` in `vendor/librqbit/src/piece_tracker.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.119** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 820-904 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `update_only_files`, `is_finished`, `has_active_streams_unfinished_files`, `is_finished_and_no_active_streams`, `on_piece_completed`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.120** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 905-1022 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `disconnect_all_peers_that_have_full_torrent`, `reconnect_all_not_needed_peers`, `task_send_pex_to_peer`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.121** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1023-1077 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `on_connected`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.122** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1078-1183 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `on_received_message`, `serialize_bitfield_message_to_buf`, `on_handshake`, `on_uploaded_bytes`, `read_chunk`. No Rust test found: write one from what the code says.
- [ ] **L2.123** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1184-1282 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `on_extended_handshake`, `should_send_bitfield`, `should_transmit_have`, `update_my_extended_handshake`, `client_name_and_version`. Tests: `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`.
- [ ] **L2.124** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1283-1439 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `on_peer_died`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.125** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1440-1559 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `acquire_next_piece`, `on_download_request`. No Rust test found: write one from what the code says.
- [ ] **L2.126** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1560-1649 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `on_have`, `on_bitfield`, `wait_for_any_notify`, `wait_for_bitfield`, `wait_for_request_slot`. No Rust test found: write one from what the code says.
- [ ] **L2.127** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1650-1785 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `task_peer_chunk_requester`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.128** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1786-1858 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `on_i_am_choked`, `on_peer_interested`, `on_i_am_unchoked`, `on_received_piece`. No Rust test found: write one from what the code says.
- [ ] **L2.129** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1859-1978 → `blood/edm-torrent/edm/torrent/live.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_to_disk`. No Rust test found: write one from what the code says.
- [ ] **L2.130** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 1979-2031 → `blood/edm-torrent/edm/torrent/live.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `write_to_disk`. No Rust test found: write one from what the code says.
- [ ] **L2.131** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 2032-2105 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `send_metadata_piece`, `on_pex_message`, `is_choked`, `requested_inflight_count`, `can_send_request`. No Rust test found: write one from what the code says.
- [ ] **L2.132** `vendor/librqbit/src/torrent_state/live/mod.rs` lines 2106-2134 → `blood/edm-torrent/edm/torrent/live.blood`. Write: `lock_flow_control`, `request_slots_changed`, `notify_request_slots_changed`, `format_peer_client_name`. No Rust test found: write one from what the code says.
- [ ] **L2.133** `vendor/librqbit/src/torrent_state/live/peer/mod.rs` lines 1-136 → `blood/edm-torrent/edm/torrent/live_peer.blood`. Write: `new_live_for_incoming_connection`, `new_with_outgoing_address`, `reconnect_not_needed_peer`, `take_live_no_counters`. Name already in Blood, compare: `name`. Tests: `a_torrents_file_name_must_stay_in_its_folder` in `vendor/librqbit/src/storage/filesystem/fs.rs`, `test_the_defaulted_methods_reach_the_underlying_storage` in `vendor/librqbit/src/storage/middleware/timing.rs`, `test_e2e_download_duplicate_pad_filenames` in `vendor/librqbit/src/tests/e2e_padded_files.rs`.
- [ ] **L2.134** `vendor/librqbit/src/torrent_state/live/peer/mod.rs` lines 137-183 → `blood/edm-torrent/edm/torrent/live_peer.blood`. Write: `get_state`, `take_state`, `destroy`, `set_state`, `get_live`. No Rust test found: write one from what the code says.
- [ ] **L2.135** `vendor/librqbit/src/torrent_state/live/peer/mod.rs` lines 184-285 → `blood/edm-torrent/edm/torrent/live_peer.blood`. Write: `get_live_mut`, `idle_to_connecting`, `incoming_connection`, `connecting_to_live`, `set_not_needed`. No Rust test found: write one from what the code says.
- [ ] **L2.136** `vendor/librqbit/src/torrent_state/live/peer/mod.rs` lines 286-321 → `blood/edm-torrent/edm/torrent/live_peer.blood`. Write: `has_full_torrent`, `request_slots_changed`, `requested_inflight_count`, `add_inflight_request`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.137** `vendor/librqbit/src/torrent_state/live/peer/mod.rs` lines 322-375 → `blood/edm-torrent/edm/torrent/live_peer.blood`. Write: `remove_inflight_request`, `cancel_inflight_requests_for_piece`, `inflight_requests`, `inflight_requests_debug`. No Rust test found: write one from what the code says.
- [ ] **L2.138** `vendor/librqbit/src/torrent_state/live/peer/stats/atomic.rs` lines 1-83 → `blood/edm-torrent/edm/torrent/live_peer_stats_atomic.blood`. Write: `on_piece_completed`, `average_piece_download_time`, `reset_backoff`. Name already in Blood, compare: `backoff`. No Rust test found: write one from what the code says.
- [ ] **L2.139** `vendor/librqbit/src/torrent_state/live/peer/stats/snapshot.rs` lines 1-100 → `blood/edm-torrent/edm/torrent/live_peer_stats_snapshot.blood`. Name already in Blood, compare: `matches`. Tests: `handshake_cut_short_is_an_error` in `vendor/librqbit/src/read_buf.rs`, `poll_read` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.140** `vendor/librqbit/src/torrent_state/live/peers/mod.rs` lines 1-82 → `blood/edm-torrent/edm/torrent/live_peers.blood`. Write: `stats`, `add_if_not_seen`, `with_peer`, `with_peer_mut`, `with_live`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.141** `vendor/librqbit/src/torrent_state/live/peers/mod.rs` lines 83-132 → `blood/edm-torrent/edm/torrent/live_peers.blood`. Write: `with_live_mut`, `drop_peer`, `is_peer_not_interested_and_has_full_torrent`, `mark_peer_interested`, `update_bitfield`. Tests: `full_bitfield_counts_as_seeder_and_is_uncounted_on_disconnect` in `vendor/librqbit/src/torrent_state/live/peers/mod.rs`, `bitfield_completed_piece_by_piece_counts_as_seeder` in `vendor/librqbit/src/torrent_state/live/peers/mod.rs`, `seeders_are_counted_per_peer` in `vendor/librqbit/src/torrent_state/live/peers/mod.rs`.
- [ ] **L2.142** `vendor/librqbit/src/torrent_state/live/peers/mod.rs` lines 133-190 → `blood/edm-torrent/edm/torrent/live_peers.blood`. Write: `update_seeder_flag`, `mark_peer_connecting`, `reset_peer_backoff`, `mark_peer_not_needed`, `on_steal`. Tests: `bitfield_completed_piece_by_piece_counts_as_seeder` in `vendor/librqbit/src/torrent_state/live/peers/mod.rs`, `seeder_is_uncounted_when_peer_leaves_live_state` in `vendor/librqbit/src/torrent_state/live/peers/mod.rs`.
- [ ] **L2.143** `vendor/librqbit/src/torrent_state/live/peers/stats/mod.rs` lines 1-72 → `blood/edm-torrent/edm/torrent/live_peers_stats.blood`. Write: `counter`, `live_kind_counter`, `inc`, `dec`, `seeder_flag_changed`. No Rust test found: write one from what the code says.
- [ ] **L2.144** `vendor/librqbit/src/torrent_state/live/peers/stats/mod.rs` lines 73-82 → `blood/edm-torrent/edm/torrent/live_peers_stats.blood`. Write: `incdec`, `inc_steals`. No Rust test found: write one from what the code says.
- [ ] **L2.145** `vendor/librqbit/src/torrent_state/live/stats/snapshot.rs` lines 1-29 → `blood/edm-torrent/edm/torrent/live_stats_snapshot.blood`. Write: `average_piece_download_time`. No Rust test found: write one from what the code says.
- [ ] **L2.146** `vendor/librqbit/src/torrent_state/mod.rs` lines 1-147 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `assert_paused`, `disable_upload`. Name already in Blood, compare: `name`, `take`. Tests: `test_take_inflight_nonexistent_piece_returns_none` in `vendor/librqbit/src/piece_tracker.rs`, `a_torrents_file_name_must_stay_in_its_folder` in `vendor/librqbit/src/storage/filesystem/fs.rs`, `test_the_defaulted_methods_reach_the_underlying_storage` in `vendor/librqbit/src/storage/middleware/timing.rs`.
- [ ] **L2.147** `vendor/librqbit/src/torrent_state/mod.rs` lines 148-232 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `lengths`, `client_name_and_version`, `id`. Name already in Blood, compare: `new`, `name`. Tests: `test_compute_chunk_status` in `vendor/librqbit/src/chunk_tracker.rs`, `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`, `a_torrents_file_name_must_stay_in_its_folder` in `vendor/librqbit/src/storage/filesystem/fs.rs`.
- [ ] **L2.148** `vendor/librqbit/src/torrent_state/mod.rs` lines 233-258 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `shared`, `output_folder`, `with_metadata`, `info_hash`, `only_files`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`, `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`.
- [ ] **L2.149** `vendor/librqbit/src/torrent_state/mod.rs` lines 259-302 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `with_state`, `with_state_mut`, `with_chunk_tracker`, `live`, `live_wait_initializing`. Tests: `state_flattens_to_string_with_optional_paused` in `vendor/librqbit/src/torrent_state/stats.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_e2e_download_duplicate_pad_filenames` in `vendor/librqbit/src/tests/e2e_padded_files.rs`.
- [ ] **L2.150** `vendor/librqbit/src/torrent_state/mod.rs` lines 303-344 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `stop_with_error`. Name already in Blood, compare: `start`. No Rust test found: write one from what the code says.
- [ ] **L2.151** `vendor/librqbit/src/torrent_state/mod.rs` lines 345-472 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `_start`. No Rust test found: write one from what the code says.
- [ ] **L2.152** `vendor/librqbit/src/torrent_state/mod.rs` lines 473-592 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `is_paused`, `stats`, `wait_until_initialized`. Name already in Blood, compare: `pause`. Tests: `test_into_chunks_requeues_inflight` in `vendor/librqbit/src/piece_tracker.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.153** `vendor/librqbit/src/torrent_state/mod.rs` lines 593-685 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `wait_until_completed`, `update_only_files`, `spawn_fatal_errors_receiver`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.154** `vendor/librqbit/src/torrent_state/mod.rs` lines 686-725 → `blood/edm-torrent/edm/torrent/torrent_state.blood`. Write: `spawn_peer_adder`. No Rust test found: write one from what the code says.
- [ ] **L2.155** `vendor/librqbit/src/torrent_state/paused.rs` lines 1-29 → `blood/edm-torrent/edm/torrent/paused.blood`. Write: `update_only_files`, `hns`. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`.
- [ ] **L2.156** `vendor/librqbit/src/torrent_state/stats.rs` lines 1-132 → `blood/edm-torrent/edm/torrent/stats.blood`. Write: `progress_percent_human_readable`, `progress_bytes_human_readable`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.157** `vendor/librqbit/src/torrent_state/streaming.rs` lines 1-83 → `blood/edm-torrent/edm/torrent/streaming.blood`. Write: `current_piece`, `queue`, `next_id`, `register_waker`, `iter_next_pieces`. Tests: `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `test_reserve_piece_from_queue` in `vendor/librqbit/src/piece_tracker.rs`, `test_fail_piece_requeues` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.158** `vendor/librqbit/src/torrent_state/streaming.rs` lines 84-167 → `blood/edm-torrent/edm/torrent/streaming.blood`. Write: `next`, `wake_streams_on_piece_completed`, `drop_stream`, `streamed_file_ids`. No Rust test found: write one from what the code says.
- [ ] **L2.159** `vendor/librqbit/src/torrent_state/streaming.rs` lines 168-278 → `blood/edm-torrent/edm/torrent/streaming.blood`. Write: `poll_read`, `start_seek`, `poll_complete`. Uses: clock. Tests: `poll_read` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.160** `vendor/librqbit/src/torrent_state/streaming.rs` lines 285-382 → `blood/edm-torrent/edm/torrent/streaming.blood`. Write: `with_storage_and_file`, `streams`, `maybe_reconnect_needed_peers_for_file`, `is_file_finished`. Name already in Blood, compare: `stream`. Tests: `a_torrents_file_name_must_stay_in_its_folder` in `vendor/librqbit/src/storage/filesystem/fs.rs`, `test_browse` in `vendor/librqbit/src/upnp_server_adapter.rs`.
- [ ] **L2.161** `vendor/librqbit/src/torrent_state/streaming.rs` lines 383-405 → `blood/edm-torrent/edm/torrent/streaming.blood`. Write: `position`, `advance`, `set_position`, `len`. Tests: `test_ringbuf_advance` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.162** `vendor/librqbit/src/torrent_state/utils.rs` lines 1-73 → `blood/edm-torrent/edm/torrent/utils.blood`. Write: `atomic_inc`, `atomic_dec`, `timeit`. Name already in Blood, compare: `new`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.163** `vendor/librqbit/src/torrent_state/utils.rs` lines 98-112 → `blood/edm-torrent/edm/torrent/utils.blood`. Write: `timeit`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.164** `vendor/librqbit/src/session.rs` lines 1-120 → `blood/edm-torrent/edm/torrent/session.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `torrent_from_bytes`, `add_torrent`, `is_bare_info_hash`, `torrent_from_url`, `compute_only_files_regex`. Uses: network. Tests: `test_is_bare_info_hash` in `vendor/librqbit/src/session.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`, `test_browse` in `vendor/librqbit/src/upnp_server_adapter.rs`.
- [ ] **L2.165** `vendor/librqbit/src/session.rs` lines 121-199 → `blood/edm-torrent/edm/torrent/session.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `torrent_from_bytes`, `add_torrent`, `is_bare_info_hash`, `torrent_from_url`, `compute_only_files_regex`. Uses: network. Tests: `test_is_bare_info_hash` in `vendor/librqbit/src/session.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`, `test_browse` in `vendor/librqbit/src/upnp_server_adapter.rs`.
- [ ] **L2.166** `vendor/librqbit/src/session.rs` lines 200-319 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `compute_only_files`, `merge_two_optional_streams`. No Rust test found: write one from what the code says.
- [ ] **L2.167** `vendor/librqbit/src/session.rs` lines 320-369 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `into_handle`, `read_local_file_including_stdin`, `from_cli_argument`, `from_url`, `from_bytes`. Uses: files. Tests: `can_read_long_metainfo_correctly` in `vendor/librqbit/src/read_buf.rs`, `test_browse` in `vendor/librqbit/src/upnp_server_adapter.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.168** `vendor/librqbit/src/session.rs` lines 370-415 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `from_local_filename`, `into_bytes`, `default_json_persistence_folder`. Tests: `test_e2e_download_duplicate_pad_filenames` in `vendor/librqbit/src/tests/e2e_padded_files.rs`.
- [ ] **L2.169** `vendor/librqbit/src/session.rs` lines 521-572 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `torrent_file_from_info_bytes`, `cancellation_token`, `client_name_and_version`. Name already in Blood, compare: `new`. Tests: `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`.
- [ ] **L2.170** `vendor/librqbit/src/session.rs` lines 573-647 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `new_with_opts`. Tests: `test_browse` in `vendor/librqbit/src/upnp_server_adapter.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.171** `vendor/librqbit/src/session.rs` lines 648-767 → `blood/edm-torrent/edm/torrent/session.blood`. Part 1 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `persistence_factory`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **L2.172** `vendor/librqbit/src/session.rs` lines 768-887 → `blood/edm-torrent/edm/torrent/session.blood`. Part 2 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `persistence_factory`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **L2.173** `vendor/librqbit/src/session.rs` lines 888-933 → `blood/edm-torrent/edm/torrent/session.blood`. Part 3 of 3 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `persistence_factory`. Uses: network. No Rust test found: write one from what the code says.
- [ ] **L2.174** `vendor/librqbit/src/session.rs` lines 934-1022 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `check_incoming_connection`. No Rust test found: write one from what the code says.
- [ ] **L2.175** `vendor/librqbit/src/session.rs` lines 1023-1118 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `task_listener`, `task_upnp_port_forwarder`, `get_dht`, `merge_peer_opts`, `spawn`. Uses: clock. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.176** `vendor/librqbit/src/session.rs` lines 1119-1149 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `rs`, `with_torrents`. Name already in Blood, compare: `stop`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.177** `vendor/librqbit/src/session.rs` lines 1150-1256 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `add_torrent`, `get_default_subfolder_for_torrent`. Uses: network. Tests: `test_browse` in `vendor/librqbit/src/upnp_server_adapter.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.178** `vendor/librqbit/src/session.rs` lines 1257-1286 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `check_valid`. No Rust test found: write one from what the code says.
- [ ] **L2.179** `vendor/librqbit/src/session.rs` lines 1287-1406 → `blood/edm-torrent/edm/torrent/session.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `add_torrent_internal`. No Rust test found: write one from what the code says.
- [ ] **L2.180** `vendor/librqbit/src/session.rs` lines 1407-1480 → `blood/edm-torrent/edm/torrent/session.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `add_torrent_internal`. No Rust test found: write one from what the code says.
- [ ] **L2.181** `vendor/librqbit/src/session.rs` lines 1481-1597 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `get`, `delete`, `make_peer_rx_managed_torrent`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.182** `vendor/librqbit/src/session.rs` lines 1598-1697 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `make_peer_rx`, `try_update_persistence_metadata`, `unpause`, `update_only_files`. Name already in Blood, compare: `pause`. Uses: network. Tests: `test_update_only_files` in `vendor/librqbit/src/chunk_tracker.rs`, `test_a_piece_queued_during_its_hash_check_is_dequeued_when_it_passes` in `vendor/librqbit/src/chunk_tracker.rs`, `test_into_chunks_requeues_inflight` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.183** `vendor/librqbit/src/session.rs` lines 1698-1803 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `listen_addr`, `announce_port`, `resolve_magnet`, `create_and_serve_torrent`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_utp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.184** `vendor/librqbit/src/session.rs` lines 1804-1896 → `blood/edm-torrent/edm/torrent/session.blood`. Write: `remove_files_and_dirs`, `get`, `tracker_tls`. No Rust test found: write one from what the code says.
- [ ] **L2.185** `vendor/librqbit/src/session_persistence/json.rs` lines 1-123 → `blood/edm-torrent/edm/torrent/session_persistence_json.blood`. Write: `to_hash`, `flush`, `torrent_bytes_filename`, `bitv_filename`. Name already in Blood, compare: `new`. Uses: files. Tests: `test_list_gzipped` in `vendor/librqbit/src/ip_ranges.rs`, `offset` in `vendor/librqbit/src/read_buf.rs`, `an_encrypted_connection_carries_both_ways` in `vendor/librqbit/src/mse.rs`.
- [ ] **L2.186** `vendor/librqbit/src/session_persistence/json.rs` lines 124-243 → `blood/edm-torrent/edm/torrent/session_persistence_json.blood`. Write: `update_db`, `load`, `store_initial_check`. Name already in Blood, compare: `clear`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **L2.187** `vendor/librqbit/src/session_persistence/json.rs` lines 244-327 → `blood/edm-torrent/edm/torrent/session_persistence_json.blood`. Write: `next_id`, `delete`, `get`, `stream_all`, `store`. Uses: files. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.188** `vendor/librqbit/src/session_persistence/json.rs` lines 328-336 → `blood/edm-torrent/edm/torrent/session_persistence_json.blood`. Write: `update_metadata`. No Rust test found: write one from what the code says.
- [ ] **L2.189** `vendor/librqbit/src/session_persistence/mod.rs` lines 1-74 → `blood/edm-torrent/edm/torrent/session_persistence.blood`. Write: `info_hash`, `into_add_torrent`, `next_id`, `store`, `delete`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_create_torrent` in `vendor/librqbit/src/create_torrent_file.rs`, `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`.
- [ ] **L2.190** `vendor/librqbit/src/session_persistence/mod.rs` lines 75-99 → `blood/edm-torrent/edm/torrent/session_persistence.blood`. Write: `get`, `update_metadata`, `stream_all`, `serialize_info_hash`, `deserialize_info_hash`. No Rust test found: write one from what the code says.
- [ ] **L2.191** `vendor/librqbit/src/session_stats/mod.rs` lines 1-78 → `blood/edm-torrent/edm/torrent/session_stats.blood`. Write: `start_speed_estimator_updater`, `stats_snapshot`. Name already in Blood, compare: `new`. Uses: clock. No Rust test found: write one from what the code says.
- [ ] **L2.192** `vendor/librqbit/src/session_stats/snapshot.rs` lines 1-101 → `blood/edm-torrent/edm/torrent/session_stats_snapshot.blood`. Write: `as_prometheus`. No Rust test found: write one from what the code says.
- [ ] **L2.193** `vendor/librqbit/src/api.rs` lines 1-101 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `serialize`, `deserialize`, `expecting`, `visit_i64`, `visit_i128`. Tests: `can_read_long_metainfo_correctly` in `vendor/librqbit/src/read_buf.rs`, `poll_read` in `vendor/librqbit/src/read_buf.rs`, `state_flattens_to_string_with_optional_paused` in `vendor/librqbit/src/torrent_state/stats.rs`.
- [ ] **L2.194** `vendor/librqbit/src/api.rs` lines 102-178 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `visit_u128`, `visit_u64`, `visit_str`, `try_from`. Name already in Blood, compare: `parse`. Tests: `test_list_gzipped` in `vendor/librqbit/src/ip_ranges.rs`, `test_list_plaintext` in `vendor/librqbit/src/ip_ranges.rs`, `test_list_from_plaintext_file` in `vendor/librqbit/src/ip_ranges.rs`.
- [ ] **L2.195** `vendor/librqbit/src/api.rs` lines 179-241 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `session`, `mgr_handle`, `api_torrent_list`, `api_torrent_list_ext`. Name already in Blood, compare: `new`. Tests: `test_browse` in `vendor/librqbit/src/upnp_server_adapter.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_e2e_download_duplicate_pad_filenames` in `vendor/librqbit/src/tests/e2e_padded_files.rs`.
- [ ] **L2.196** `vendor/librqbit/src/api.rs` lines 242-302 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `api_torrent_details`, `api_session_stats`, `torrent_file_mime_type`, `api_peer_stats`, `api_torrent_action_pause`. No Rust test found: write one from what the code says.
- [ ] **L2.197** `vendor/librqbit/src/api.rs` lines 303-359 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `api_torrent_action_start`, `api_torrent_action_forget`, `api_torrent_action_delete`, `api_torrent_action_update_only_files`, `api_set_rust_log`. No Rust test found: write one from what the code says.
- [ ] **L2.198** `vendor/librqbit/src/api.rs` lines 360-474 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `api_log_lines_stream`, `api_add_torrent`, `api_dht_stats`. No Rust test found: write one from what the code says.
- [ ] **L2.199** `vendor/librqbit/src/api.rs` lines 475-561 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `api_dht_table`, `api_stats_v0`, `api_stats_v1`, `api_dump_haves`, `api_stream`. No Rust test found: write one from what the code says.
- [ ] **L2.200** `vendor/librqbit/src/api.rs` lines 562-621 → `blood/edm-torrent/edm/torrent/api.blood`. Write: `make_torrent_details`, `torrent_file_mime_type`. No Rust test found: write one from what the code says.
- [ ] **L2.201** `vendor/librqbit/src/api_error.rs` lines 1-59 → `blood/edm-torrent/edm/torrent/api_error.blood`. Write: `with_status`, `with_status_error`. No Rust test found: write one from what the code says.
- [ ] **L2.202** `vendor/librqbit/src/api_error.rs` lines 60-114 → `blood/edm-torrent/edm/torrent/api_error.blood`. Write: `torrent_not_found`, `not_implemented`, `dht_disabled`, `unauthorized`. Name already in Blood, compare: `status`. No Rust test found: write one from what the code says.
- [ ] **L2.203** `vendor/librqbit/src/api_error.rs` lines 121-220 → `blood/edm-torrent/edm/torrent/api_error.blood`. Write: `serialize`, `source`, `into_response`. Tests: `can_read_long_metainfo_correctly` in `vendor/librqbit/src/read_buf.rs`, `poll_read` in `vendor/librqbit/src/read_buf.rs`, `state_flattens_to_string_with_optional_paused` in `vendor/librqbit/src/torrent_state/stats.rs`.
- [ ] **L2.204** `vendor/librqbit/src/dht_utils.rs` lines 1-111 → `blood/edm-torrent/edm/torrent/dht_utils.blood`. Write: `read_metainfo_from_peer_receiver`. Tests: `read_metainfo_from_dht` in `vendor/librqbit/src/dht_utils.rs`.
- [ ] **L2.205** `vendor/librqbit/src/error.rs` lines 1-126 → `blood/edm-torrent/edm/torrent/error.blood`. Write: its types and constants. No Rust test found: write one from what the code says.
- [ ] **L2.206** `vendor/librqbit/src/file_info.rs` lines 1-38 → `blood/edm-torrent/edm/torrent/file_info.blood`. Write: `iter_piece_priorities`, `piece_range_usize`. Tests: `test_iter_piece_priorities` in `vendor/librqbit/src/file_info.rs`.
- [ ] **L2.207** `vendor/librqbit/src/limits.rs` lines 1-61 → `blood/edm-torrent/edm/torrent/limits.blood`. Write: `new_inner`, `acquire`, `get`. Name already in Blood, compare: `new`, `set`. Tests: `test_steal_only_pieces_peer_has` in `vendor/librqbit/src/piece_tracker.rs`.
- [ ] **L2.208** `vendor/librqbit/src/limits.rs` lines 62-84 → `blood/edm-torrent/edm/torrent/limits.blood`. Write: `prepare_for_upload`, `prepare_for_download`, `set_upload_bps`, `set_download_bps`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.209** `vendor/librqbit/src/limits.rs` lines 85-100 → `blood/edm-torrent/edm/torrent/limits.blood`. Write: `get_upload_bps`, `get_download_bps`, `get_config`. No Rust test found: write one from what the code says.
- [ ] **L2.210** `vendor/librqbit/src/listen.rs` lines 1-62 → `blood/edm-torrent/edm/torrent/listen.blood`. Write: `tcp_enabled`, `utp_enabled`. Uses: network. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.211** `vendor/librqbit/src/listen.rs` lines 78-182 → `blood/edm-torrent/edm/torrent/listen.blood`. Write: `accept`. Name already in Blood, compare: `start`. Uses: network. Tests: `offset` in `vendor/librqbit/src/read_buf.rs`, `an_encrypted_connection_carries_both_ways` in `vendor/librqbit/src/mse.rs`, `a_plaintext_handshake_is_passed_through_or_refused` in `vendor/librqbit/src/mse.rs`.
- [ ] **L2.212** `vendor/librqbit/src/listen.rs` lines 183-215 → `blood/edm-torrent/edm/torrent/listen.blood`. Write: `accept`. Tests: `an_encrypted_connection_carries_both_ways` in `vendor/librqbit/src/mse.rs`, `a_plaintext_handshake_is_passed_through_or_refused` in `vendor/librqbit/src/mse.rs`, `an_encrypted_connection_for_another_torrent_is_refused` in `vendor/librqbit/src/mse.rs`.
- [ ] **L2.213** `vendor/librqbit/src/merge_streams.rs` lines 1-14 → `blood/edm-torrent/edm/torrent/merge_streams.blood`. Write: `merge_streams`. No Rust test found: write one from what the code says.
- [ ] **L2.214** `vendor/librqbit/src/spawn_utils.rs` lines 1-59 → `blood/edm-torrent/edm/torrent/spawn_utils.blood`. Write: `block_in_place`, `block_in_place_with_semaphore`, `semaphore`. Name already in Blood, compare: `new`. No Rust test found: write one from what the code says.
- [ ] **L2.215** `vendor/librqbit/src/stat_gen.rs` lines 1-62 → `blood/edm-torrent/edm/torrent/stat_gen.blood`. Write: `snapshot`. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.216** `vendor/librqbit/src/stream_connect.rs` lines 1-120 → `blood/edm-torrent/edm/torrent/stream_connect.blood`. Part 1 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `connect`, `get_stat`, `with_stat`. Name already in Blood, compare: `parse`, `new`. Tests: `test_parse_socks5` in `vendor/librqbit/src/stream_connect.rs`, `test_parse_socks5h` in `vendor/librqbit/src/stream_connect.rs`, `test_parse_with_password` in `vendor/librqbit/src/stream_connect.rs`.
- [ ] **L2.217** `vendor/librqbit/src/stream_connect.rs` lines 121-187 → `blood/edm-torrent/edm/torrent/stream_connect.blood`. Part 2 of 2 of a long piece: if it cuts a type or a function in two, go on to its end and begin the next part there. Write: `connect`, `get_stat`, `with_stat`. Name already in Blood, compare: `parse`, `new`. Tests: `test_parse_socks5` in `vendor/librqbit/src/stream_connect.rs`, `test_parse_socks5h` in `vendor/librqbit/src/stream_connect.rs`, `test_parse_with_password` in `vendor/librqbit/src/stream_connect.rs`.
- [ ] **L2.218** `vendor/librqbit/src/stream_connect.rs` lines 188-211 → `blood/edm-torrent/edm/torrent/stream_connect.blood`. Write: `tcp_connect`, `stats`. Uses: network. Tests: `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`, `test_tcp_with_another_client` in `vendor/librqbit/src/tests/e2e_another_local_client.rs`.
- [ ] **L2.219** `vendor/librqbit/src/stream_connect.rs` lines 212-330 → `blood/edm-torrent/edm/torrent/stream_connect.blood`. Write: `connect`. Uses: clock. Tests: `offset` in `vendor/librqbit/src/read_buf.rs`, `can_read_long_metainfo_correctly` in `vendor/librqbit/src/read_buf.rs`, `_test_e2e_download_timeout_and_cleanups` in `vendor/librqbit/src/tests/e2e.rs`.
- [ ] **L2.220** `vendor/librqbit/src/vectored_traits.rs` lines 1-43 → `blood/edm-torrent/edm/torrent/vectored_traits.blood`. Write: `poll_read_vectored`, `read_vectored`. Tests: `poll_read` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.221** `vendor/librqbit/src/vectored_traits.rs` lines 44-104 → `blood/edm-torrent/edm/torrent/vectored_traits.blood`. Write: `poll_read_vectored`, `poll_read`, `into_vectored_compat`. Tests: `poll_read` in `vendor/librqbit/src/read_buf.rs`.
- [ ] **L2.222** `vendor/librqbit/src/vectored_traits.rs` lines 105-109 → `blood/edm-torrent/edm/torrent/vectored_traits.blood`. Write: `into_vectored_compat`. No Rust test found: write one from what the code says.
- [ ] **L2.223** `vendor/librqbit/src/watch.rs` lines 1-83 → `blood/edm-torrent/edm/torrent/watch.blood`. Write: `wait_until_cancelled`, `watch_adder`, `add_one`. Name already in Blood, compare: `new`, `cancel`. No Rust test found: write one from what the code says.
- [ ] **L2.224** `vendor/librqbit/src/watch.rs` lines 84-188 → `blood/edm-torrent/edm/torrent/watch.blood`. Write: `watch_thread`, `read_and_validate_magnet`, `read_and_validate_torrent`, `watch_cb`. Uses: files. No Rust test found: write one from what the code says.
- [ ] **L2.225** `vendor/librqbit/src/watch.rs` lines 189-227 → `blood/edm-torrent/edm/torrent/watch.blood`. Write: `watch_folder`. No Rust test found: write one from what the code says.

#### Files left for N1 and N3

For other systems only; they wait for Q4. Not work yet.

- `crates/edm-core/src/secretstore/android.rs`
- `crates/edm-desktop-base/src/platform/desktop/android.rs`
- `crates/edm-desktop-base/src/platform/desktop/linux.rs`
- `crates/edm-desktop-base/src/platform/desktop/windows.rs`
- `crates/edm-desktop-base/src/platform/login/linux.rs`
- `crates/edm-desktop-base/src/platform/login/windows.rs`
- `crates/edm-desktop-base/src/platform/metered/on_linux.rs`
- `crates/edm-desktop-base/src/platform/metered/on_windows.rs`
- `crates/edm-desktop-base/src/platform/taskbar/win.rs`
- `crates/edm-desktop-base/src/platform/tray_host/linux.rs`
- `crates/edm-net/src/clock/unix.rs`
- `crates/edm-net/src/clock/windows.rs`
- `crates/edm-net/src/second_path/unix.rs`
- `crates/edm-net/src/second_path/windows.rs`
- `crates/edm-shell/src/firewall.rs`
- `crates/edm-shell/src/platform/opener/android.rs`
- `crates/edm-shell/src/platform/opener/unix.rs`
- `crates/edm-shell/src/platform/opener/windows.rs`
- `crates/edm-shell/src/register/windows_keys.rs`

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
You move EDM to the Blood language, one small step at a time. Work in this repository, on the branch Blood-migration-check.
1. Run: python3 -I scripts/gaps-next.py
2. It prints YOUR STEP, READ FIRST, WHY and HOW. Do that one step, in the order HOW gives. Do not read docs/gaps.md whole.
3. Commit and push as HOW says. Then go back to 1, in the same turn.
Write only Blood, in blood/. Never change or delete anything in crates/. Never change a test so that it passes.
Do not stop after a step, do not write a summary, and do not ask me anything.
Only when the script prints LOOP: EMPTY, write as your last line, alone: LOOP: EMPTY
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


#Migration to latest (example 0.0.30)
BLOOD_TOOLCHAIN=local blood pkg update
# Commit package.lock (or add --allow-dirty) before applying rewrites
BLOOD_TOOLCHAIN=local blood rewrite --to 0.0.30 --from 0.0.28 --apply
blood load .
blood check && blood lint && blood test
