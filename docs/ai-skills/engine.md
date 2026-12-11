# The download engine

`crates/edm-core` downloads (HTTP ranges over several connections, FTP, HLS and DASH video,
torrents, archives), `crates/edm-net` speaks HTTP and TLS, `crates/edm-shell` is the
application's rules around them. Read `AGENTS.md` ("Rules for a change", "Glossary") and
`docs/how-it-works.md` for the part you touch.

## Rules that are never bent

- Never report a download `Completed` for bytes that were not all received and finalised.
- Never let a name from a server or a page escape the download folder (path traversal).
- Where a person's files live is asked of `edm_core::folders` alone.
- No `unwrap`, `expect` or `panic` in shipped code; a new reader of outside input gets a
  property test in its crate's `tests/fuzz.rs`.
- Log with `edm_core::note!(error | warn | info, "…", values)`, never `eprintln!`. A wait or a
  timeout is a named `const` with a doc comment.

## How to test

- Reproduce first: a failing test against the local server in `crates/edm-core/tests/common`
  (shared helpers in `crates/edm-test-support`), never a real site.
- `cargo nextest run -p edm-core -E 'test(~WORDS)'`; the server zoo:
  `cargo test -p edm-core --test zoo`.
- Tests write only in their own temporary directories and reach only 127.0.0.1.

## Traps

- A range of no stated length ends at `u64::MAX`: measure with
  `end.saturating_sub(start).saturating_add(1)`, never `end - start + 1`.
- A test that fails only under coverage's slower, instrumented build (`cargo llvm-cov`) is a
  real bug, usually a race or an overflow, not a flaky test.

## Lessons

- 2026-11-24: watch_estimating takes 5 arguments including downloaded_per_network: Option[ArcAtomicU64; 3], and Progress struct requires the per_network field.
- 2026-11-25: In edm-js, Interp stores program: VecStmt and temporarily takes ownership via std::mem::take during evaluation to satisfy borrow checking without leaking memory via Box::leak.
- 2026-11-26: The bot's summary claimed to add info_hash, name fields and magnet() method to Metainfo struct, but compilation errors show the struct only has trackers and info fields - the claimed changes were not actually
- 2026-11-26: The HLS segment streaming fix introduced a clippy redundant closure error: use stream.map_err(std::io::Error::other) not stream.map_err(|e| std::io::Error::other(e)).
- 2026-11-27: engine: failing tests show that download tasks must be spawned after the network client is ready, otherwise they deadlock.
- 2026-12-01: New RAR v3 VM tests in tests.rs have clippy errors: unused mut variable at line 447, unused variable at line 447, and four useless vec! allocations (lines 560, 580, 600, 620) where slices &[0u8; 100] suffice.
- 2026-12-02: Test a_queues_own_schedule_wakes_the_computer_when_its_window_opens in edm-shell/settings/tests.rs verifies per-queue wake scheduling via Settings::minutes_to_next_wake() combining shared and queue schedules.
- 2026-12-04: Inline test modules in edm-core must stay under 100 lines; signature.rs's tests module (107 lines) needs moving to a separate file with mod tests;
- 2026-12-05: Clippy 1.98+ flags chunks_exact(2) with constant size; use as_chunks::2().0 instead (fixed in edm-core/src/geo.rs:74)
- 2026-12-07: serde_json 1.0.157 fixes RUSTSEC-2026-0649/0650 (stack overflow in RawValue parsing); integration test parses_raw_value_without_overflow in crates/edm-shell/src/app/snapshot/tests.rs verifies the fix.
- 2026-12-08: SFTP support uses russh/russh-sftp crates with multi-connection ranged downloads and resume (like HTTP/FTP); URL format: sftp://user:pass@host:port/path (port 22 default); unit tests cover URL parsing, file info, segment
- 2026-12-09: xtask's layers.rs has 8 clippy errors: passing &root where root is expected (needless_borrow/needless_borrows_for_generic_args), blocking compilation
- 2026-12-11: Connection reasons ("download", "update check") come from edm_core::contacted::reasons_of(); the window data is in-memory only, not persisted, and forgotten on close.
