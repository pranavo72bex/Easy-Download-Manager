# Add URL

The first thing a person does: pastes an address and presses Next. Contract rows B01 (nothing
typed), B02 (an address typed) and B03 (Start now).

## Sub-features

- Nothing typed: the dialog stays and says "Type or paste the address of what to download."
- An address typed: Next opens Download details (see `download-details.md`).
- An address already in the list: a question first (B17, B50).
- Several addresses at once, a clipboard offer, a drop: other rows, not this file.

## How to get to it (user POV)

The toolbar's "Add URL" button (or the File menu). A dialog of its own opens with one field, "Next"
and "Cancel".

## Driving it with the control port

1. `ui.click {text: "Add URL"}`, then `ui.windows`: the dialog is listed beside the main window.
2. B01: `ui.click {text: "Next"}` with the field empty. Read `ui.texts`: it holds the sentence above.
   `queue.list` is still empty. Picture it.
3. B02: `ui.type {text: "http://127.0.0.1:<server port>/files/a.bin"}`, then `ui.click {text: "Next"}`.
   `ui.windows` now lists the Download details dialog; `ui.texts` holds "Save to folder" and
   "Start now".
4. B03: `ui.click {text: "Start now"}`. `queue.list` holds one row for that address whose state
   leaves `Queued` within a second or two and ends `Completed`; the file is in `$H/downloads`
   (under a folder named for its kind, `Other` for a `.bin`) with the server's exact bytes.

## Gotchas

- A `127.0.0.1` address is the test server's: the "Not encrypted" line B02 describes is for hosts on
  the internet, so it does not show here.
- A first download may open its progress window (B63); `show_progress: false` in the scratch
  `settings.json` keeps it off, as `ui-shot.py` does.
- Typing goes to the focused field: `ui.windows` first, then `ui.type`; a dialog that has not
  taken focus yet swallows nothing and the text is lost.
