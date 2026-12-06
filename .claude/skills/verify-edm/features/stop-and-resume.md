# Stop and Resume

A running download is stopped and goes on later without fetching a byte twice. Contract rows B04
(Stop), B05 (Resume) and B21 (killed mid-download, opened again).

## Sub-features

- Stop: the row says "Stopped · N%" and keeps the part file.
- Resume: continues from the bytes it had; the file ends whole.
- Resume after EDM was killed (B21) and after it was quit and opened (B22).

## How to get to it (user POV)

Select a running download in the list and press Stop in the toolbar; select it and press Resume.

## Driving it with the control port

1. A slow file on the test server (`ui-shot.py`'s names starting with `slow` send 2 MiB at about
   320 KiB/s) so there is time to stop it: `downloads.add {urls: [<slow url>]}`.
2. Wait until `queue.list` shows its `progress.downloaded` above 0 and `state` `Running`.
3. `ui.select {ids: [<id>]}`, then `ui.click {text: "Stop"}`. `queue.list`: state `Paused`, the
   row's words "Stopped · N%" in `ui.texts`. Note `progress.downloaded`.
4. `ui.click {text: "Resume"}`. The server's log must show a `Range: bytes=<n>-` request where
   `n` is the noted figure (or the next piece's start) and no request for bytes below it.
5. The row ends `Completed`; the file's size is the server's and its digest equals the served bytes.

## Gotchas

- Stop is a state of the row, not a process kill: the row keeps its id.
- A server that does not take ranges (B10) restarts from zero on Resume; the test server in
  `human-qa.py` has both kinds.
- For B21 kill the EDM the run started by its pid (never by name), start it again on the same
  `$H`, and read `queue.list`: the row is there and continues.
