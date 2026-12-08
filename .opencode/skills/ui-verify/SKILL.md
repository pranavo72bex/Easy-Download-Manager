---
name: ui-verify
description: Use before declaring any edit to EDM's window (crates/edm-gpui) complete: launch a debug build, call edm_screen / edm_inspect / edm_screenshot through the built-in MCP server to confirm widgets render with zero panics, then close the process.
---

# UI verification through EDM's built-in MCP server

Any edit to GPUI views, components, dialogs, menus, toolbar or sidebar is incomplete until it is confirmed on a real screen. EDM's built-in MCP server exposes `edm_screen`, `edm_click`, `edm_inspect` and `edm_screenshot` — use them before declaring the change done.

## Before you edit

1. Read `docs/behaviour-contract.md`: never change or remove a row; layout/dialog/word changes need the maintainer's approval in words.
2. Read `docs/ai-skills/desktop.md` and `.claude/skills/edm-design/SKILL.md`: which rules win, which tokens to use, which words go in `assets/i18n`.
3. Build the debug window once so the MCP port is available:
   ```sh
   cargo build -p edm-gpui
   ./target/debug/edm-gpui --headless --control 0
   ```
   The control port prints its address; `ui.screenshot` answers on it.

## After you edit — verify on screen

Run these MCP calls in order:

1. `edm_inspect` — what the window shows: rows, selection, open dialogs. Confirm nothing you did not intend changed.
2. `edm_screen` — everything written on the window right now, nearest the front first. Confirm your new widget, label or state word appears where expected.
3. `edm_screenshot --name <something>` — a PNG saved under EDM's home; keep the path as evidence.

If your change adds a clickable control:

4. `edm_click --text "<label>"` — click the button/tab/menu item you added.
5. `edm_screen` again — confirm the result of the click (a dialog opens, a row changes state, progress updates).
6. `edm_screenshot --name <after-click>` — evidence of the post-click state.

Then close the window process. A change that passes `cargo check` but panics on first draw is not done.

## Rules

- Never declare a window change complete from `cargo check` alone. GPUI layout constraints and state bindings break at runtime, not compile time.
- Every word the window shows goes in `assets/i18n/template/catalog.json` (English); `cargo xtask i18n` counts them. Never hard-code a visible word.
- Use EDM's named colour, size and gap tokens (`Theme` roles, `widgets/native.rs`, `widgets/space.rs`); invent no raw number.
- A phone (under 600 points) shares the same code: confirm at narrow width too, not only desktop.
- If the window panics, fails to open, or a widget does not appear, the change is not done — fix it, rebuild, re-verify.

## Evidence to leave

Write what you saw to `.bot/summary.md` so the publish job can quote it:

```
UI verified via edm_inspect / edm_screen / edm_screenshot:
- <what you clicked or changed>
- <what the screen showed after>
- <screenshot path>
```

No screenshot = not verified.
