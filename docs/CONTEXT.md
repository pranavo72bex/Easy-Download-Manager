# docs: what each file is for

Catalog only. Where two files disagree, `current.md` wins, then `behaviour-contract.md` for what a person sees.

| File | Role | What it holds |
|---|---|---|
| `current.md` | state | What EDM does now, and the decisions behind it |
| `gaps.md` | state | The work list: open rows only |
| `behaviour-contract.md`, `behaviour-baseline/` | contract | What a person does and sees; changed only with approval |
| `_shared/rules.md` | factory | Rules for a change, performance, the working loop |
| `_shared/commands.md` | factory | How to build, run, check and package |
| `_shared/glossary.md` | factory | The code's words |
| `how-it-works.md` | factory | Where the code lives, how the app and extension fit |
| `testing.md` | factory | Every check, what it proves, how to run it |
| `android.md` | factory | The Android app |
| `RELEASING.md` | factory | Cutting a release |
| `site-list.md` | factory | Sites checked in the human QA |
| `zoo.md` | generated | Server behaviours and what EDM does (`EDM_WRITE_ZOO=1`; do not edit) |
| `user-guide.md`, `guide/` | product | The Help menu's pages; read by the app and `xtask` |

At the root: `CHANGELOG.md` (completed work), `bench/README.md` (reference A's frozen benchmark).
