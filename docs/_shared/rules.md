# Rules for working on EDM

The behaviour contract, the rules for a change, and the working loop. `docs/behaviour-contract.md` overrides everything here.

## The behaviour contract

What a person does in EDM and what then happens is fixed by
[docs/behaviour-contract.md](../behaviour-contract.md). It overrides
everything below, the work list included:

* Do not change any behaviour in that list unless the maintainer has
  approved that change in words. Fixing a bug in it is a change: ask first.
* An approved change edits its row (and `docs/behaviour-baseline/` if the
  window changes) in the same commit, and the commit names the approval.
* Do not change the window, its layout, dialogs or wording to make work
  easier.
* QA means the whole list: `python3 scripts/human-qa.py`, in a visible
  window, never headless and never a part of it. Run it before a merge and
  after any change to `crates/`, `assets/` or `extension/`. It fails when a
  row fails or was not checked; report every row it prints.
* Name no other download manager in code, comments or docs: the reference
  apps are "reference A", "reference B" and "reference C". One exception
  (the maintainer, 2026-11-23): README.md's benchmark comparison table may
  name them, with the version, machine and date of each measurement.

**Wired is not working.** A control that calls a command proves the call,
not the download. A behaviour counts as working only when a test or a
recorded run checks the outcome — bytes on disk, a hash, a state that
survives a restart. Everything else is `PARTIAL`, `NOT VERIFIED` or
`BLOCKED`, with the reason.

## Rules for a change

0. What a person does and sees is fixed by `docs/behaviour-contract.md`:
   no row of it changes without the maintainer's approval in words, and QA
   is `python3 scripts/human-qa.py` run whole in a visible window, which
   fails on any row failed or not checked.
1. Reproduce first: a failing test against the local server in
   `crates/edm-core/tests/common`, or a recorded run.
2. One defect per change. No drive-by refactors.
3. Never report `Completed` for bytes that were not all received and
   finalised; never let a remote name escape the download folder.
4. Tests use their own temporary directories. Nothing touches a real
   Downloads folder, browser profile or credential.
5. No DRM, paywall, login or CAPTCHA circumvention, and no site-specific
   extraction: YouTube pages are read by EDM itself, other sites by the browser extension.
6. Free means free: no paid service, no analytics, no crash reporting, no
   telemetry. `cargo xtask privacy` enforces it; do not weaken it.
7. Shipped code does not `unwrap`, `expect` or `panic`; a new reader of
   outside input gets a property test in its crate's `tests/fuzz.rs`.
8. Keep modules small and by concern: a source file over 800 lines, or a
   function over 150, fails `cargo xtask layers`, but for those over when the
   gate came in, named in `tooling/xtask/size-baseline.txt` and
   `fn-baseline.txt`, which may only shrink (`cargo xtask size-baseline`
   lowers them); no file passes 2,500. One layout: a module with children is `foo.rs`
   beside `foo/`, never `foo/mod.rs`. A module's tests go in `tests.rs`
   beside it (`foo.rs` with `foo/tests.rs`), or a `<what>_tests.rs` there
   for a second set; an inline `#[cfg(test)] mod` of over 100 lines fails
   `cargo xtask layers`. The privacy and translation scans skip those files
   by name, so a test's made-up address or string is not taken for shipped
   code.
9. Where a person's files live (home, Downloads, `%LOCALAPPDATA%`, the XDG
   folders, `~/Library/...`) is asked of `edm_core::folders` alone: `cargo
   xtask layers` refuses the `dirs` crate, `"HOME"`, `"USERPROFILE"`,
   `"APPDATA"`, `"LOCALAPPDATA"`, `"XDG_CONFIG_HOME"`, `"XDG_DATA_HOME"`
   and the `Library` folders anywhere else in shipped code.
10. What tests share is in `crates/edm-test-support`, named only in
   `[dev-dependencies]`; a `#[path]` that reaches out of its crate's folder
   fails `cargo xtask layers`.
11. Update `docs/current.md` and `docs/gaps.md` with the exact
   command and result. Never record a run that did not happen.
12. Shipped code logs with `edm_core::note!(error | warn | info, "…", values)` (edm-net's
   `log.rs`; `crate::note!` inside edm-core, `edm_net::note!` in edm-net), which writes the
   level and the words on standard error, never `eprintln!`. What a command-line mode
   answers the person (`--help`, a typo, `--register`) is printed by that mode itself. A
   wait, a timeout or a poll interval is a named `const` with a doc comment, not a
   `Duration` written inline.
17. A change to the window, a dialog, Options, or any screen a person sees must include
   before/after screenshots of every affected screen in the PR description (attached there,
   not kept in the repository; the README's pictures and `docs/behaviour-baseline/` are retaken
   by their scripts instead). This is compulsory for all, including bots: no screenshot, no UI
   change, no review; a reviewer must be able to tell what changed by looking at them without
   building.

## Rules for performance and platform work

These come from the maintainer's optimization spec of 2026-11-11.

1. The engine never imports GPUI or any other window toolkit. `edm-core`,
   `edm-shell`, `edm-desktop-base` and `edm-protocol` stay free of them, and
   `cargo xtask layers` refuses a change that breaks this.
2. Render functions and event handlers never block. This rules out the file
   system, the network, `Backend` calls that `block_on` the engine, a
   synchronous file dialog, and a lock held across slow work. What takes
   time runs on the runtime or a worker, and its answer comes back to the
   window.
3. One download's progress never rebuilds the whole window's state. Read
   what changed and redraw only what shows it. A wake that changed nothing
   on screen draws nothing.
4. Queues of progress or telemetry are bounded or coalesced (latest value
   per download). Lifecycle events are the exception: they are kept and
   never dropped.
5. Shared crates hold no platform behaviour without a reason. Platform code
   sits behind `edm_shell::app::platform::Platform`, or in a module of its
   own whose small API is the same on every system.
6. Before adding an abstraction, find the one that already does the job
   (`docs/how-it-works.md`, `cargo xtask layers`) and weigh using it. Two of
   anything is a cost each later change pays.
7. No `unsafe` without a `// SAFETY:` comment that states its invariants
   (clippy enforces the comment), and no new unsafe block without a
   reviewer's reading. Prefer a safe crate that already does it.
8. No new dependency without saying, in the commit, why the ones already in
   `Cargo.lock` cannot do it, and what it adds to the build time and the
   binary. Its version goes once in `Cargo.toml`'s
   `[workspace.dependencies]`; a crate writes `name.workspace = true` with
   its own features (`cargo xtask layers` refuses a version in a crate).
   A crate `Cargo.lock` holds in more than one version is a double: no new
   one, and none in more versions than `tooling/xtask/doubles-baseline.txt`
   lists (`cargo xtask layers`); the list only shrinks
   (`cargo xtask doubles-baseline` shortens it).
9. Every task spawned has an owner that can cancel it, and a plan for when
   EDM quits. A task that is simply dropped with the runtime does not count
   as stopped.
10. Every optimization comes with its measurement before and after: the
    benchmark (`bench/`), `scripts/ui-bench.py`, `scripts/memory-check.py`
    or a profile. A change justified by reasoning alone is not an
    optimization.
11. What a person sees and does is kept unless the maintainer has approved
    the change (rule 0 above).
12. Engine or infrastructure work changes nothing in the window's design,
    layout or wording.
13. Public APIs are narrow and say their invariants. `missing_docs` is on in
    every crate.
14. A bug found gets a regression test first (rule 1 above).
15. Compiling for a system is not supporting it. A platform claim needs a
    run on that system: a check, `human-qa.py`, or a person's run recorded
    in `docs/gaps.md`.
16. A comment says why the code is so, not which work-list row it came from: a
    closed row is deleted from `docs/gaps.md`, so its id in a comment leads
    nowhere. The row id goes in the commit message, and `git log -S` finds the
    row if it is wanted. `python3 scripts/comment-rows-check.py` counts the
    comments that name a row `docs/gaps.md` no longer has; the count is held at
    `docs/comment-rows-floor.txt` and only falls.

An optimization goes in this order. Read the architecture and the
dependencies it touches. Find the hot path by measuring, and take a baseline
with the same command you will run afterwards. State a hypothesis, then make
the smallest change that tests it. Run the unit and integration tests, then
the same benchmark (medians of three or more runs), and look for side effects
on memory, CPU and binary size. Build and test on every system the change
touches. Its row in `docs/gaps.md` and an entry in `docs/current.md` then
say:

- the problem, and the evidence for it
- the files and modules changed, and any effect on the architecture
- the numbers before and after, and the commands that produced them
- the systems it was tested on
- what it costs, what it does not fix, and whether it needs more profiling

## Working loop for a coding agent

You are the primary developer of this project.

Your objective is to make this software a complete, production-quality download manager.

### NEVER WAIT FOR ME

Do not repeatedly ask me:

* "What should I implement next?"
* "Should I continue?"
* "Would you like me to fix this?"
* "What feature should I work on?"

Instead, determine the next task yourself from docs/gaps.md.

### DEVELOPMENT LOOP

Repeat this cycle continuously:

1. Read docs/current.md, then docs/gaps.md (the work list).
3. Inspect the existing implementation.
4. Select the highest-priority unfinished task.
5. Implement it completely.
6. Run tests.
7. Build the application.
8. Fix all errors.
9. Test again.
10. Update docs/gaps.md.
11. Update docs/current.md if a behaviour or decision changed.
12. Continue immediately with the next unfinished task.

Use this loop until the project is genuinely complete.

**Stop condition.** If docs/gaps.md has no open row a bot may take, take a round of its
"The improvement loop". Do not invent work: when that section says to stop, run
`cargo test --workspace` once, confirm it passes and `git status` is clean, report
that, and stop. Only a defect found by running something (a failing test or check, a
reproduced bug) or a number measured in that loop justifies a new row.
Keep changes to existing behaviour out of unrelated tasks, and run
`cargo test --workspace` before each commit (the privacy check reads comments).

### IMPORTANT

Never mark a task complete merely because code was written.

A task is complete only after:

* Implementation exists.
* It integrates with the existing architecture.
* It compiles/builds.
* Relevant tests pass.
* Error handling exists.
* Existing functionality still works.

### TOKEN EFFICIENCY

Do not waste tokens explaining obvious work.

Prefer:

IMPLEMENT → TEST → FIX → CONTINUE

rather than:

EXPLAIN → ASK → WAIT

Keep responses extremely concise.

Spend the available context primarily on:

* Reading code
* Writing code
* Running tests
* Debugging
* Improving architecture

### WHEN SOMETHING FAILS

Do not stop and ask me.

Investigate the failure yourself.

Try:

1. Read the error.
2. Inspect relevant source.
3. Identify the root cause.
4. Fix it.
5. Run the test again.
6. Try another approach if necessary.

Only stop if the problem genuinely requires information or credentials that you cannot obtain.

### WHERE THE STATE IS KEPT

No separate progress log. Keep these current instead:

* Architecture: docs/how-it-works.md and docs/_shared/
* What EDM does now, and the decisions behind it: docs/current.md
* Completed work: CHANGELOG.md (a closed gap's row is deleted from docs/gaps.md;
  git keeps its history)
* Current task, known bugs and next tasks: docs/gaps.md

Before ending a session, make sure docs/gaps.md accurately describes the current state.

### GIT

Use git when available.

Make logical commits after stable milestones.

Do not create meaningless commits after every tiny change.

### DEFINITION OF DONE

Do not declare the project finished until:

* Core downloader works reliably.
* Downloads can resume.
* Multiple connections work correctly.
* Network failures recover correctly.
* Browser integration works.
* UI works end-to-end.
* Download queue works.
* Settings work.
* Tests cover critical functionality.
* Production builds succeed.
* Major known bugs are fixed.

If docs/gaps.md still contains important unfinished tasks, continue working.

### START

Immediately inspect the repository.

Create docs/gaps.md if it does not exist.

Then begin implementing the highest-priority task.

After completing it, automatically continue to the next task.

Do not wait for another user message.

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, run `graphify query "<question>"` before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. Read raw files only for lines the graph or an earlier read already located. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
