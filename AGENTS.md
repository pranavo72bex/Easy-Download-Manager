# Project Map (Agent-Agnostic)

## 3-Tier Verification Commands
- Tier 1 (Fast): `./scripts/verify.sh`
- Tier 2 (Kani Proof): `./scripts/verify.sh --kani`
- Tier 3 (Human-QA): `./scripts/verify.sh --qa` (see `docs/context/human-qa.md`)

## Hard Rules
- Never use `unsafe`, `unwrap()`, or `expect()` in library code without a `#[kani::proof]` or documented invariant.
- Never modify `Cargo.lock` or `.env` without asking.
- Keep work isolated to the current branch/worktree; create one with `./scripts/worktree.sh <branch>` and remove it with `./scripts/worktree.sh clean <branch>`. Never touch files outside your assigned scope.
- Every change must pass Tier 1, pass Tier 2 on core logic, and produce a Tier 3 Human-QA report before PR creation.
- Never change `docs/behaviour-contract.md` without the maintainer's approval in words.
- Name no other download manager: use "reference A", "B", or "C".
- Record new or changed behaviour in `docs/current.md` and keep `docs/gaps.md` current.
- Moving EDM to Blood: run `python3 -I scripts/gaps-next.py`. It prints the one next step and how to do it. Do not read `docs/gaps.md` whole.
- Run `python3 scripts/human-qa.py` in a visible window after changing `crates/`, `assets/`, or `extension/`.

## Context Slices (Attach ONLY the 1 file matching your current task)
- Editing `crates/edm-core`: `docs/context/core.md`
- Editing `crates/edm-gpui`: `docs/context/gpui.md`
- Editing `crates/edm-catcher`: `docs/context/catcher.md`
- Editing `crates/edm-shell`: `docs/context/shell.md`
- Writing/fixing Kani proofs: `docs/context/kani.md`
- Preparing Human-QA / PR review: `docs/context/human-qa.md`
- Reviewing a PR: `docs/context/pr-review.md`

## Response Format
- Before writing code, list the exact files and functions you will change (max 5 lines).
- Output unified diffs or changed functions only—never rewrite untouched parts of a file.
