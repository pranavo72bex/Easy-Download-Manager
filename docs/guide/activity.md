# Activity from scripts

**View › Activity from scripts…** opens a window that lists what scripts and
AI assistants asked of EDM through its control port since it opened, the
newest last. It is there so you can see what has been driving your downloads.

## What it shows

- **A name, who and when:** the name of each request (for example
  `downloads.add` or `queue.list`), whether a script or an assistant made it,
  and when.
- **None yet.** is said when nothing has asked since EDM opened.

## What it does not show

- Only the name of what was asked is kept, never what it was asked about: an
  address, a folder or a password in a request is not kept.
- The last 100 requests are kept; older ones are forgotten.
- The list is kept in memory only. Nothing is written to disk, and it is
  forgotten when EDM closes.
- Asked for again while it is open, the window comes to the front. It shows
  the requests as they were when it opened.

## Limiting what a script may do

A script or assistant signs in with a token EDM keeps in its folder.
`control.token` may do everything; `control.add.token` may look at the list
and add downloads and nothing else; `control.read.token` may only look.
