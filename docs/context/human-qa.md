# Human-QA context

Scope: Tier 3 sign-off before a PR is opened. Source of truth: `docs/behaviour-contract.md`.

## Trusted Base Boundary
- Proved by Tier 2 (Kani): pure `edm-core` arithmetic, byte-range slicing, and retry/queue state invariants. Do not ask a human to re-test these claims.
- Unverified trusted base (must be checked in Tier 3 Human-QA):
  - `gpui` rendering and layout, window and dialog pictures.
  - OS filesystem and socket I/O, disk-space and permission errors.
  - Native menus and OS integration (tray, wake timers, notifications).
  - Browser extension messaging and caught downloads.
  - FFI and `unsafe` code (also run `cargo miri test` where applicable).
- Miri gate: any change that touches `unsafe` (the allocator in `crates/edm-core/src/memory.rs`, `download/space.rs`, `sandbox.rs`, `edm-net/src/wipe.rs`, OS/UI glue) must run `cargo miri test` for that crate. Kani does not check pointers, so a passing Tier 2 says nothing about it.

## Existing QA commands
- Visible window (main gate): `python3 scripts/human-qa.py`
  - Needs a debug build (`cargo build -p edm-gpui`), the extension (`sh scripts/package.sh`), Microsoft Edge, and network.
  - `--headed` runs EDM's own window under X11 (Linux only); `--headless` runs with no window (CI); `--save-baseline` saves approved window pictures.
  - The run fails if any contract row is not checked. A row it cannot reach is a failure, not a skip.
- Report a run: `python3 scripts/human-qa-report.py human-shots/linux-qa/human-qa.txt`
- Linux container run: `sh scripts/linux-human-qa.sh` (writes `human-shots/linux-qa/human-qa.txt`).
- One command gate: `./scripts/verify.sh --qa` (Tier 1 + Tier 2 + `human-qa.py` + sign-off reminder).
- Never edit `docs/behaviour-contract.md` without the maintainer's approval in words.

## PR sign-off template (generate from `git diff` before opening a PR)
```markdown
## Tier 3 Human-QA Sign-off
### 1. What Kani Already Proved
- [ ] `./scripts/verify.sh --kani` passed: `verify_slices_for`, `verify_plan`, `verify_pieces`, `verify_segment_span`, `verify_backoff`, `verify_segment_cursor`, `verify_segment_finished`, `verify_quick_nap`
- List any other passing harnesses. Do not ask a human to re-test these math/bounds claims.

### 2. What Humans Must Verify
- List concrete scenarios Kani cannot verify: CLI/UX behaviour, real I/O, network/disk errors, config edge cases.
- For `crates/`, `assets/`, or `extension/` changes: window flows, browser catching, real downloads, before/after screenshots.

### 3. Executable QA Steps
- [ ] `cargo build -p edm-gpui` → builds the debug binary
- [ ] `python3 scripts/human-qa.py` → every row of `docs/behaviour-contract.md` is checked
- [ ] Add exact commands and expected outputs for each scenario above
- [ ] Pass / [ ] Fail

### 4. Governance & Diff Audit
- [ ] No leftover debug logs or `eprintln!`
- [ ] No hardcoded secrets
- [ ] No unverified `unsafe`, `unwrap()`, or `expect()` in shipped code
- [ ] `docs/current.md` and `docs/gaps.md` are current
- [ ] No other download manager is named (use "reference A", "B", or "C")
```
