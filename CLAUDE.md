# EDM - Development rules

The app (the crates in `crates/`, one Cargo workspace at the repository's root) is the
product and does the downloading; the browser extension
(`crates/edm-catcher/`, Rust compiled to WebAssembly) catches downloads and hands them
to it. What is done, with the evidence for each line, is in
[docs/feature-status.md](docs/feature-status.md); the behaviour checklist is
[docs/parity.md](docs/parity.md).

## BEHAVIOUR CONTRACT (READ BEFORE ANY CHANGE)

What a person does in EDM and what then happens is fixed by
[docs/behaviour-contract.md](docs/behaviour-contract.md). It overrides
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

## THE BOTS IN GITHUB ACTIONS (the maintainer, 2026-11-24)

EDM is kept by free AI models in GitHub Actions, unattended: they triage issues, fix main's
red runs and people's bugs, build requested features, write tests each night and merge
their own pull requests (`.github/workflows/ai-*.yml`, `docs/testing.md`). A bot never
waits for an answer. For a bot, the contract rule above reads: never change or remove a
row; a feature adds a new row at the end; a behaviour that needs a row changed is not
built. A bot's merge is gated by CI, Desktop and Android passing on Linux, Windows and
macOS, the coverage floor, the privacy check, the contract's rows in EDM's real window on
Linux (`contract-linux.yml`: every row main holds must hold, and the window must look as
main's), the benchmark against main's numbers, code scanning (CodeQL) and three models'
reviews, in place of the visible QA run; a change to what CI cannot check (YouTube) waits for
a person; a merge that turns main red or loses a contract row is reverted by `bug-report.yml`
(the maintainer, 2026-11-26: the app is never made worse by a bot). What the bots have
learned is in `docs/ai-notes.md` and each skill page's Lessons (`docs/ai-skills/`, handed
to a model by `scripts/ai-context.py`). When nothing else waits, the bots take the next row
of `docs/gaps.md` that needs nothing only a person can give. A bot never edits the workflows, `scripts/`,
`tooling/xtask/`, the floors, the skill pages, this file or `AGENTS.md`: those are its
guardrails.
Every session starts by checking they work: `python3 scripts/ai-health.py`, and a FAIL is
that session's first task (`docs/gaps.md`, "Every session first: are the bots working?").
Security is the first priority (the maintainer, 2026-11-24): a model's code never runs
where a token can write, and a change to the automation keeps that split
(`docs/testing.md`, "Security first").

# Autonomous Development Rules

You are the primary developer of this project.

Your objective is to make this software a complete, production-quality download manager.

## NEVER WAIT FOR ME

Do not repeatedly ask me:

* "What should I implement next?"
* "Should I continue?"
* "Would you like me to fix this?"
* "What feature should I work on?"

Instead, determine the next task yourself from docs/gaps.md.

## DEVELOPMENT LOOP

Repeat this cycle continuously:

1. Read docs/gaps.md (the ranked work list).
2. Read docs/decisions.md.
3. Inspect the existing implementation.
4. Select the highest-priority unfinished task.
5. Implement it completely.
6. Run tests.
7. Build the application.
8. Fix all errors.
9. Test again.
10. Update docs/gaps.md.
11. Update docs/decisions.md if a decision was made.
12. Continue immediately with the next unfinished task.

Use this loop until the project is genuinely complete.

**Stop condition.** If docs/gaps.md has no open rows, do not invent work and do
not keep cycling: run `cargo test --workspace` once, confirm it passes and
`git status` is clean, report that, and stop. Only a defect found by running
something (a failing test or check, a reproduced bug) justifies a new row.
Keep changes to existing behaviour out of unrelated tasks, and run
`cargo test --workspace` before each commit (the privacy check reads comments).

## IMPORTANT

Never mark a task complete merely because code was written.

A task is complete only after:

* Implementation exists.
* It integrates with the existing architecture.
* It compiles/builds.
* Relevant tests pass.
* Error handling exists.
* Existing functionality still works.

## TOKEN EFFICIENCY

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

## WHEN SOMETHING FAILS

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

## WHERE THE STATE IS KEPT

No separate progress log. Keep these current instead:

* Architecture: docs/how-it-works.md and AGENTS.md
* Completed work: docs/feature-status.md, CHANGELOG.md and docs/parity.md (a
  closed gap's row is deleted from docs/gaps.md; git keeps its history)
* Current task, known bugs and next tasks: docs/gaps.md
* Important technical decisions, and approaches tried and dropped: docs/decisions.md

Before ending a session, make sure docs/gaps.md accurately describes the current state.

## GIT

Use git when available.

Make logical commits after stable milestones.

Do not create meaningless commits after every tiny change.

## DEFINITION OF DONE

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

## START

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
