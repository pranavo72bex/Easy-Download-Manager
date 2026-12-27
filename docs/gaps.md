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
| IM1 | The weekly benchmark failed on 2026-12-22: big40's `cpuMs` was 11,020 ms against 5,225 ms the run before, over the 6,420 allowed | OPEN · bot · S | Done: `BENCH_REPS` reached 2 of `big40`'s runs, not 3, and `against-last.mjs` now prints this run's own spread (3 identical `flaky` runs on 2026-12-16 gave 2,260, 2,300 and 8,060 ms of CPU). Left: read the first run of `bench.yml` after 2026-12-22 (due Tuesday 2026-12-29); about half of 11,020 is expected. Still over: find the cause by halving the commits between the two runs, and mend it. Where: `.github/workflows/bench.yml`, `bench/README.md`. Test: `node bench/bench.mjs big40`, before and after. Done when: the weekly job is green on `main`. |
| IM2 | With 20 downloads queued and 100 rows EDM took 24.5% of a core on the M1 Mac on 2026-12-25, against 16.3% at `f5c9d42d` (November); 0.10.8 takes 24.7%, so connectors are not the cause | OPEN · person · M | Done: where the time goes now is known, and three changes were tried or made (`docs/current.md`, 2026-12-27). At equal connections today's code still takes more for each MB than November's (same file, same day), so the higher default (32 connections, then 8) is not the whole cause. Left: the maintainer's word to run old builds, as each opens its old window on their screen; then which commit since November made the difference. Do: build `f5c9d42d` and today's code, measure both in turns, at the same number of connections, with nothing else running (on 2026-12-27 other programs ran, and one build gave 23% to 32%); if the difference is still there, halve the commits between them, and mend the one that made it. Where: `scripts/ui-bench.py`; the code that commit changed. Test: `python3 scripts/ui-bench.py --only busy --rows 100`, six runs of each build. Done when: at equal connections it takes no more for each MB than `f5c9d42d` within the spread of the runs, or `docs/current.md` says what the difference pays for. |
| IM3 | With 300 downloads added at once and 100 rows EDM takes 13.5% of a core on the M1 Mac, against 9.1% at `f5c9d42d` | OPEN · bot · after IM2 · S | Do: measure again once IM2 is closed, as the cause may be the same; if it is still higher, profile it and mend it. Where: as IM2, and `crates/edm-core/src/queue/`. Test: `python3 scripts/ui-bench.py --only many --rows 100`, before and after. Done when: it is 9.1% or less within the spread of the runs, or `docs/current.md` says what the rest pays for. |
| CN1 | The Grabber's reading of a site (following its links, and a page's offline copy) runs inside EDM, about 1,000 lines and more, though it is not downloading | OPEN · bot · split · M | Planned in steps on 2026-12-27. What stays in EDM: the Grabber's window and its fields, saved searches, `Search`, `Crawled`, `CrawlWatch`, `Check links`, and the queue it adds the files to (`crates/edm-gpui/src/dialogs/grabber.rs`, `crates/edm-shell/src/lists.rs`, `app/search.rs`). What a connector cannot answer today: `connector.resolve` answers only one link's files, not a site read page by page nor an offline copy. Left: the steps CN1b to CN1f below, each its own commit. Done when: EDM itself no longer reads pages for the Grabber, the Grabber's own tests pass unchanged, and the memory of a crawl is freed when it ends (both numbers in the commit). |
| CN1b | EDM's connector layer can ask a connector to resolve one link, but not to read a site or copy it for offline reading, and does not pass on how far a site read has come or stop one | OPEN · bot · M | Do: let `edm-core`'s connectors ask a staying connector for `connector.crawl` and `connector.copy`, pass the connector's `connector.pages` counts to a watcher, and send `connector.cancel` when a stop is asked for and still take the answer it gives with what it found. The connector's settings reach it as they do for a resolve. Where: `crates/edm-core/src/connectors/registry.rs` (`Connectors::crawl`, `Connectors::copy`), `process.rs` (`Process::ask_stoppable`, `Stopper`, cancel keeping the answer), `linked.rs` (`ask_linked_request`), `resolved.rs` (`READS_SITES`), and `crates/edm-test-support/src/bin/connector-stand-in.rs` (answers a crawl, a copy and a stop for the tests). Test: in `crates/edm-core/tests/connectors.rs`, a crawl and a copy answer through the stand-in, `connector.pages` moves the watcher, and a stop returns what was found with `stopped` true. Done when: those tests and `cargo xtask test --profile ci` pass. |
| CN1c | EDM's own program has two connectors (`edm.video`, `edm.torrent`); the third, which reads a site, does not exist | OPEN · bot · M | Do: add `crates/edm-connector-crawl` with the reading from `crates/edm-shell/src/lists/crawl.rs` and `lists/offline*` (the fetching, the rewrite and the writing), its id `edm.crawl`, started as `--connector edm.crawl` and off until it is used; linked for Android as `edm.video` is; it stays while a crawl or copy runs and ends 60 s after its last one, as the other two do. The Grabber's window, `Search`, `Crawled`, `CrawlWatch`, saved searches and the queue stay in EDM. Where: new `crates/edm-connector-crawl/` (its `program.rs` and `linked`), `crates/edm-desktop-base/src/run/modes.rs` (`Mode::run`, `link_the_reader`), `Cargo.toml`, and the moved modules with their tests. Test: the crawl and offline tests moved with the code pass unchanged. Done when: `cargo xtask test --profile ci` passes and the connector says its id and answers a crawl against the test's local site. |
| CN1d | `edm-shell` still reads pages itself for the Grabber | OPEN · bot · M | Do: make `edm_shell::lists::{crawl, crawl_with, crawl_watched, crawl_until, crawl_ftp, within_sizes, offline::save_pages, offline::save_pages_watched}` keep their names and answers but ask `edm.crawl` through `edm-core`'s connectors; `crawl_watched_later` in `app/search.rs` asks it in the background; Stop sends `connector.cancel` and the counts come from `connector.pages`. No HTTP client for a page stays in `edm-shell`. Where: `crates/edm-shell/src/lists/crawl.rs`, `lists/offline*`, `lists.rs`, `app/search.rs`, `crates/edm-core/src/connectors/`. Test: `crates/edm-shell/tests/crawl.rs`, `lists/more_tests.rs` and `lists/offline/tests.rs` pass unchanged through the shell's own functions. Done when: `cargo xtask test --profile ci` passes and `edm-shell` holds no page fetching. |
| CN1e | The memory of a crawl stays in EDM's program after the crawl ends | OPEN · bot · S | Do: measure EDM's resident memory and footprint before, during and after a crawl and an offline copy, once the connector has ended; the crawl's memory is then the connector's alone and is freed when it ends. Where: `scripts/memory-check.py`, `crates/edm-core/src/connectors/process.rs`, `crates/edm-connector-crawl/src/program.rs`. Test: `python3 scripts/memory-check.py`, a test that the connector ends 60 s after its last crawl, and the measurement on a 100-page local site before and after. Done when: both numbers are in the commit and EDM's memory after the crawl is back to its value before. |
| CN1f | The docs still say EDM's own program has two connectors | OPEN · bot · S | Do: write the dated line in `docs/current.md`, make `docs/how-it-works.md`'s "The built-in two" three (with why the Grabber's reading is a connector), name `edm.crawl` in `docs/connectors.md`'s built-in list, then delete row CN1 when the last step is done. Where: `docs/current.md`, `docs/how-it-works.md`, `docs/connectors.md`. Test: `python3 scripts/gaps-check.py` and the docs checks of `cargo xtask test --profile ci`. Done when: the docs name `edm.crawl` and say it starts only when the Grabber reads or copies. |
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
| Processor | Less at rest and while downloading | Busy 24.5% of a core, 300 added at once 13.5% (rows IM2, IM3) | `scripts/ui-bench.py --only idle,busy,many` | 2026-12-25 |
| Memory | Less at rest and while downloading | "Limits" below | `scripts/ui-bench.py --only idle`; `scripts/memory-check.py` | 2026-12-27 |
| Program size | Fewer bytes | "Limits" below | `scripts/binary-size.py`; `cargo bloat --release -p edm-gpui --crates` | 2026-12-25 |
| Libraries | No crate that is not needed, and no old one; none added ("Libraries" below the tables says which may go) | 543 (2026-12-26) | `cargo tree -p edm-gpui -e normal --prefix none \| sed 's/ (.*//' \| sort -u \| wc -l`; `cargo tree -d` for those there in two versions | never |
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
| BitTorrent (`edm.torrent`) | Less memory and processor for one torrent; it ends when idle | At rest 11.7 MB resident, 3.1 MB footprint, 4 threads (10 until 2026-12-27), 9 ms to its first answer (M1 Mac, 2026-12-26); 2 GB from one peer on the same computer: 4.5 s, 5.7 s of processor time, 13 MB resident at its end (2026-12-27) | The same of `--connector edm.torrent` with one torrent of `scripts/fixtures` or a Blender movie | 2026-12-27 |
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

Six small charts in `README.md`, "Better every round", one for each number, since their units
differ. Lower is better in all six. Every round adds one bar to each, also where nothing changed,
and a number that got worse is shown as it is. The numbers are only there, not here as well.

| Part | Number | From |
|---|---|---|
| Processor | % of a core, 20 downloads queued, 100 rows | `ui-bench.py --only busy` |
| Memory | MB of footprint at rest, 100 rows | `ui-bench.py --only idle` |
| Space | MB (millions of bytes) of EDM's program (macOS arm64) | `binary-size.py` |
| Libraries | Crates in the program, EDM's own among them; flat is right once only needed ones are left | "Libraries" in the first table |
| UI/UX | Seconds to the first frame, 100 rows | `ui-bench.py --only start` |
| UI/UX | Clicks: the column "After that" of "Clicks" added up | "Clicks" below |

- **Every measured bar** is the median of three runs of the release build on the same M1 Mac.
  Another computer's number is never put in the same chart.
- **To add a round**: in each chart add its day to `x-axis` and its number to `bar`. The scale
  starts at 0, so that a small change does not look large.
- **In the table under the charts** each round has a row: its day, its commit, and what a user gains
  from it. UI/UX work that no number shows, such as a clearer sentence, is told there.
- **More than 12 bars**: the oldest ones go, but the first stays.

### Limits

The maintainer, 2026-12-22: EDM made "faster lighter and easy to use is our first priority", and
"easy to maintain as well". **A change that breaks a limit is not committed**, even if its tests
pass.

| | Limit | Last measured | How |
|---|---|---|---|
| Opening EDM, 100 rows | No slower than last measured | 0.33 s on an M1 Mac (0.33 to 0.37), 0.35 s with the file cache emptied (0.35 to 0.58); 0.67 s on the Windows laptop, from the older baseline | `ui-bench.py --only start` |
| Click in the browser to the first request | No slower than last measured | On the Mac 74 ms cold (slowest 90), 54 ms warm (slowest 61), medians of 7 | `launch-latency.py` |
| At rest | No connector running; memory no higher | 50 MB on the Mac with 100 rows, 68 MB with 10,000 (footprint, 2026-12-27); 64 MB on Windows (resident), from the older baseline; 0.03% of a core on the Mac with 100 rows, 0.1% with 10,000 | `memory-check.py`, `ui-bench.py --only idle` |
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
