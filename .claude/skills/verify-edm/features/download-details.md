# Download details

The dialog between Add URL and the download: where it goes and what it is called. Contract rows B02
(its parts), B13 (a name the server gives) and B39 (the question when the server's name differs).

## Sub-features

- The address, Category, Save to folder, Save as, Size, "Delete file after".
- Start now / Add for later / Cancel.
- The name the server sends, and the question "Name sent by the server" when it differs (B39).
- A "Contents" line for an archive (B44).

## How to get to it (user POV)

Add URL, type an address, Next. The dialog opens with the address filled and the name EDM expects.

## Driving it with the control port

1. As in `add-url.md`, up to the dialog being open (`ui.windows` lists it).
2. `ui.texts` holds the labels above; the "Save as" field holds the name taken from the address.
3. To prove B13 and B39 the server answers `/dl?id=7` with `Content-Disposition: attachment;
   filename="Report 2026.pdf"` (the test server in `scripts/human-qa.py` has such a path). After
   "Start now" a question opens, "Name sent by the server" (`ui.windows` lists it); `ui.click
   {text: "Use Report 2026.pdf"}` saves it under that name, `ui.click {text: "Keep dl"}` under the
   address's. Check the file's name in `$H/downloads` and `queue.list`'s `filename`.

## Gotchas

- Not asked when the names agree, when the person typed a name in Save as, or for links added
  together: do not expect the question there.
- The dialog is a window of its own on every system: `ui.screenshot` pictures the main window;
  a dialog is pictured from the screen on macOS only (`ui-shot.py`'s `shoot_dialog`). On Linux the
  dialog's words come from `ui.texts`.
