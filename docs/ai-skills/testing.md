# Writing a test

- Run one test: `cargo nextest run --workspace -E 'test(~NAME)'`; one crate:
  `cargo nextest run -p CRATE`; everything, as CI does: `cargo xtask test --profile ci`.
- Where a test goes: a module's tests in `tests.rs` beside it (`foo.rs` with `foo/tests.rs`), or
  `<what>_tests.rs` for a second set; a crate's integration tests in its `tests/`; the window's
  in `crates/edm-gpui/src/window_tests/`. An inline `#[cfg(test)] mod` over 100 lines fails
  `cargo xtask layers`.
- What tests share is in `crates/edm-test-support` (named only in `[dev-dependencies]`).
- A test names what it shows, in words (`a_range_of_no_stated_end_still_has_bytes_to_come`),
  and checks what the code is meant to do (its doc comment, `docs/`, the contract), not just
  what it happens to return.
- A test reaches only 127.0.0.1, writes only in its own temporary directory, and never sleeps
  on a guess: wait for the thing itself, with a named timeout.
- A bug's test fails without the fix: run it before the fix and see it fail.
- For anything the window shows, test the worst cases `.claude/skills/break/scenarios.md`
  lists that can reach it (empty, one word, an unbreakable string, right to left, emoji, no
  items and many, the narrowest and widest window, loading, error, disabled), through
  `crates/edm-gpui/src/window_tests/`: its layout sweep already runs four widths, two text
  sizes, German (long words) and Hebrew (right to left).
- Never weaken, skip, `#[ignore]` or delete a test to make a change pass.

## Lessons

- 2026-11-24: Headless tests in edm-desktop-base enforce strict lints like -D warnings, failing on unused variables, unnecessary mut keywords, and len()  0 comparisons.
- 2026-11-25: Comparing GPUI SharedString in assert_eq! using .into() causes type inference errors (E0283); use explicit SharedString::from(...) instead.
- 2026-11-26: 104 lines remain uncovered in xtask tasks.rs — mostly in exit_with, build, test functions that call process exit or run cargo/shell; these resist in-process unit testing
- 2026-11-26: 17 new headless tests in edm-desktop-base cover port.rs: answer_requests, downloads.add/speed_limit via answer_inside, run() commands, and run_on_queue — all driven through the public command.run API
- 2026-11-27: Golden tests in edm-gpui store baselines at docs/behaviour-baseline/layout/linux/; after intentional layout changes, regenerate with EDM_GOLDEN=write (outputs to target/goldens-new/linux/) and copy over the old baselines.
- 2026-11-28: Test in more_dialogs.rs:221 only connects to 127.0.0.1 but asserts against GitHub releases URL pattern — likely a misconfigured test double or missing mock setup
- 2026-11-28: Test code using Default::default() must initialize all fields in the struct literal (e.g., Settings { schedule: Schedule { ... }, ..Default::default() }) rather than reassigning fields afterward, or clippy's field_r
- 2026-11-29: In GPUI tests using TestAppContext, WindowHandle implements Copy - don't call .clone() on it (lines 558, 580 in popup.rs trigger clippy::clone_on_copy error).
- 2026-11-30: where_it_opens requires &mut gpui::App, not TestAppContext; gpui::Pixels fields are private (use .to_f32() or similar)
- 2026-12-02: Tests added to window/titlebar/buttons.rs fail to compile: caption_font and linux_sides functions don't exist in that module, and world test harness module is missing. Functions likely live in parent titlebar.rs
- 2026-12-02: Four GPUI window tests in edm-gpui fail due to outdated UI text assertions (e.g., tests expect "Save search" button but UI shows "Save this search as").
- 2026-12-02: Flaky timeout test in edm-core fixed by replacing fixed 1.5s with dynamic allowance: 0.7-0.95× theoretical single-connection time (4MiB at ~2.18MB/s) scaled by max load factor.
- 2026-12-02: Column headers in the download list append sort indicators (▲/▼) to their text (e.g., "File name ▲", "Size ▲"). The test harness's find_in must handle this — exact match fails, and the previous substring fallback was c
- 2026-12-02: In crates/edm-core/tests/limits.rs, timeout-based tests use dynamic allowances calculated from theoretical per-connection rates (chunk size 64 KiB, interval 30ms ≈ 2.18 MB/s) rather than fixed seconds, scaling with load_
- 2026-12-03: Test files in edm-gpui compile with -D warnings; unused mut/variables cause hard errors. Prefix unused params with _ and remove unnecessary mut.
- 2026-12-04: crates/edm-core/src/signature.rs has an inline tests module exceeding 100 lines (107); must be moved to a separate file with mod tests;
- 2026-12-04: EDM enforces a 100-line limit on inline test modules via cargo xtask layers; tests must live in a separate tests.rs file beside the module with #[cfg(test)] mod tests;.
- 2026-12-04: edm_core::Entry is wrapped in Arc without DerefMut; tests cannot mutate row.state, row.verified, or row.path directly on ArcEntry.
- 2026-12-04: Test server's Pace::Shared had catch-up logic causing flaky macOS CI failures; real shared-rate servers don't burst to catch up, they serve consistently. Removing catch-up fixed the grow test.
- 2026-12-09: Benchmark hooks EDM_BENCH_CA and EDM_BENCH_DNS now have unit tests in engine_config.rs and integration tests in edm-net/tests/bench_hooks.rs covering TLS cert trust and DNS resolution for wan/lossy/slowname cases.
- 2026-12-09: Gap W3 usability measurement requires Windows runs and human reference-app counts; neither can be automated, so this gap cannot be closed by bots alone.
- 2026-12-09: Stress soak test exists in scripts/stress-check.py but requires building edm-gpui which exceeds 10-min timeout; Python scripts cannot run due to bash restrictions
- 2026-12-09: Canary tests track previously fixed bugs; failures indicate regressions requiring either bug fix restoration or documented approval to update canary-tests.txt and BUGLOG.md together
- 2026-12-09: The canary regression test expects graceful resume of interrupted downloads, but the engine's retry logic currently drops the partial file.
- 2026-12-11: Confined muxer tests pass on any kernel: they return (Result, bool) where bool=true only when Landlock (Linux 5.13+) is active, allowing CI to verify logic without requiring Landlock support.
- 2026-12-11: Fix for Bilibili partial-content handling in ranges.rs lacked a test; regressions can reappear unnoticed.
- 2026-12-11: Three new libFuzzer targets (rar_archive, sevenz_archive, signature_files) in fuzz/fuzz_targets/ now run nightly for 10 min each via .github/workflows/fuzz.yml matrix.
- 2026-12-11: Canary regression tests exist in docs/ai-harness/canary-tests.txt; failures mean a fixed bug returned — either restore correct behavior or update canary-tests.txt and BUGLOG.md together with maintainer approval.
- 2026-12-12: Canary regression test failures require either restoring test behavior or updating docs/ai-harness/canary-tests.txt and docs/BUGLOG.md in same commit with maintainer approval.
- 2026-12-12: crates/edm-gpui/src/window_tests/golden.rs is a protected golden master test file; modifications are forbidden by checks
