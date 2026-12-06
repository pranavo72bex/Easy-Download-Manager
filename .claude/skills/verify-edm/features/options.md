# Options

The dialog of settings. Contract rows B43 (six pages) and B56 (Connections per file and its
presets).

## Sub-features

- Pages at the left: General, Browser, Folders, Downloads, Advanced, Sign-ins; "Find a setting".
- Downloads › "Connections per file" with the presets Slow (2), Normal (8), Fast (16), Maximum (32).
- A change is a draft until OK; Cancel drops it.

## How to get to it (user POV)

The toolbar's "Options" button (or the File menu); a dialog of its own.

## Driving it with the control port

1. `ui.click {text: "Options"}`; `ui.windows` lists it; `ui.texts` holds the six page names.
2. B43: `ui.click {text: "Advanced"}`: `ui.texts` holds the page's headings; picture the dialog.
3. B56: `ui.click {text: "Downloads"}`, then read `ui.texts` for "Presets:" and the four presets;
   `ui.click {text: "Slow (2)"}`, then OK. Read back the saved value from `$H/settings.json`
   (`connections`): 2. Reopen Options: "Slow (2)" is the one shown chosen.

## Gotchas

- Settings are saved on OK, and the file's key names are the app's own: read them from the file
  after a change, not from a guess.
- A scratch home starts at the defaults, "Fast (16)" chosen since 2026-11-23.
