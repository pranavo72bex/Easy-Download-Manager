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
| `· bot` | a free-model bot may take it (`scripts/ai-improve-pick.py` picks the next) |
| `· person` | needs a person: the maintainer's word, a device or a bench, a workflow, vendored code, `unsafe`, or security-critical code |
| `· split` | broken into steps, the rows under it; take a step, not this row |
| `· after K3a` | waits until row K3a is gone (a done row is deleted) |
| `S`, `M`, `L` | small, medium, large |

**A step** (`K3a`: its row's ID and a letter) is one small change in one place, and says:
"Do:" what to change; "Where:" the files (and the functions in them); "Test:" the test to
add, its name and file, and what it shows; "Done when:" the test passes and so does
`cargo xtask test --profile ci`; "Skill:" the pages to read first (`docs/ai-skills/`).

**To take one:** a bot is given its step with its context (`scripts/ai-context.py`). A
person runs `python3 scripts/ai-improve-pick.py --all` for what the bots will take, and
`gh issue list --label bot:improve` for what they have taken, and leaves those to them.

**To close one:** delete its row (git keeps it); if it was the last step of a `· split`
row, bring that row up to date or delete it too. A step that is only partly done is left,
with what is done added to it. Add a `CHANGELOG.md` line in a user's words when a user would
notice. `python3 scripts/gaps-check.py` says whether the file keeps this shape (CI runs it).

**Not a row** (the maintainer, 2026-11-27): a native speaker's reading of a translation. Those
come from people's reports, as issues, not from this file.

**To add one:** write it as a step is written (small, one place, its files, its test, its
"Done when"), mark it `· bot` or `· person`, and a bot can take it the same day.

## Not wanted: do not add back, and do not write rows that grow them

The maintainer, 2026-12-15: "non download manager feature like zip gif etc we have removed it".
EDM downloads files; it does not unpack archives (ZIP, RAR, 7z, tar, archive passwords, multi-part
sets, "Unpack when done"), cut clips or make GIFs, convert to MP3 or other sound formats, save
sites to read offline, check publishers' signatures, read feeds, turn share pages into files,
record RTMP, or open a dialog where a line in
an existing window does. A row that asks for any of these is closed by deleting it.

## Open rows

The list was cleared on 2026-12-15 (the maintainer: it was old and no longer matched the
system); git history keeps the old rows. Add a row only for a defect found by running something.

| #   | Gap | Status | How it closes |
|-----|-----|--------|---------------|
| MIN3 | Non-download features removed 2026-12-15: MP3 conversion, following a feed (B75), file-host share links, RTMP recording and its "Stop recording after" option. RTMP removal committed 2026-12-16 after a clean `cargo test --workspace`. Left: a visible `human-qa.py` run, comparing with the 2026-12-15 runs | IN PROGRESS · S · person · approved 2026-12-15 ("I do not want non download manager features") | Done when the RTMP removal is committed, `cargo test --workspace` passes and `human-qa.py` shows no row failing that held before the removals |
| QA1 | `human-qa.py` on 2026-12-15 held 75 of 98 rows, before the removals (0b87629c~1) and after them alike: B01, B19, B25, B42, B49, B62, B65, B67, B68, B69, B73, B75, B77, B85, B86, B92, B94, B97, B98, B99 and U23 fail; B82 failed in one run of two | OPEN · L · person | Each failing row investigated from its printed reason and fixed (or its check fixed where the check is wrong), the contract row kept as written unless the maintainer approves a change; done when a visible run holds every row |
