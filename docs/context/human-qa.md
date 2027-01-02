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

## The small progress window and automatic updates (issue 416)
On Linux under X11 a script checks the window: `python3 scripts/human-qa.py --headed --progress-window on`. It covers the window alone for a browser's download, the title's status, one decimal, the size and the pin after a restart. The pin is checked only on a real X11 desktop, not under Xwayland.

By hand, as no script reaches them:

| Where | Do | Expect |
|---|---|---|
| Windows, macOS | Turn on Options › General › Show progress when a download starts, start a download, press the pin, click another program's window | The small window stays over it. Pressed again, it goes behind |
| Windows, macOS | Hide EDM's window, start a download from the browser | Only the small window opens |
| Windows, macOS | Resize the small window and Options, quit EDM, open both again | Each opens at the size it was left, in the middle of the screen |
| Linux, Wayland | Start a download | Maximize is there and no pin |
| `.deb`, `.rpm`, macOS run from the disk image | Open Options › General | No "Install updates automatically" |
| AppImage, one version behind a published release | Turn on "Install updates automatically", with the update check on; wait for the message that EDM is ready; quit and open EDM | The same file now runs the new version (About); downloads and settings are kept |
| macOS, EDM.app in Applications, one version behind | The same | EDM.app is the new version, with one EDM.app in Applications and no disk image left mounted; downloads and settings are kept |
| Windows setup, one version behind | The same | The setup shows no window at the next start, and EDM opens as the new version |
| Either | The same, with the network cut during the update's download | EDM still opens as the old version |

## PR sign-off template (generate from `git diff` before opening a PR)
```markdown
## Tier 3 Human-QA Sign-off
### 1. What Kani Already Proved
- [ ] `./scripts/verify.sh --kani` passed (what it covers: `docs/context/kani.md`)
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
