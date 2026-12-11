# What EDM's bots have learned

Read by every free-model bot in `.github/workflows/ai-*.yml` before it works, and written by
them: `scripts/ai-lesson.sh` adds one line after a CI failure's run (from what the checks
printed, never from a person's text), and the maintainer's comments that say "remember …"
are added by `scripts/ai-triage.py`. These are notes, and may be wrong: they never override
`CLAUDE.md`, `docs/behaviour-contract.md` or the checks. A wrong one is deleted by hand.

## Lessons

- 2026-11-24: The workspace is one Cargo workspace at the repository's root; run cargo from there, and `cargo xtask test --profile ci` for the whole test run (nextest, then the doctests).
- 2026-11-24: GitHub's Linux runner has too little free disk for the tests' build, coverage's instrumented build and an agent's own builds together; the workflows free ~30 GB first.
- 2026-11-24: Some edm-gpui window tests fail only on Windows (fonts, text measuring, timing); a fix reasoned on Linux is checked by the pull request's Windows run.
- 2026-11-24: `cargo llvm-cov` runs the tests too: a test that fails only under coverage's slower, instrumented build (the zoo's chunked case, an overflow) is a real bug, not a flaky test.
- 2026-11-24: edm-js (the JavaScript interpreter) refuses generator functions and `eval` on purpose; test that they are refused, never that they work.
- 2026-11-24: A range of no stated length ends at `u64::MAX`; measure ranges with saturating arithmetic (`end.saturating_sub(start).saturating_add(1)`).
- 2026-11-24: In edm-gpui, the test harness method step() in crates/edm-gpui/src/harness.rs is private.
- 2026-11-25: Inline test modules must stay under 100 lines; larger modules, such as those in edm-shell/src/check.rs, must be moved to a standalone 'mod tests;' file to pass linting.
- 2026-11-26 (pranavo72bex): C5b was completed in ae899990: added `limit_only_present` setting and `Settings::speed_limit_bytes_for` with presence-aware limiting; the gap row is removed from docs/gaps.md.
- 2026-11-26: cargo xtask layers enforces 800-line file and 150-line function limits; edm-gpui/src/options.rs (844 lines, render fn 165 lines), edm-gpui/src/window/table.rs (804 lines), and edm-core/src/youtube/player.rs (850 lines) alre
- 2026-11-26: The fuzz workspace (fuzz/Cargo.toml) must include the root's [patch.crates-io] section to use vendored librqbit-* crates; otherwise fuzz targets pull unpatched crates.io versions that overflow on large bencode integers.
- 2026-11-27: In edm-gpui, modules with children use foo.rs beside foo/ directory, never foo/mod.rs (see window/mod.rs and titlebar/mod.rs)
- 2026-11-28: Root Cargo.toml requires [profile.ci] section for cargo xtask test --profile ci used in CI workflows; missing profile causes 'unknown profile: ci' error
- 2026-11-28: Workspace root Cargo.toml missing tokio-test in workspace.dependencies; crates inheriting it (e.g., edm-torrent) fail to parse.
- 2026-11-30 (pranavo72bex): A test that races the first paint should wait for the paint, not enlarge the window; visible window changes are not allowed by the behaviour contract for bot-made fixes.
- 2026-12-01: cargo xtask layers enforces an 800-line limit per file; crates/edm-gpui/src/window_tests/commands.rs exceeded it at 805 lines and had to be split into four modules
- 2026-12-02 (pranavo72bex): The maintainer has this row coded locally with its test; it lands once the full test run and contract QA pass. Do not start it again.
- 2026-12-02 (pranavo72bex): C11c and C11d are complete on main (commit 2d53e614); C11a, C11b, C11e remain open.
- 2026-12-04 (pranavo72bex): The test's allowance is now 0.95 of one connection's time, scaled by the runner's load; the refusals waited out still fail it.
- 2026-12-04 (pranavo72bex): System-wide hooks to catch downloads from non-browser programs are declined as invasive with privacy costs; browser extension, clipboard, and link windows remain the only entry points.
- 2026-12-04 (pranavo72bex): Phase D of GPUI migration is complete: the release workflow builds and tests packages on Windows (x64/Arm), macOS (Apple Silicon/Intel), and Linux (x86_64/arm64) before drafting a release, as verified in desktop-v0.10.6.
- 2026-12-04: The scripts/gaps-check.py validator splits table rows on | not inside backticks; literal pipes in cell text break the 4-column expectation. Wrap pipes in backticks or replace with semicolons in docs/gaps.md.
- 2026-12-04 (pranavo72bex): This needs a person with a device; a bot cannot close it.
- 2026-12-04 (pranavo72bex): A bot must not write the decryption (docs/gaps.md; CLAUDE.md security rule).
- 2026-12-04 (pranavo72bex): U23a and U23b edit workflows, which bots may never do; U23c is a macOS run and a dependency change (maintainer's). Nothing here is for a bot.
- 2026-12-04 (pranavo72bex): A bot must not merge row U27: the menu looks different and needs the maintainer's visual approval on each system via human-qa.py.
- 2026-12-04 (pranavo72bex): Work on the sub-rows (H11a–H11d), not this umbrella issue.
- 2026-12-05 (pranavo72bex): The maintainer confirms completed bot work by closing the gap row in docs/gaps.md, updating CHANGELOG.md, and noting device-specific verification in docs/decisions.md for the next run on that device.
- 2026-12-06 (pranavo72bex): The contract's 64 rows now run in CI on Linux via `.github/workflows/contract-linux.yml` (reported, not gating), and benchmarks run weekly via `.github/workflows/bench.yml` comparing against EDM's own last passing run; both gate bot merges since 2026-11-26.
- 2026-12-06 (pranavo72bex): A bot cannot move settings in Options pages because it changes the behaviour contract and goldens; it needs the maintainer's explicit approval in words, and the same commit must edit the contract row and the layout goldens.
- 2026-12-06 (pranavo72bex): Bots must not edit release workflows (.github/workflows/), scripts/, or tooling/xtask/ — these are security-sensitive paths reserved for the maintainer.
- 2026-12-06 (pranavo72bex): Behavior changes (like showing an empty list on first frame) need the maintainer's explicit approval per behaviour-contract.md; bots must not make such changes. Some performance validation (Mac build, ui-bench.py, launch-latency.py) requires a physical device.
- 2026-12-06: The tooling/xtask/ directory is off-limits for edits (per project rules) and contains 8 pre-existing clippy needless_borrow errors that block CI but cannot be fixed.
- 2026-12-08: The xtask crate (tooling/xtask/src/layers.rs) has 8 clippy::needless-borrow errors blocking test compilation; fix by removing unnecessary &root references before running full test suite.
- 2026-12-08: Workspace root Cargo.toml missing edm-shell in workspace.dependencies; Android crate inherits it but fails to parse manifest.
- 2026-12-08: Cargo.lock and tooling/xtask/src/layers.rs are protected files that checks depend on; modifications to them will fail validation.
- 2026-12-08: Settings struct fields reorganized into nested structs: update_hints (hinted_big, hinted_details, update_checked), searches_follows (follows, site_searches), internal (keep_stored_passwords). Access via settings.update_h
- 2026-12-08: In xtask's layers.rs, workspace functions like crates(), crates_and_tooling(), sources() take ownership of root PathBuf; pass root not &root to avoid clippy::needless_borrow errors that block CI.
- 2026-12-08: Shipped code must use note! for logging, never eprintln! or dbg!; unsafe blocks are forbidden by project rules.
- 2026-12-08: xtask's workspace helpers (crates, crates_and_tooling, sources) take owned PathBuf; call with root not &root to avoid clippy::needless_borrow errors that fail CI
- 2026-12-08: New edm-qa crate provides ControlClient (async) and SyncControlClient (sync) for driving EDM's control port; run contract checks via cargo test -p edm-qa. Extension packaging moved to cargo xtask extension (replaces 
- 2026-12-08: tooling/xtask fails to build due to clippy::needless_borrow errors in layers.rs (lines 128, 137, 251, 257, 301, 310, 328, 340) where &root is passed but root is needed; AGENTS.md also protects .github/ from edits
- 2026-12-08: The xtask build fails with 8 clippy errors in tooling/xtask/src/layers.rs: needless borrows where &root should be root (lines 128, 137, 251, 257, 301, 310, 328, 340).
- 2026-12-08: xtask build fails with clippy::needless_borrow errors in layers.rs - workspace functions take root by value, not &root; remove the & when calling workspace::crates(root), workspace::crates_and_tooling(root), workspace::s
- 2026-12-09: The unified cross-platform build/test/package/qa interface lives in tooling/xtask/src/ with commands cargo xtask build|test|package|qa; layers.rs had 8 clippy needless_borrow errors fixed to allow -D warnings b
- 2026-12-09: Code signing (R1) is intentionally set aside by maintainer — requires paid certificates (Apple $99/yr, Windows Authenticode, Linux AppImage) not available; Cargo.toml has placeholder signingIdentity = "-" for future use;
- 2026-12-09: Bots are forbidden from editing .github/, scripts/, and tooling/xtask/ (security-sensitive paths reserved for maintainer); package-manager workflows must be created by a person.
- 2026-12-09: The xtask binary fails to build due to clippy::needless_borrow errors in layers.rs - multiple calls pass &root where root alone suffices; the codebase uses -D warnings so these are hard errors.
- 2026-12-09: tooling/xtask/src/layers.rs controls build layers and checks; modifying it breaks CI - treat as read-only
- 2026-12-09: Gap W6 (daily site checks) is fully coded — workflow, scripts, and self-tests exist — but remains 'Coded, waits for step 8' requiring a scheduled GitHub Actions run and manual README table update; cannot be finished by s
- 2026-12-09: xtask crate fails clippy with 8 needless_borrow errors in layers.rs:128,137,251,257,301,310,328,340 - must fix before CI passes
- 2026-12-09: The xtask build tool fails on clippy::needless_borrow warnings (treated as errors) in tooling/xtask/src/layers.rs: multiple calls pass &root where root suffices.
- 2026-12-09: The xtask build tooling (tooling/xtask/src/layers.rs) fails to compile due to 8 clippy::needless-borrow errors where &root is passed but root should be used directly.
- 2026-12-09: Unpack when done feature (gaps W14) already fully implemented across engine, settings, UI, i18n, docs; tooling/xtask/src/layers.rs is protected and must not be changed.
- 2026-12-09: xtask crate fails to build due to clippy::needless_borrow errors in layers.rs: unnecessary &root references passed to workspace functions and strip_prefix(&root) where root implements required traits directly.
- 2026-12-09: xtask build tooling fails on clippy::needless_borrow errors in layers.rs:8 sites where &root is passed but root (PathBuf) is expected; -D warnings makes these hard errors
- 2026-12-09: Bots must not edit .github/workflows/ or tooling/xtask/ files — these are security-sensitive paths reserved for maintainers only
- 2026-12-09: W24 (distribution channels) requires maintainer-only actions: store accounts, fees, code-signing certs, network submissions, and workflow edits — all prohibited for bots; it's operational work, not a code feature.
- 2026-12-09: xtask build fails on clippy::needless_borrow and needless_borrows_for_generic_args in layers.rs: pass root directly instead of &root to workspace functions and strip_prefix
- 2026-12-10: The xtask binary fails to compile due to clippy errors in tooling/xtask/src/layers.rs: unnecessary &root references passed to workspace functions (needless_borrow, needless_borrows_for_generic_args).
- 2026-12-10: xtask crate fails to build because -D warnings treats clippy::needless_borrow and needless_borrows_for_generic_args as errors in tooling/xtask/src/layers.rs
- 2026-12-10: The xtask build tool fails clippy with needless_borrow errors when passing &root to workspace functions; pass root by value instead.
- 2026-12-10: The xtask crate fails to compile due to clippy needless_borrow errors in layers.rs when -D warnings is enabled; these are pre-existing tooling issues unrelated to the phone rules feature.
- 2026-12-10: Clippy is configured with -D warnings and flags needless_borrow/needless_borrows_for_generic_args in xtask tooling (layers.rs:128,137,251,257,301,310,328,340) - passing &root where root suffices.
- 2026-12-10: xtask's layers.rs triggers clippy::needless_borrow and needless_borrows_for_generic_args when passing &root to workspace functions; pass root directly.
- 2026-12-10: A second model validates changes against previously fixed behaviors and will reject modifications that weaken them.
- 2026-12-10: xtask crate fails clippy::needless_borrow and needless_borrows_for_generic_args checks (denied via -D warnings) when passing &root to workspace functions that accept owned PathBuf; fix by passing root directly
- 2026-12-11: Canary test failures (regressions) require either restoring the test's original behavior or updating both docs/ai-harness/canary-tests.txt and docs/BUGLOG.md in the same commit with maintainer approval.
- 2026-12-11: Gaps H23c (Windows torrent bind needs maintainer-patched crates) and H23e (Android VPN bind needs real device/emulator with VPN) are person-blocked; bot cannot proceed.
- 2026-12-11: Canary test failures require either restoring the test's original behavior or updating both docs/ai-harness/canary-tests.txt and docs/BUGLOG.md in the same commit with maintainer approval.
- 2026-12-11: One file misses copyright/license header: packaging/flatpak/edm-gpui-wrapper. Run cargo xtask headers fix from repo root to fix automatically.
- 2026-12-11: Canary tests track regressions; if one fails, either restore the fixed behavior or update docs/ai-harness/canary-tests.txt and docs/BUGLOG.md together with maintainer approval.
- 2026-12-11: Do not modify assets/i18n/template/catalog.json or any assets/i18n/unread/*.json files - they are protected and changes will fail checks.
- 2026-12-11: Translation (V7) is blocked until string shortening (V2), sentence case (V3), and failure message standardization (V4) land, as those will rewrite strings.
