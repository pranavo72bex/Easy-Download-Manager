# The desktop window

EDM has one window, drawn with GPUI by `crates/edm-gpui` on macOS, Windows, Linux and (under 600
points wide) Android. A change to it is a change on every system.

## Read first, in this order (the first wins)

1. `docs/behaviour-contract.md`: what a person does and what then happens. A bot never changes
   or removes a row; a new feature adds a row at the end.
2. `docs/ui-design.md`: EDM's own rules (one filled button per dialog, three uses of the
   accent, three ranks of text, a state is a mark and a word, labels in one column, the word
   rules).
3. `.claude/skills/edm-design/SKILL.md`: maps the `better-*` skills in `.claude/skills/` onto
   GPUI and says which rule wins where they disagree. Then the `better-*` skill the job needs
   (layout, typography, colours, accessibility, writing, motion, UI).
4. [ui-ux.md](ui-ux.md) for anything those leave open.

## Where things are

- `crates/edm-gpui/src/window/`: the main window (list, toolbar, side panel, status bar).
- `crates/edm-gpui/src/dialogs/`: each dialog, one module (a module with children is `foo.rs`
  beside `foo/`, never `foo/mod.rs`).
- `crates/edm-gpui/src/window_tests/` with `src/harness.rs`: the window driven by name through
  the control port, in GPUI's test platform. Every menu item, button and row menu is clicked
  here and checked for what it does.
- `assets/i18n/`: the words. English is `assets/i18n/template/catalog.json`; a string added
  to it goes, untranslated, into each language's `unread/<code>.json`; `cargo xtask i18n`
  counts them. Never hard-code a word the window shows.
- Colours, sizes and gaps are named tokens and steps; use the ones there, never a new raw
  number.

## How to test

- `cargo nextest run -p edm-gpui -E 'test(~WORDS)'` for the tests you touched;
  `cargo test -p edm-gpui window_tests` for the whole window.
- A layout change: the sweep tests (`window_tests/layout/`) run each dialog at four widths,
  two text sizes and in German and Hebrew (right to left). Words must fit inside their
  box in all of them.
- The window cannot be seen in CI; a test is the only proof. Write the test that would fail
  if the change were wrong, and cover the worst cases in `.claude/skills/break/scenarios.md`
  that can reach what you changed ([testing.md](testing.md)).

## Traps

- Some window tests fail only on Windows (fonts and text measuring differ). If a fix is
  reasoned on Linux, say in the summary that Windows CI is the check.
- A source file over 800 lines or a function over 150 fails `cargo xtask layers`: split by
  concern instead of growing one.
- No `unwrap`, `expect` or `panic` in shipped code.

## Lessons

- 2026-11-25: Changing native window sizes in edm-gpui::widgets::native requires updating the pinned expectations in widgets::native::tests::window_sizes_are_as_they_were.
- 2026-11-28: Two strings in crates/edm-gpui/src/options/pages/advanced.rs (lines 63, 69) lack help docs entries and Arabic translations, causing xtask help and i18n tests to fail.
- 2026-11-29: Download details dialog opens at 360pt; clash warning content exceeds this on first frame, hiding footer buttons from control port marking (especially on Windows fonts). Initial height increased to 450pt for single-URL d
- 2026-11-30: GPUI's text_width() requires measure_with(cx) called first; otherwise it falls back to rough char-count guess, breaking dialog sizing in tests.
- 2026-12-02: Grabber's found list now tracks each link's Health (Online/Offline/Needs sign-in/Busy) and automatically unticks Offline links when checked; Found variant carries OptionHealth per link
- 2026-12-04: Shipped code in edm-desktop-base must not use .unwrap(), .expect(), or panic! - use proper error handling instead (found in run/control.rs:234)
- 2026-12-09: Modified shipped GUI dialog code (cliplinks.rs, playlist.rs, rowdialogs.rs) without adding tests; checks warn fixes without tests can be removed later. Tests live beside code in *_tests.rs, tests.rs, or crates/crate/te
- 2026-12-12: New adaptive layout system in widgets/adaptive.rs replaces inline is_narrow checks with centralized width classes (Compact/Medium/Expanded); screens now use adaptive_main_window, adaptive_two_panel, etc.
- 2026-12-12: Dialogs now use adaptive widths via dialog_widths(name) returning DialogWidths{least:360, best:former fixed width, initial_height}; width_at(text_size) clamps to least.
