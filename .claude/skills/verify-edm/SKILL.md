---
name: verify-edm
description: Launch EDM's real window on an empty home, check the instance is this build, drive a feature through its own buttons over the control port, keep the pictures and the server's request log as proof, and clean up. Use to prove a change to crates/, assets/ or extension/ works in the running app, not only in tests. For the whole contract use scripts/human-qa.py.
---

# Verify EDM by driving its real window

EDM is a desktop app (Rust, GPUI) with one window; under 600 points wide it is the phone's
layout. The tests run the window in a harness. This skill runs the real binary, as a person
would, and keeps what it saw. It was written for a model that has not seen EDM.

`scripts/human-qa.py` does all of this for every row of `docs/behaviour-contract.md` in a
visible window and fails when a row fails or was not checked. This page is the short way to
prove one feature, and the way to read what that script does. `scripts/ui-shot.py` is its
small sibling: it opens the window with a few downloads and photographs it.

## Launch

From the repository's root, on an empty home and download folder, never the person's own:

1. `cargo build -p edm-gpui` (the binary is `target/debug/edm-gpui`; `EDM_BINARY` names another).
2. Make a scratch home: `H=$(mktemp -d /tmp/edm-verify-XXXXXX)` and a `downloads` folder in it.
   `EDM_HOME=$H` is where EDM keeps its settings, queue, `control.port` and `control.token`.
   Write `$H/settings.json` with `{"download_dir": "<H>/downloads", "show_progress": false,
   "show_complete": false, "popups_version": 2}`: without `popups_version` EDM reads the file
   as an older edition's and turns every pop-up back on.
3. Start it: `EDM_HOME=$H target/debug/edm-gpui --control 0 &` and keep the process id it gives.
   `--control 0` picks a free port and writes it to `$H/control.port`.
4. Ready means `$H/control.port` holds a number and `auth` with the token in `$H/control.token`
   answers `ok`. Wait for both; a window that has not drawn its first frame answers
   `ui.screenshot` with an error.

A phone-wide window: write `$H/window.json` first (`ui-shot.py` shows the shape) or set
`EDM_SHOT_SIZE=412x915` when using that script.

## Doctor

One read-only check that this instance is worth driving, run first whenever anything looks off:

- the process id from Launch is alive and its command line names `target/debug/edm-gpui`
  (`ps -o args= -p <pid>`);
- `$H/control.port` is the port that process listens on (`ss -ltnp` lists it under that pid);
- `auth` answers `ok`, then `queue.list` answers a list (empty on a fresh home);
- `ui.windows` answers the window's size: a window the size you meant.

If any fails, stop that instance (Cleanup) and launch again. Never drive an instance the run did
not start: the person's own EDM is on another home and port.

## Drive

Only through the control port, never X input or synthetic key events. One JSON object a line over
TCP on `127.0.0.1:<port>`: `{"id": 1, "method": "...", "params": {...}}`, one reply a line
`{"ok": true, "result": ...}` or `{"ok": false, "error": "..."}`. `scripts/ui-shot.py` and
`scripts/human-qa.py` hold working clients (`call(method, **params)`); copy that, do not write a
new one.

- `auth` with `token`: first, on every connection.
- `downloads.add` with `urls`: the same call the window's Add URL makes at the end.
- `queue.list`: every row, with its state and progress: the thing to read back.
- `ui.click` with `text`: clicks the control whose words are those; the words are the window's
  own (`edm-gpui`'s catalog in `assets/i18n/`, English): "Add URL", "Next", "Start now", "Stop",
  "Resume", "Options". Prefer it to coordinates.
- `ui.type` with `text`, `ui.key`, `ui.select` with `ids`, `ui.scroll`, `ui.choose`: the rest of
  what a hand does.
- `command.run` with `id`: a menu command by its id (`commands.list` names them).
- `ui.texts` and `ui.inspect`: what the window says now, to assert on; `ui.windows`: the main
  window and each dialog's rectangle.
- `ui.screenshot` with `name`: answers `{"path": ...}` of a PNG the window drew; copy it out.

The server for a download is one of your own on `127.0.0.1` that logs every request (`ui-shot.py`'s
`Files` handler, `human-qa.py`'s server): then the proof holds what the window showed and what
reached the network.

## Evidence

A proof exercises the real path (the buttons a person presses, not `downloads.add` where the
feature is the dialog), and keeps all of:

- a picture before the action and one after (`ui.screenshot`), copied to a folder that is not the
  scratch home: `docs/` is not for them; `/tmp/edm-verify-evidence/<date>-<feature>/` is;
- the reply of `queue.list` after, and for a download the file in `$H/downloads` (size and, where
  the server knows it, the digest);
- the server's request log (which requests, with which `Range` and `Cookie` headers) beside it,
  where the feature is about what goes to the network.

Say which contract row (`docs/behaviour-contract.md`, B rows) the feature is, and read the row's
"what then happens" against what you kept. A row that does not hold is a failure and is reported
as one with its evidence; a picture of a window with another program in front of it is no
evidence (check `ui.windows` first). Never edit a golden (`docs/behaviour-baseline/`) to make a
proof pass.

## Cleanup

Kill what the run started, by the process id kept at Launch (`kill <pid>`, then `kill -9` after
ten seconds if it is still there), never by name or `pkill`: another EDM may be running. Stop the
test server the same way. Remove the scratch home (`rm -rf "$H"` after checking it starts with
`/tmp/edm-verify-`). Keep the evidence folder; confirm it still holds the pictures and logs
after the cleanup.

## Features

`features/README.md` lists the features mapped so far, one file each, with the way to reach it, the
way to drive it and what proves it. Start with the one whose contract row your change touches.
