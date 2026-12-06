# The queue

Several downloads wait their turn; Add for later holds one until Start queue. Contract rows B18
(three at once), B19 (Add for later, then Start queue) and B64 (the queues listed).

## Sub-features

- At most three downloads run at once by default; the rest wait and then complete (B18).
- Add for later: the row waits, not running, until Start queue (B19).
- Start queue / Stop queue and the list of queues beside them (B64).
- Reordering and the scheduler: other rows.

## How to get to it (user POV)

Add URL → Next → "Add for later" in Download details; the toolbar's "Start queue".

## Driving it with the control port

1. B18: `downloads.add` five slow addresses in one call (`urls` holds five). Poll `queue.list`:
   never more than three rows with state `Running`, the other two `Queued`, all five `Completed`
   at the end.
2. B19: Add URL → type an address → Next → `ui.click {text: "Add for later"}`. `queue.list`: state
   `Queued` and it stays so for several seconds (check at 0 and at 5 s). `ui.click {text: "Start
   queue"}` (or `command.run` with the id `commands.list` gives for it): the row runs and ends
   `Completed`.

## Gotchas

- `downloads.add` starts downloads; "Add for later" is the dialog's and has no control-port twin:
  prove B19 through the window.
- "Three at once" is the default setting; a scratch `settings.json` that sets another number
  changes the proof.
