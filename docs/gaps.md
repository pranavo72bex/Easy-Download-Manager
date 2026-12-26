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
| IM5 | Nobody can see whether the rounds make EDM better: the numbers are in this file and in commits, and README.md has no graph | OPEN · bot · S | Do: a section "Better every round" in `README.md` with the graph described in "The graph" below, its first two points taken from the table there. Libraries and Clicks start with one point, counted on the day. Mermaid, which GitHub draws itself: no script, no picture file, no dependency. Where: `README.md`. Test: open it in a Markdown preview that draws Mermaid; each chart shows, and its last point is the number in the table. Done when: all six charts are in `README.md`, and the table under "The graph" is taken out of this file, so that the numbers are in one place. |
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
| FU2 | EDM takes updates signed by one key only (`SIGNING_KEY`): were it lost or stolen, no installed EDM could be moved to a new one, as happened to 0.10.1 to 0.10.6 | OPEN · person · S | Do: the maintainer makes a second key, kept apart from the first and never used until it is needed; EDM then takes a manifest signed by either. The sooner, the more installed copies know it. Where: `crates/edm-shell/src/app/update.rs`; `cargo xtask update-key`; `docs/RELEASING.md`, "The update-signing key". Test: in `app/update/tests.rs`, each key is taken and a third refused. Done when: a release carries both, and how to change over is written down. |

## The improvement loop

How EDM keeps getting better. The maintainer, 2026-12-26: no more features and no more packages in
EDM itself; the loop makes what is there work smoother, with no significant change to the window's
look. EDM is a download manager and gets lighter: a new feature, if one is needed, is a connector
(`docs/connectors.md`), and what is not a download manager's work moves out into connectors (rows
`CN`). The two that come with EDM get better and lighter in every round. A round itself adds no
feature at all, not even as a connector.

**Every round is to make each of these five better** (the maintainer, 2026-12-26), each its own
commit:

- **Processor**: its area of the first table.
- **Memory**: its area of the first table.
- **Space**: "Disk space" or "Program size" of the first table, the one with the older "Last round".
- **Libraries**: its area of the first table.
- **UI/UX**: the area of the second table ("Smoother") with the oldest "Last round"; of equals, the
  upper one.

An open `IM` row about one of the five is that part's work, before anything new is looked for.
"Download speed" has no part of its own: it may not get worse, and is worked on when its job is red.

**Then two more, each its own commit:**

- **Connectors**: the area of the third table with the oldest "Last round"; or, while one is open,
  the top step of a `CN` row.
- **Ready for later**: the same from the fourth table.

**A round ends** with its point on the graph ("The graph" below), in a last commit.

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

Then the next round. Nothing found is an answer too: put the day in "Last round", write in
`docs/current.md` what was tried, and go on; the graph then shows a flat line, never a made-up gain.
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
| Libraries | No crate that is not needed, and no old one; none added ("Libraries" below the tables says which may go) | Not counted | `cargo tree -p edm-gpui -e normal --prefix none \| sed 's/ (.*//' \| sort -u \| wc -l`; `cargo tree -d` for those there in two versions | never |
| Download speed | Less time, processor and data fetched twice | Red, row IM1 | `bench.yml`'s last run; `node bench/bench.mjs` | 2026-12-22 |

| Smoother | Better means | Now | Command | Last round |
|---|---|---|---|---|
| Errors and empty places | Each says what happened and what to do next | Every sign of the 37 known failures is found (a test) | Every sentence of `crates/edm-desktop-base/src/view/format/reasons.rs` and each empty list, read as a newcomer | 2026-12-26 |
| Failures and recovery | No failed phase, no new crash | Deep fuzz green on 2026-12-26 | `scripts/stress-check.py`; `fuzz.yml`'s last run | never |
| Keyboard | Everything reached without a mouse, and where the focus is can be seen | Not counted | Tab through each window | never |
| Everyday things | A click, a question or a wait less | "Clicks" below | Count again; `scripts/human-qa.py` | 2026-12-24 |
| The first day | A newcomer never stops and wonders | Not walked | With an empty home, do the first four things of "Clicks" as somebody who has never seen EDM; note each place where nothing says what to do next, a word is not explained or a wait shows nothing | never |
| The guide | Every page says what the window does | Wrong on Options: `options.md`, `browser-downloads.md` step 5 and `options-general.md` name an OK or a Cancel, but it keeps each change at once and has only Done (`instant` in `crates/edm-gpui/src/options.rs`) | Do each step of the page of `docs/guide/` least lately changed, in EDM | never |
| What to do about a failure | Its sentence says the one thing that helps, and the row offers it | Not counted: the test shows that a failure is recognised, not that its sentence helps | Each reason of `reasons.rs` beside its section in `docs/guide/failures.md` | never |
| After trouble has passed | Fewer clicks until it goes on, and fewer bytes fetched twice | Not counted | During a download, one of: network gone and back, computer asleep, disk full, drive pulled out, EDM killed; `scripts/stress-check.py` | never |
| Words that fit | None cut off or overlapping | Not counted | Pictures of the main window, Add URL, Download details and Options, in the three languages with the longest words, at 200% Text size and the smallest window | never |
| Opening and lists | Less time to the first frame, a scroll, a sort, a search | "Limits" below | `scripts/ui-bench.py --only start,list`; `scripts/launch-latency.py` | 2026-12-25 |

| Connectors | Better means | Now | Command | Last round |
|---|---|---|---|---|
| Video pages (`edm.video`) | Less memory and time for one page read; it ends when idle | At rest 12.1 MB resident, 3.0 MB footprint, 4 threads, 8 to 25 ms to its first answer (M1 Mac, 2026-12-26); reading a page not measured | Resident memory and time of `--connector edm.video` while it reads one page | never |
| BitTorrent (`edm.torrent`) | Less memory and processor for one torrent; it ends when idle | At rest 11.7 MB resident, 3.1 MB footprint, 10 threads, 9 ms to its first answer (M1 Mac, 2026-12-26); with a torrent not measured (row CN3) | The same of `--connector edm.torrent` with one torrent of `scripts/fixtures` or a Blender movie | never |
| Sites and YouTube | More sites pass; none that passed fails | Sites 6 passed, 0 failed, 5 not judged (2026-12-26); YouTube 4 of 4 `OK` | `sites.yml`'s last run; "Reading YouTube from home" in `docs/RELEASING.md` | 2026-12-25 |

| Ready for later | Better means | Now | Command | Last round |
|---|---|---|---|---|
| Lists and settings of older releases | Each release's home opens in today's EDM with nothing lost, and a half-done download goes on | One saved list kept (`crates/edm-core/tests/fixtures/queue-0.10.7`); no whole home | Make a home with the newest release (made-up addresses, no sign-ins), keep it as a fixture, and test that it opens | never |
| Systems | EDM works on the newest and the next macOS, Windows, Linux desktops and Android as on today's | Android is built for 15 (`targetSdk` 35 in `crates/edm-android/android/app/build.gradle.kts`); the others not looked at | Read what the next version changes for apps; try it on an emulator or a test machine; `minSdk` stays 29 | never |
| Browsers | The extension works under the rules the browsers have announced | Not looked at | The browsers' notes on extensions against `crates/edm-catcher/`; `store-check.yml`'s last run | never |
| What EDM is built on | Its next versions build and pass; fewer patches of EDM's own | Three patch files (row FP3) | `vendor-next.yml`'s and `audit.yml`'s last runs | never |
| Updates | An installed EDM can always take the next one | One signing key (row FU2) | An update from the release before, tried from start to end | never |

**Libraries: which may go** (the maintainer, 2026-12-26). A library that is needed stays, even if the
number then does not fall. Only these are taken out:

- one that is not needed: nothing uses it, or Rust, the system or a crate already there does the
  same with nothing lost;
- an old one: an older version beside a newer one of the same crate, or one no longer maintained
  whose work a crate already there does.

For these removals a round may change `Cargo.lock` without asking; any other change to it is asked
for first, as `AGENTS.md` says. Before one goes, look for its uses on every system (Windows, Linux,
macOS, Android), in features, build scripts and tests. After it, `cargo xtask test --profile ci`
passes and no limit below got worse; otherwise it stays.

Beside the rounds, at each release: the Coverage job's floor (90% of lines) and
`scripts/contract-coverage.py`'s (95%) go up or stay, and `audit.yml`'s and `vendor-next.yml`'s last
runs are read (three patch files, row FP3).

**Each release** needs, besides: every scheduled job green or its reason a row here (one that can
never pass is taken out), at least one number of "Now" better than in the release before, and the
limits measured again.

### The graph

Six small charts in `README.md`, "Better every round" (row IM5 makes them), one for each number,
since their units differ. Lower is better in all six. Every round adds one point to each, also
where nothing changed, and a number that got worse is shown as it is.

| Part | Number | 2026-11-11 (`f5c9d42d`) | 2026-12-25 (`3517297c`) | From |
|---|---|---|---|---|
| Processor | % of a core, 20 downloads queued, 100 rows | 16.3 | 24.5 | `ui-bench.py --only busy` |
| Memory | MB of footprint at rest, 100 rows | 53 | 52 | `ui-bench.py --only idle` |
| Space | MB of EDM's program (macOS arm64) | 19.95 | 23.79 | `binary-size.py` |
| Libraries | Crates in the program; flat is right once only needed ones are left | not counted | not counted | "Libraries" above |
| UI/UX | Seconds to the first frame, 100 rows | 0.43 | 0.33 | `ui-bench.py --only start` |
| UI/UX | Clicks: the column "After that" of "Clicks" added up, a range by its larger number | not counted | not counted | "Clicks" below |

- **Every point** is the median of three runs of the release build on the same M1 Mac. Another
  computer's number is never put on the same line.
- **Each chart** is a Mermaid block, its scale from 0 so that a small change does not look large:

  ```mermaid
  xychart-beta
    title "Processor: % of a core, 20 downloads queued"
    x-axis ["11 Nov", "25 Dec"]
    y-axis "%" 0 --> 30
    line [16.3, 24.5]
  ```

- **Under the charts** one line for each round: its day, its commit, and what a user gains from it.
  UI/UX work that no number shows, such as a clearer sentence, is told there.
- **More than 12 points**: the oldest ones go, but the first stays.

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
