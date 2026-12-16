# AGENTS.md

EDM is a free download manager for Windows, macOS, Linux and Android, with a
browser extension (`crates/edm-catcher/`) that hands it the browser's
downloads. It is one Cargo workspace: `crates/*`, `tooling/xtask`; run cargo
from the root. This file only routes; it holds no content.

## Before any change

1. `docs/behaviour-contract.md`: what a person does and sees is fixed there.
   No change to it without the maintainer's approval in words, named in the commit.
2. `docs/current.md`: what EDM does now. It wins over any older doc, code
   comment or git history. Record every new or changed behaviour there.
3. `docs/gaps.md`: the work list. Take the top open row; with none open, run
   `cargo test --workspace`, check `git status` is clean, and stop.

## Where to go

| Task | Read |
|---|---|
| Rules for a change, performance, git, the working loop | `docs/_shared/rules.md` |
| Build, run, test, package (Windows notes too) | `docs/_shared/commands.md` |
| What a word in the code means | `docs/_shared/glossary.md` |
| Where the code lives, how the parts fit | `docs/how-it-works.md` |
| Which check proves what, and how to run it | `docs/testing.md` |
| Android | `docs/android.md` |
| Releasing | `docs/RELEASING.md` |
| Every other doc and what it is for | `docs/CONTEXT.md` |
| A codebase question | `graphify query "<question>"` first (graph in `graphify-out/`) |

## Always

- QA is `python3 scripts/human-qa.py` in a visible window, after any change to
  `crates/`, `assets/` or `extension/`; report every row.
- Name no other download manager: they are "reference A", "B", "C".
- `cargo fmt --all --check` and `cargo test --workspace` before each commit.
- Completed work goes in `CHANGELOG.md`; a closed row is deleted from `docs/gaps.md`.
