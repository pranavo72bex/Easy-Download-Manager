# How EDM's bots iterate and improve

Each time a free model writes code for EDM, the run follows this loop. What one run learns
feeds the next, so each iteration writes better code than the last.

## The loop (per task)

```
1. claim     The issue is labelled bot:working. No code is touched yet.
2. context   scripts/ai-context.py writes .bot/context.md: which part of EDM, the skill
             pages to read, the files that matter, how to test, and — new — the lessons
             earlier runs learned for this area (docs/ai-skills/* Lessons and
             docs/ai-notes.md).
3. work      A free model (Kilo Code's gateway, no key needed) reads .bot/context.md and
             writes the change. Two tries per model: a change that fails the checks goes
             back to the same model with exactly what failed (compile error, rule broken,
             failing test beside main's own).
4. check     The change is held to what CI holds main to: cargo fmt, clippy -D warnings,
             xtask layers/headers/privacy, the whole test run, coverage floor. Guardrails
             (ai_guard) forbid touching scripts/, tooling/xtask/, CLAUDE.md, AGENTS.md,
             docs/behaviour-contract.md, removing tests, symlinks.
5. publish   A trusted job (no model) applies the patch with git, re-runs ai_guard, commits
             and opens a pull request labelled bot:automerge. CI and Desktop run on the
             branch; ai-merge.yml merges it when they and a review pass.
6. learn     scripts/ai-lesson.sh asks a free model for ONE fact this run teaches, dated,
             added under that skill page's "Lessons" (or docs/ai-notes.md), kept only if
             ai-skills-check.py still passes. Runs for every task type: ci, bug, feature,
             improve, revise.
```

## How each iteration gets better

| What feeds forward | Where it lives | How the next run uses it |
|---|---|---|
| Past lessons for this area | `docs/ai-skills/<area>.md` › "Lessons" | Injected into `.bot/context.md` by `scripts/ai-context.py` (`lessons_for`) |
| What failed last time | `.bot/check.log` (per run) | Sent back to the same model on try 2 (`ai_what_failed`) |
| Main's own failing tests | `.bot/baseline.txt` (outside the checkout) | A change that fails a test main already fails is not refused; any new failure is |
| What a model may not touch | `ai_guard` (in `scripts/ai-agent.sh`) | Checked before build; a forbidden change is refused without running the model again |
| What earlier runs learned generally | `docs/ai-notes.md` | Read by every bot (triage, fix, test) via context |

## Rules every iteration must follow

- No `unwrap`, `expect`, `panic!` in shipped code; a new reader of outside input gets a
  property test in its crate's `tests/fuzz.rs`.
- Tests write only in their own temporary directories and reach only 127.0.0.1.
- A wait or timeout is a named `const` with a doc comment, never an inline `Duration`.
- No `foo/mod.rs`: a module with children is `foo.rs` beside `foo/`.
- Inline `#[cfg(test)]` modules stay under 100 lines; larger ones move to a standalone file.
- Files over 800 lines or functions over 150 fail `cargo xtask layers`.
- EDM does not use yt-dlp; no yt-dlp dependency, workflow, or test case is introduced.
- No behaviour in `docs/behaviour-contract.md` changes without the maintainer's approval.

## Token discipline

A free model's quota ends long before it reads a file twice. The context gives:

1. The task (exact words), first
2. How to work, in five steps
3. Which part of EDM, the skill pages for it (in winning order)
4. Outlines of the files it names (fn, struct, enum, trait, impl, const with line and visibility)
5. A test to copy (the head of the nearest test file)
6. The window harness's public methods (if the window is touched)
7. The files that mention the task's words, their last commits
8. How to test this part
9. **Lessons earlier runs learned** (relevant ones only, max 6)
10. A map of the crate (each file, its module comment)

Everything after #9 is cut at 60,000 characters.

## Where the work list lives

`docs/gaps.md` is the ranked work list. A bot takes a row marked `· bot`, `· split` (its steps),
or `· after X` once X is done. A row that needs a person (`· person`), a real phone, a Mac,
a Windows laptop, the bench, or a certificate is not a bot's. When a step is done its row is
deleted; git keeps it. `scripts/gaps-check.py` validates the shape (CI runs it).

## Safety

- The model's step holds no GitHub token and no model key; it runs as an unprivileged user.
- Network access, telemetry, process spawning, `unsafe`, and reading files outside the
  feature's needs are refused.
- Nothing is committed or pushed automatically; the trusted publish job holds the write
  token and never builds or runs the model's code.
- A bot never changes or removes a row of `docs/behaviour-contract.md`; a new behaviour
  adds a row at the end.
