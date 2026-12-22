# PR Review Checklist

Attach this file when reviewing a git diff.

1. Check for hardcoded secrets or debug logs.
2. Check that new logic has unit tests.
3. Check for breaking API or database schema changes.
4. Confirm `./scripts/verify.sh` passes.

Project checks:
- No behaviour in `docs/behaviour-contract.md` changed without the maintainer's approval in words.
- `docs/current.md` records new or changed behaviour.
- UI changes include before/after screenshots in the PR description.
- No other download manager is named; use "reference A", "B", or "C".
- Shipped code has no `unwrap`, `expect`, or `panic`.
