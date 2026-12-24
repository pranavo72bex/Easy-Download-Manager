# edm-core context

Scope: `crates/edm-core/` — the download engine. No window toolkit imports.

## Key paths
- `src/download/`: one download; `ranged.rs`, `http.rs`, `mirrors.rs`, `hls.rs`, `dash.rs`, `assemble.rs`, `files.rs`
- `src/queue/`: queue state, runner, actions, persistence, journal, settings
- `src/plan.rs`: splits a file into ranges; `src/probe.rs`: size, name, resume support
- `src/progress.rs`, `src/retry.rs`, `src/limit.rs`, `src/clip.rs`, `src/torrent.rs`
- `src/extract.rs`, `src/extract/`: hostile archive handling
- `src/videopage/`; `videopage/provider.rs` asks the connector `edm.video` (`crates/edm-connector-video`) for a page; `src/youtube.rs` holds the served player clients and the unsolved players, and `youtube/framed/`, the framed stream's fetching
- `src/mp4mux.rs`, `src/mkvmux.rs`, `src/tsmux.rs`: wrappers around `edm-media`
- Tests: `tests/common/` local server, `tests/fuzz.rs`, `tests/fixtures/`

## Key types & invariants
- `plan::Segment`: inclusive `start`/`end`; `done` bytes on disk. `span()` is saturating, `cursor()` is `start + done`, `finished()` means `done >= span()`.
- `plan()`, `pieces()`, `slices_for()`: invariants are proved by `verify_plan`, `verify_pieces`, and `verify_slices_for` (see `docs/context/kani.md`).
- `download::Options`: one download's settings (connections, dirs, limiter, room, checksum); `dest_dir` and `parts_dir` stay apart.
- `Error`: `edm_core::Error` is `edm_net::error::Error`, a `thiserror` enum with actionable variants (`Refused`, `Incomplete`, ...).

## Conventions
- A module with children is `foo.rs` beside `foo/`, not `foo/mod.rs`.
- Module tests go in `tests.rs` beside the module, or a `<what>_tests.rs`.
- Ship code has no `unwrap`, `expect`, or `panic`.
- New readers of outside input get a property test in `tests/fuzz.rs`.
- Use `crate::note!` for shipped logs; never `eprintln!`.
- Paths like home and Downloads come from `edm_core::folders`.
- Keep files under 800 lines and functions under 150 unless a baseline allows more.
- Update `docs/current.md` and `docs/gaps.md` with exact commands and results.

## Common mistakes
- Adding a GPUI or desktop import to this crate.
- Changing `docs/behaviour-contract.md` without approval.
- Writing tests that touch a real Downloads folder or user credential.
- Reporting `Completed` before all bytes are received and finalised.
- Using inline `Duration` waits instead of named constants with doc comments.
