# edm-shell context

Scope: `crates/edm-shell/` — settings, browser host, startup, and the application layer.

## Key paths
- `src/app/`: application layer every window drives; queue verbs, commands, events, schedules, hand-offs
- `src/app/errands.rs`: slow errands for the window thread
- `src/app/platform.rs`: platform boundary used by the app
- Browser host: native messaging, `launcher_known`, `--register`, inbox, one-instance lock
- Settings, site rules, and persisted state live here
- `docs/current.md` and `docs/gaps.md`: record behaviour and work changes there
- `tooling/xtask/`: `layers` and `privacy` checks that hold crate boundaries

## Key types & invariants
- `Error(String)`: the sentence shown to a person; reads as `str` and compares by text.
- `Settings` and `home` (`settings` module): persisted settings and EDM's home folder.
- `app::platform::Platform`: platform boundary; `app::errands` runs slow work off the window thread.
- Crate boundaries must keep passing `cargo xtask layers` and `cargo xtask privacy`.

## Conventions
- Keep `edm-shell` free of GPUI and other window toolkits.
- The window asks; the app layer decides and performs. Put rules here, not in the UI.
- Platform code sits behind `edm_shell::app::platform::Platform` or a small same-API platform module.
- Keep public APIs narrow and document invariants; `missing_docs` is on.
- Use `edm_core::folders` for user paths.
- Tests: `cargo test -p edm-shell`.
- Run `cargo xtask layers` and `cargo xtask privacy` after boundary changes.

## Common mistakes
- Blocking the window thread with file system, network, or engine `block_on` work.
- Duplicating an existing abstraction instead of checking `docs/how-it-works.md` and `cargo xtask layers`.
- Reading `"HOME"` or platform folders outside `edm_core::folders`.
- Adding a dependency without a stated reason and one workspace version.
- Changing behaviour without updating `docs/current.md` and `docs/gaps.md`.
- Weakening `privacy` or adding telemetry.
