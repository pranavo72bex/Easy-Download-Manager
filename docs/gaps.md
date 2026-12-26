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

**To take one:** take the top open row or step marked `· bot`; its "Do:", "Where:" and "Test:" say
what to do. None left: take a round of "The improvement loop".

**To close one:** delete its row (git keeps it); if it was the last step of a `· split`
row, bring that row up to date or delete it too. A step that is only partly done is left,
with what is done added to it. Add a `CHANGELOG.md` line in a user's words when a user would
notice. `python3 scripts/gaps-check.py` says whether the file keeps this shape (CI runs it).

**Not a row** (the maintainer, 2026-11-27): a native speaker's reading of a translation. Those
come from people's reports, as issues, not from this file.

**To add one:** write it as a step is written (small, one place, its files, its test, its
"Done when"), mark it `· bot` or `· person`, and a bot can take it the same day.

## Open rows

A row comes from something that was run: a defect seen, or a number measured in "The improvement
loop". An idea without either is not a row, unless the maintainer asks for it.

| #   | Gap | Status | How it closes |
|-----|-----|--------|---------------|
| G6 | 0.10.8 for computers (2026-12-24), 0.10.7 for Android and extension 3.7.0 (2026-12-23) are out, but not everywhere people get EDM | OPEN · person · S | Left: Edge Add-ons has not been sent 3.7.0 (the maintainer cancelled the `edge` job; rerun it, or Actions › "Edge Add-ons, upload and submit"); the package managers, from 0.10.8's `edm_0.10.8_package-managers.zip` (`docs/RELEASING.md`, "Package managers"). |
| FP3 | Every GPUI upgrade means fitting EDM's patches again: three files (`vendor/patches/gpui_platform_linux.patch`, `gpui_platform_windows.patch`, `gpui_renderer_wgpu.patch`) | OPEN · person · S | Every topic has its answer, against upstream's main of 2026-12-25 (`vendor/README.md`, the table's last column). Do: at the GPUI release after 0.3.0 drop those upstream has by then (`x11-place`, `win-drag-out`, `dwrite-rtl`, `variable-weight`, Windows' `theme`) and look again at `mica` and `gl-limits`; the maintainer offers the rest one at a time, smallest first: `x11-drop-all`, `x11-a11y`, `software-gl`, `x11-insets`, Linux's `theme`, and `x11-drag-out` last, after a discussion there. Sending is public and under the maintainer's name. Done when: those that fit upstream are sent. |
| IM1 | The weekly benchmark failed on 2026-12-22: big40's `cpuMs` was 11,020 ms against 5,225 ms the run before, over the 6,420 allowed | OPEN · bot · S | Do: read the first run of `bench.yml` after 2026-12-22 (it is due on Tuesday 2026-12-29); about half of 11,020 is expected. Still over: find the cause by halving the commits between the two runs, and mend it. Where: `.github/workflows/bench.yml`, `bench/README.md`. Test: `node bench/bench.mjs big40`, before and after. Done when: the weekly job is green on `main`. |
| IM2 | With 20 downloads queued and 100 rows EDM takes 24.5% of a core on the M1 Mac, against 16.3% at `f5c9d42d` (November); 0.10.8 takes 24.7%, so connectors are not the cause | OPEN · bot · split · M | Profiled on 2026-12-26 (`sample`, 22.5% of a core that day). Of the busy time: writing files 20.6%, opening files 17.9%, checksums 17.9%, reading each row's connections 9.0%, drawing the window about 9%. Left: the steps below. Done when: it is 16.3% or less within the spread of the runs, or `docs/current.md` says what the rest pays for. |
| IM2a | Every connection notes how far it is four times a second, and each note makes two trips to the blocking pool, one to seek and one to write | OPEN · bot · S | Do: `open_ledger` gives an `Arc<std::fs::File>` (`into_std` of tokio's), and `put` takes it by `&`, and seeks and writes in one `spawn_blocking`; the same 20 digits, still awaited before going on, so the ledger never runs ahead of the bytes. Tried on 2026-12-26, not kept in the code: 18.9% (18.4 to 23.9) against 22.5% (22.2 to 24.6), three runs each, too few to count as proven. Where: `put` in `crates/edm-core/src/download/files.rs`, `open_ledger` in `download.rs`, and their callers in `download/ranged/`. Test: `python3 scripts/ui-bench.py --only busy --rows 100`, six runs each of the build before and after, in turns (single runs differ by up to 5 points), and edm-core's tests, the resuming ones too. Done when: the median is lower by more than the spread; otherwise it is written in `docs/current.md` as tried. |
| IM2b | The window reads the disk for connections more than it must: the size of a part file even where its ledger already says it, and ten times a second for as long as a one-connection download runs | OPEN · bot · after IM2a · S | Do: ask for the part file's size only where `read_ledger` gives nothing (`started` is then: either was found), and in `refresh_slices` count a row as unseen only while its slices are missing or empty, not while they are fewer than two. Tried with IM2a on 2026-12-26, not kept in the code: 20.6% (19.9 to 23.1), three runs, so no gain over IM2a alone is shown. Where: `connections` in `crates/edm-core/src/queue/inspect.rs`; `READ_UNSEEN_EVERY` in `crates/edm-gpui/src/window/table/slices.rs`. Test: `python3 scripts/ui-bench.py --only busy --rows 100`, six runs each of the build before and after, in turns (single runs differ by up to 5 points), and a test that a one-connection row is not read again at that pace. Done when: as IM2a. |
| IM2c | Opening files takes 17.9% of the busy time, and which code opens them so often is not known | OPEN · bot · after IM2b · S | Do: profile again, follow the opens up to their callers, and keep open, or stop opening, what is opened again and again. Where: `crates/edm-core/src/download/` and `queue/`. Test: `python3 scripts/ui-bench.py --only busy --rows 100`, six runs each of the build before and after, in turns (single runs differ by up to 5 points). Done when: as IM2a, or `docs/current.md` says why each open is needed. |
| IM2d | Checksums take 17.9% of the busy time (`digest_blocking`) | OPEN · bot · after IM2c · S | Do: find which checksums run for a download that was given none to compare with, and whether any file is read twice for one; stop only those that nobody reads. One that proves a file whole stays. Where: `digest_blocking` in `crates/edm-core/src/checksum.rs`, and who calls the function above it. Test: `python3 scripts/ui-bench.py --only busy --rows 100`, six runs each of the build before and after, in turns (single runs differ by up to 5 points). Done when: as IM2a, or `docs/current.md` says what each checksum is for. |
| IM3 | With 300 downloads added at once and 100 rows EDM takes 13.5% of a core on the M1 Mac, against 9.1% at `f5c9d42d` | OPEN · bot · after IM2 · S | Do: measure again once IM2 is closed, as the cause may be the same; if it is still higher, profile it and mend it. Where: as IM2, and `crates/edm-core/src/queue/`. Test: `python3 scripts/ui-bench.py --only many --rows 100`, before and after. Done when: it is 9.1% or less within the spread of the runs, or `docs/current.md` says what the rest pays for. |
| IM4 | With 10,000 rows EDM's resident memory on the M1 Mac is 222 MB, against 143 MB at `f5c9d42d`; the footprint fell from 85 to 81 MB, so it may be only pages the system can take back | OPEN · bot · S | Do: compare the regions of both (`vmmap -summary`), and say which grew and whether it is EDM's own; mend it only if it is. Where: `scripts/ui-bench.py` starts EDM with the rows; `crates/edm-core/src/memory.rs` is the allocator. Test: `python3 scripts/ui-bench.py --only idle --rows 10000`, before and after. Done when: it is 143 MB or less, or `docs/current.md` says what the difference is. |
| CN3 | `edm.torrent` starts a worker thread for each core (10 threads at rest on the M1 Mac), while `edm.video` starts two (4 threads) | OPEN · bot · S | Do: measure one torrent from a second `edm.torrent` on the same computer with `TOKIO_WORKER_THREADS` at 2, 4 and 8, which needs no new build: seconds, processor time and memory; then set the smallest number that loses no speed. Where: `run` in `crates/edm-connector-torrent/src/program.rs`; `tests/program.rs` beside it already runs two that fetch from one another (its files are 600 KB, take some hundred MB). Test: those tests, and the three measurements before and after in the commit. Done when: the number is set, or `docs/current.md` says why one for each core stays. |
| CN1 | The Grabber's reading of a site (following its links, and a page's offline copy) runs inside EDM, about 1,000 lines and more, though it is not downloading | OPEN · bot · M | Do: first a plan in this row, in steps (`CN1a` …): what a connector must be able to answer that it cannot today (a list of links, page by page), and what stays (the Grabber's window, the queue); then move it into a third connector of EDM's own program, off until it is used. The window stays as it is. Where: `crates/edm-shell/src/lists/crawl.rs`, `lists/offline*`, `crates/edm-core/src/connectors/`. Test: the Grabber's own tests pass unchanged. Done when: EDM itself no longer reads pages for the Grabber, and the memory of a crawl is freed when it ends (both numbers in the commit). |
| CN2 | YouTube's own framed streams are fetched inside EDM (`crates/edm-core/src/youtube/`, about 2,000 lines), though only `edm.video` needs them | OPEN · bot · after CN1 · L | `docs/how-it-works.md` kept them in the core because a framed format has no address to hand over; `edm.torrent` shows the other way, a connector that downloads by itself. Do: a plan in steps first, then move the fetching behind `edm.video`; HLS and DASH stay, as they serve every site. Test: the tests of `youtube/framed` pass in their new place; "Reading YouTube from home" in `docs/RELEASING.md`. Done when: `crates/edm-core` has no YouTube code left but the test of whether an address is a video page, no speed is lost, and Android still works. |
| QL1 | The guide tells people to click **OK** in Options, and that nothing is used until they do; Options keeps each change as it is made and has only **Done**, no OK and no Cancel | OPEN · bot · S | Do: say what the window does. Where: `docs/guide/options.md` ("Changing settings"), `browser-downloads.md` step 5, `options-general.md` (it names a **Cancel**), and every other page that sends people to Options (search for `**OK**`; other windows do have an OK, so look at each); the truth is `crates/edm-gpui/src/options.rs`, where `instant` is always on. Test: each step of the changed pages done once in EDM. Done when: no page names a button that its window does not have. |
| QL2 | How a newcomer fares on the first day is not known: "Clicks" counts steps, not where one stops and wonders | OPEN · bot · S | Do: with an empty home, do the first four things of "Clicks" as somebody who has never seen EDM, and note every place where nothing says what to do next, a word is not explained, or a wait shows nothing. Mend the words and waits; write what needs more as a `· person` row. Where: `docs/guide/first-download.md` and `browser-downloads.md` for the path; the words in `crates/edm-desktop-base/src/view/` and `assets/i18n`. Test: the same walk again; `scripts/human-qa.py`. Done when: no such place is left on the four, or each has its row. |
| QL3 | Not every failure is known to say what to do about it: a test shows that each is recognised, not that its sentence helps | OPEN · bot · after QL2 · S | Do: for each reason, write beside it the one thing that gets the person further (try again, Update link, another folder, wait), and check that the sentence says it and that the row or its details already offer it. Where: `crates/edm-desktop-base/src/view/format/reasons.rs`, `docs/guide/failures.md`, `assets/i18n`. Test: in `view/format/tests.rs`, every reason has a section in `failures.md`. Done when: that passes and no sentence only states the fault, unless nothing can be done, which it then says. |
| QL4 | What a person must do by hand after trouble that has passed is not counted: the network back, the computer awake, a full disk emptied, a drive plugged in again, EDM killed | OPEN · bot · after QL3 · M | Do: cause each of the five during a download, and count the clicks until it goes on and the bytes fetched twice. Where one is needed though EDM could know that the cause is gone, mend that. Where: `scripts/stress-check.py`; `crates/edm-core/src/queue/`. Test: one test for each that is mended. Done when: the five numbers stand in "Clicks", and each click left has its reason. |
| QL5 | Whether words are cut off in the longest languages, at the largest text size and in the smallest window is not known | OPEN · bot · after QL4 · M | Do: take pictures of the main window, Add URL, Download details and each page of Options in the three languages with the longest words, at the largest Text size; mend what is cut off or overlaps by wrapping or giving room, not by moving things. Where: `crates/edm-gpui/src/`. Test: a golden picture of each place mended. Done when: every word in those pictures can be read whole, or in its tooltip. |
| FU1 | An update must never lose a list or a setting, but only one old release's saved list is kept as a test (`queue-0.10.7`) | OPEN · bot · S | Do: add the home of 0.10.8 (list, a half-done download, settings, schedules, site rules; made by that release, with made-up addresses and no sign-ins), open it in today's EDM, and see that all of it is there and the half-done one goes on. From then on each release adds its own: say so in `docs/RELEASING.md`. Where: `crates/edm-core/tests/fixtures/`, `crates/edm-shell/src/settings/tests.rs`. Test: that one, for each kept home. Done when: it passes, and the release steps name it. |
| FU2 | EDM takes updates signed by one key only (`SIGNING_KEY`): were it lost or stolen, no installed EDM could be moved to a new one, as happened to 0.10.1 to 0.10.6 | OPEN · person · S | Do: the maintainer makes a second key, kept apart from the first and never used until it is needed; EDM then takes a manifest signed by either. The sooner, the more installed copies know it. Where: `crates/edm-shell/src/app/update.rs`; `cargo xtask update-key`; `docs/RELEASING.md`, "The update-signing key". Test: in `app/update/tests.rs`, each key is taken and a third refused. Done when: a release carries both, and how to change over is written down. |
| FU3 | The Android app is built for Android 15 (`compileSdk` and `targetSdk` 35); newer phones run it in the older version's manner | OPEN · bot · M | Do: read what changes for apps that target the next version, raise both numbers, and mend what differs (going back, drawing to the edges, large screens, background work). `minSdk` stays 29. Where: `crates/edm-android/android/app/build.gradle.kts`, `EdmService`, `EdmActivity`. Test: on emulators only, Android 10 and the newest: add, pause, resume, finish in the background, restart the phone. Done when: both pass. |

## The improvement loop

How EDM keeps getting better. The maintainer, 2026-12-26: no more features and no more packages in
EDM itself; the loop makes what is there work smoother, with no significant change to the window's
look. EDM is a download manager and gets lighter: a new feature, if one is needed, is a connector
(`docs/connectors.md`), and what is not a download manager's work moves out into connectors (rows
`CN`). The two that come with EDM get better and lighter in every round.

**A round has three parts, each its own commit:**

- **Lighter**: the area of the first table with the oldest "Last round"; of equals, the upper one.
- **Smoother**: the same from the second table.
- **Connectors**: the same from the third table; or, while one is open, the top step of a `CN` row.

**Each part goes so:**

1. **Measure** with the area's command, on a release build with nothing else running, medians of
   three runs. This is the "before". For "Smoother", do the thing by hand or through the control
   port as well, and count its steps and waits.
2. **Find** the one worst thing: a failure, a number worse than "Now", the largest cost in a
   profile, a file nothing reads, a wait with nothing said, words that do not say what to do next.
   What is not mended at once is written as a row above (`IM` and the next number).
3. **Mend** it at its cause: its test first, the smallest change, code taken out before code put in.
4. **Measure again** with the same command. Keep the change only if it is better by more than the
   spread of the runs and no limit below got worse; otherwise take it out, and write what was tried
   in `docs/current.md`, so that nobody tries it twice.
5. **Raise the bar**: the new number in "Now" (and in the baseline or floor file the command reads),
   the day in "Last round", both numbers in the commit. "Now" only gets better; making it worse
   needs the maintainer's word.

Then the next round. Nothing found is an answer too: put the day in "Last round" and go on.
**Stop** when every area has had a round since the last release and none found anything; the next
release, or a red scheduled job, starts it again.

**Allowed in "Smoother" without asking:** a clearer sentence, a wait shown or shortened, focus and
keys that go where they should, a mistake that can be undone, an accessible name, text that no
longer cuts off or jumps. Changed words are changed in every file of `assets/i18n`.

**Not allowed in a round:** a feature in EDM itself, an option, a page or a dependency; anything under "Not
wanted" in `docs/current.md`; a button, menu or panel moved, added or restyled; a change to
`docs/behaviour-contract.md`. A round that needs one writes the row `· person` with its proposal,
and goes on.

| Lighter | Better means | Now | Command | Last round |
|---|---|---|---|---|
| Disk space | Fewer bytes in EDM's home, and nothing left behind by a deleted download or an older EDM | The maintainer's home: 4.2 MB, 4.15 of them two dead caches that go at the next start | `du -ak` of a home after `scripts/human-qa.py`; a listing of the person's own home, names and sizes only | 2026-12-26 |
| Processor | Less at rest and while downloading | Busy 24.5% of a core, 300 added at once 13.5% (rows IM2a to IM2d, IM3) | `scripts/ui-bench.py --only idle,busy,many` | 2026-12-25 |
| Memory | Less at rest and while downloading | "Limits" below; row IM4 | `scripts/ui-bench.py --only idle`; `scripts/memory-check.py` | 2026-12-25 |
| Program size | Fewer bytes | "Limits" below | `scripts/binary-size.py`; `cargo bloat --release -p edm-gpui --crates` | 2026-12-25 |
| Download speed | Less time, processor and data fetched twice | Red, row IM1 | `bench.yml`'s last run; `node bench/bench.mjs` | 2026-12-22 |

| Smoother | Better means | Now | Command | Last round |
|---|---|---|---|---|
| Errors and empty places | Each says what happened and what to do next | Every sign of the 37 known failures is found (a test) | Every sentence of `crates/edm-desktop-base/src/view/format/reasons.rs` and each empty list, read as a newcomer | 2026-12-26 |
| Failures and recovery | No failed phase, no new crash | Deep fuzz green on 2026-12-26 | `scripts/stress-check.py`; `fuzz.yml`'s last run | never |
| Keyboard | Everything reached without a mouse, and where the focus is can be seen | Not counted | Tab through each window | never |
| Everyday things | A click, a question or a wait less | "Clicks" below; rows QL1 to QL5 | Count again; `scripts/human-qa.py` | 2026-12-24 |
| Opening and lists | Less time to the first frame, a scroll, a sort, a search | "Limits" below | `scripts/ui-bench.py --only start,list`; `scripts/launch-latency.py` | 2026-12-25 |

| Connectors | Better means | Now | Command | Last round |
|---|---|---|---|---|
| Video pages (`edm.video`) | Less memory and time for one page read; it ends when idle | At rest 12.1 MB resident, 3.0 MB footprint, 4 threads, 8 to 25 ms to its first answer (M1 Mac, 2026-12-26); reading a page not measured | Resident memory and time of `--connector edm.video` while it reads one page | never |
| BitTorrent (`edm.torrent`) | Less memory and processor for one torrent; it ends when idle | At rest 11.7 MB resident, 3.1 MB footprint, 10 threads, 9 ms to its first answer (M1 Mac, 2026-12-26); with a torrent not measured (row CN3) | The same of `--connector edm.torrent` with one torrent of `scripts/fixtures` or a Blender movie | never |
| Sites and YouTube | More sites pass; none that passed fails | Sites 6 passed, 0 failed, 5 not judged (2026-12-26); YouTube 4 of 4 `OK` | `sites.yml`'s last run; "Reading YouTube from home" in `docs/RELEASING.md` | 2026-12-25 |

Beside the rounds, at each release: the Coverage job's floor (90% of lines) and
`scripts/contract-coverage.py`'s (95%) go up or stay, and `audit.yml`'s and `vendor-next.yml`'s last
runs are read (three patch files, row FP3).

**Each release** needs, besides: every scheduled job green or its reason a row here (one that can
never pass is taken out), at least one number of "Now" better than in the release before, and the
limits measured again.

**Ready for later:** what is saved today must open in every later EDM (row FU1), and what EDM leans on
(the systems, the browsers' extension rules, GPUI, the sites) is tried before it changes for users:
`vendor-next.yml` and `sites.yml` do so for the last two. A new version of a system or a browser that
is announced gets a `FU` row when its preview is out, not when people report it.

### Limits

The maintainer, 2026-12-22: EDM made "faster lighter and easy to use is our first priority", and
"easy to maintain as well". **A change that breaks a limit is not committed**, even if its tests
pass.

| | Limit | Last measured | How |
|---|---|---|---|
| Opening EDM, 100 rows | No slower than last measured | 0.33 s on an M1 Mac (0.33 to 0.37), 0.35 s with the file cache emptied (0.35 to 0.58); 0.67 s on the Windows laptop, from the older baseline | `ui-bench.py --only start` |
| Click in the browser to the first request | No slower than last measured | On the Mac 74 ms cold (slowest 90), 54 ms warm (slowest 61), medians of 7 | `launch-latency.py` |
| At rest | No connector running; memory no higher | 52 MB on the Mac with 100 rows, 81 MB with 10,000 (footprint); 64 MB on Windows (resident), from the older baseline; 0.03% of a core on the Mac with 100 rows, 0.1% with 10,000 | `memory-check.py`, `ui-bench.py --only idle` |
| EDM's program | No larger than last measured | 23,790,416 bytes (macOS arm64) | `binary-size.py` |
| A video page read | At most 200 ms longer | On the Mac 2.3 s at first (2.3 to 2.5) and 1.0 s again, by the connector's program; 2.3 s (2.3 to 2.4) and 0.95 s (0.9 to 1.0) before it. Medians of eight runs, 2026-12-24 | `examples/youtube_read.rs`, before and after |
| Video and torrents | Work with nothing to install, choose or allow | As today | `human-qa.py` |

The Mac's numbers are of the release build of commit `3517297c`, taken on 2026-12-25, medians of
three runs unless the row says otherwise; `scripts/ui-bench-baselines/darwin-arm64.json` holds every
figure. A difference within the spread of the runs is no difference. Windows' baseline is of an
older build, and is not waited for (the maintainer, 2026-12-25).

**Where the time to open goes** (M1 Mac, 100 rows, 2026-12-24, medians of 15). What is left
over 30 ms is macOS's or the frame's own: the keyboard's layout (52 ms) and AppKit's application
(43 ms), both asked by GPUI on the window's thread as it is made, the layout for the keys EDM binds
before its first frame; the window (47 ms); the first draw (35 ms). Taken out: the system's store
asked for a proxy password with no user name (34 ms), every installed font listed (59 ms), and the
Mac's region asked of three programs during the first draw (37 ms).

### Clicks

Counted from the code and the guide on 2026-12-24, on a computer, a fresh install, EDM's window
open. A step in the browser's own store is counted apart. A proposal answered "no" is not made again.

| Thing | First time | After that | Questions | Proposal |
|---|---|---|---|---|
| A link pasted | 2: Add URL (the copied link is in it), Download | 2 | 0 | **P1: yes, done** (the maintainer, 2026-12-24). Ctrl+V or ⌘V on the list with one link copied starts it at once: 1 step. Several links open "Links on the clipboard" as before |
| A link clicked in the browser | 1 in EDM (the browser's button in the bar over the list), the store's own two, then the link | 1 | 0 | None: what is left is the browser's |
| A video | 2: Add URL, Download (the setting's quality); on its page 1, or 2 with a quality chosen | the same | 0 | None |
| A torrent | 2 for a magnet link copied. 4 before a click on one comes to EDM: Options, Connectors, Configure, "Use EDM for magnet links" | 1 | 0; Windows asks once about its firewall | **P2: no** (left to the bot, 2026-12-24). It was: after the first magnet link added by hand, the bar over the list offers "Open magnet links with EDM", once. It is one more question for a thing set once, and P1 already starts a copied magnet link in 1 step |
| Pausing all | 2: More, Stop all | 2 | 0 | **P3: no** (left to the bot, 2026-12-24). It was: Stop all stands in the toolbar while two or more downloads run. A button that comes and goes moves the ones beside it, to save one click |
| Finding a finished file | 1: Open or Open folder in "Download complete" | 1: Open on its row; its folder 2, on the row's menu | 0 | None |

## Kani verification rules

Follow the Kani harness checklist and `#[kani::proof_for_contract]` pattern in `docs/context/kani.md` whenever touching core logic or adding harnesses.
