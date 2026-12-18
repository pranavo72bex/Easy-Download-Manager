# Gaps

The work list: what is known to be missing from a production-ready download
manager and is both wanted and possible for free. A row says what is missing
and how it closes; when it closes, its row is deleted (what was done is in
`CHANGELOG.md`, `docs/current.md` and git history).

| Status       | Meaning                                                      |
|--------------|--------------------------------------------------------------|
| OPEN         | Nothing done, or done but never run                          |
| PARTIAL      | Works and is tested, but not everywhere it must              |
| BLOCKED      | Needs something this project cannot get for free, or a person |

## How to read this file (people and the free-model bots)

**A row** is `| ID | the gap | its state | how it closes |`: four cells (a `|` inside `code` is
not a cell's edge). The ID is a letter and a number (`K3`); the gap is what is missing, in
a sentence; the state starts with OPEN, PARTIAL or BLOCKED (or "Coded, waits for step 8":
written, not yet run on Windows); the last cell is what is done ("Done:") and what is left
("Left:"). Rows are in the maintainer's order: the sections nearer the top first.

**Markers** in the state cell:

| Marker | Means |
|---|---|
| `· bot` | an agent may take it unattended |
| `· person` | needs a person: the maintainer's word, a device or a bench, a workflow, vendored code, `unsafe`, or security-critical code |
| `· split` | broken into steps, the rows under it; take a step, not this row |
| `· after K3a` | waits until row K3a is gone (a done row is deleted) |
| `S`, `M`, `L` | small, medium, large |

**A step** (`K3a`: its row's ID and a letter) is one small change in one place, and says:
"Do:" what to change; "Where:" the files (and the functions in them); "Test:" the test to
add, its name and file, and what it shows; "Done when:" the test passes and so does
`cargo xtask test --profile ci`.

**To take one:** take the top open step; its "Do:", "Where:" and "Test:" say what to do.

**To close one:** delete its row (git keeps it); if it was the last step of a `· split`
row, bring that row up to date or delete it too. A step that is only partly done is left,
with what is done added to it. Add a `CHANGELOG.md` line in a user's words when a user would
notice. `python3 scripts/gaps-check.py` says whether the file keeps this shape (CI runs it).

**Not a row** (the maintainer, 2026-11-27): a native speaker's reading of a translation. Those
come from people's reports, as issues, not from this file.

**To add one:** write it as a step is written (small, one place, its files, its test, its
"Done when"), mark it `· bot` or `· person`, and a bot can take it the same day.


## Open rows

The list was cleared on 2026-12-15 (the maintainer: it was old and no longer matched the
system); git history keeps the old rows. Add a row only for a defect found by running something.

| #   | Gap | Status | How it closes |
|-----|-----|--------|---------------|
| G2 | Add URL keeps two warning lines (a warning held to the field's width wraps, and Download moved 9pt as it appeared); the macOS and Linux `add-url` goldens are rewritten (the phone's is unchanged), the Windows one is not | OPEN · bot · S | Left: Windows' from CI's `goldens-new-windows-latest` artifact once this is pushed. Done when CI's golden test passes on all three. |
| G3 | The toolbar's More menu is now held for the control port on Windows and Linux (it was on macOS only); the port's side passes (`cargo test --workspace`, the Linux GUI check 99 of 99), a person's click is unseen | OPEN · person · S | Left: the More menu clicked by hand on Linux and Windows, to see the system's menu still opens for a person. Done when it does. |
