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
| G3 | The toolbar's More menu is now held for the control port on Windows and Linux (it was on macOS only); the port's side passes (`cargo test --workspace`, the Linux GUI check 99 of 99), a person's click is unseen on Windows | OPEN · person · S | Left: the More menu clicked by hand on Windows, to see the system's menu still opens for a person (macOS desktop QA 2026-12-21: B45/B55/B77/B93 all pass; Linux 2026-12-22, X11 in Docker: a real pointer's click opens it and its Start queue downloads, Wayland not tried). Done when it does. |
| G4 | EDM draws with GPUI 0.3.12; the newest is 0.3.16, and EDM's patches do not fit it, so the weekly Next GPUI job is red (it commits nothing and blocks no release) | OPEN · person · L | Left: gpui-component 0.10.0 to 0.13.0 with it (each version pins one gpui-pre); drop the Linux `x11-drop-pt` hunk (upstream has the same fix) and refit `x11/window.rs`; redo 11 refused Windows hunks (6 in `direct_write.rs`, 3 in `events.rs`, 2 in `window.rs`) and `gpui_windows.rs`: upstream took out its DirectX files (`directx_*.rs`, `shaders.hlsl`) for `graphics.rs`, so the whole window needs a look on Windows |
| G6 | 0.10.7 and extension 3.7.0 are out (2026-12-23), but not everywhere people get EDM | OPEN · person · S | Left: Edge Add-ons has not been sent 3.7.0 (the maintainer cancelled the `edge` job; rerun it, or Actions › "Edge Add-ons, upload and submit"); the package managers (`docs/RELEASING.md`, "Package managers"); the next weekly benchmark, where big40's `cpuMs` should be about half of the 11 s of 2026-12-22; the Windows "Every row" report's B42 and B49. |
| G7 | The button that opens and closes the side panel (Categories) moves from the title bar, beside the traffic lights, to the side panel's foot, under Options, on macOS, Linux and Windows (the maintainer, 2026-12-24) | PARTIAL · person · S | Done: [x] contract row B105 changed; [x] the button moved, one code for the three systems (`collapse_button`, `expand_button`); [x] its test (`the_side_panel_is_opened_and_closed_from_under_options`); [x] goldens, macOS and Android; [x] README screenshots; [x] "Collapse sidebar" beside its picture, in every language; [x] the same in Options' list of pages (`the_list_of_pages_is_shut_to_a_rail_and_opened`); [x] seen on macOS. Left: [ ] seen on Linux; [ ] seen on Windows: click Collapse sidebar under Options, the panel shuts to its rail, click again, it opens, and the title bar has no such button; the same in Options. Done when both are ticked. |
| G9 | PR #398 (connectors) is not ready to merge, though no longer marked a draft: 68 boxes ticked, 8 open (2026-12-25). On `5c66fd1b`: 3,260 of 3,260 tests on the Mac, clippy and fmt clean; CI failed on two: the Arch package (mended in `dae12167`, not yet run by CI) and CodeQL (15 new alerts, 2 critical). `scripts/human-qa.py` on `ef84574a`, the debug program of `5c66fd1b`, on the Mac: 178 checks passed, none failed, 97 of 97 rows | OPEN · person · M | Left, in this order: [ ] CI green (a push cancels a run in progress): the Arch package seen passing, and each CodeQL alert read, then mended or dismissed with its reason; [ ] CN8e: `./scripts/verify.sh --qa`; [ ] CN8d: every line of the table in "First" measured on a release build, nothing else running (the program is 23,161,664 bytes, under the 24,043,776 limit); [ ] CN9a: the Mac's whole baseline saved (over an hour), and Windows' numbers; [ ] seen and tried by hand on Windows and on Linux, which needs those machines. Tick each in #398 as it passes. |

## Next release: connectors

Not for this release. The maintainer, 2026-12-22: "make it a plan for next release work, not for
this release". It stands here at the maintainer's word, though it is no defect found by running.

**The maintainer said yes on 2026-12-23**, with 0.10.7 out (`desktop-v0.10.7`). Its steps
are taken in one pull request (398). The answers:

- **Begin**: the whole plan, CN9 first, then CN2 to CN8.
- **`Cargo.lock`** may change for EDM's own new crates only. Nothing from outside, so no zip
  reader: a connector is added from a folder.
- **A person's own connector** is allowed beside the rule "no helper program", run with the Python
  or Node they already have. It starts off, and switching it on warns first.

All of it is one pull request (the maintainer, 2026-12-23: "do all in one PR"), one step one commit: CN9 (first) speed and size, CN2 the pure crate, CN3 running and setting
up, CN4 `resolve`, CN5 the video connector, CN6 `engine`, CN7 the torrent connector, CN8 the
browser, sizes and papers. **To go back** at any point before CN5g or CN7d, revert the step: nothing
a person has on disk depends on it. After them, `queue.json` still opens in the older EDM.

### First: faster, lighter, easier to use

The maintainer, 2026-12-22: EDM made "faster lighter and easy to use is our first priority", and
"easy to maintain as well". This section wins over the rest of the plan: **a step that breaks a
limit below is not committed**, even if its own tests pass.

| | Limit | Last measured | How |
|---|---|---|---|
| Opening EDM, 100 rows | No slower than CN9a's number | 0.42 s on an M1 Mac (0.39 to 0.48), 0.54 s with the file cache emptied (0.40 to 0.55); 0.36 s (0.31 to 0.42) and 0.37 s (0.35 to 0.44) after CN9c, where the build before it gave 0.46 s and 0.48 s the same hour, medians of 12, 2026-12-24; 0.67 s on the Windows laptop, from the older baseline | `ui-bench.py --only start` |
| Click in the browser to the first request | No slower than CN9a's | On the Mac 87 ms cold (84 to 87), 51 ms warm (49 to 52) | `launch-latency.py` |
| At rest | No connector running; memory no higher | 53 MB on the Mac (footprint, 43 to 54); 64 MB on Windows (resident), from the older baseline; 0.03% of a core on the Mac with 100 rows and with 10,000 (medians of 3), where 10,000 took 0.12% before CN9e, 2026-12-24 | `memory-check.py`, `ui-bench.py --only idle` |
| EDM's program | No larger than CN9a's | 24,043,776 bytes (macOS arm64) | `binary-size.py` |
| A video page read | At most 200 ms longer | On the Mac 2.3 s at first (2.3 to 2.5) and 1.0 s again, by the connector's program; 2.3 s (2.3 to 2.4) and 0.95 s (0.9 to 1.0) before it. Medians of eight runs, 2026-12-24 | `examples/youtube_read.rs`, before and after |
| A person's own connector, from nothing to a first answer | New connector…, edit, Try it: no terminal, no restart | – | CN3l |
| Video and torrents | Work with nothing to install, choose or allow | As today | `human-qa.py` |

The Mac's numbers are medians of three runs of the release build of commit `5bc581af`, taken on
2026-12-23. The baselines in `scripts/ui-bench-baselines/` are still of `f5c9d42d`: CN9a saves
them again. A difference within the spread of the runs is no difference.

**Where the time to open goes** (CN9c, M1 Mac, 100 rows, 2026-12-24, medians of 15). What is left
over 30 ms is macOS's or the frame's own: the keyboard's layout (52 ms) and AppKit's application
(43 ms), both asked by GPUI on the window's thread as it is made, the layout for the keys EDM binds
before its first frame; the window (47 ms); the first draw (35 ms). Taken out: the system's store
asked for a proxy password with no user name (34 ms), every installed font listed (59 ms), and the
Mac's region asked of three programs during the first draw (37 ms).

**Clicks for the everyday things** (CN9d, counted from the code and the guide on 2026-12-24, on a
computer, a fresh install, EDM's window open). A step in the browser's own store is counted apart.

| Thing | First time | After that | Questions | Proposal |
|---|---|---|---|---|
| A link pasted | 2: Add URL (the copied link is in it), Download | 2 | 0 | **P1: yes, done** (the maintainer, 2026-12-24). Ctrl+V or ⌘V on the list with one link copied starts it at once: 1 step. Several links open "Links on the clipboard" as before |
| A link clicked in the browser | 1 in EDM (the browser's button in the bar over the list), the store's own two, then the link | 1 | 0 | None: what is left is the browser's |
| A video | 2: Add URL, Download (the setting's quality); on its page 1, or 2 with a quality chosen | the same | 0 | None |
| A torrent | 2 for a magnet link copied. 4 before a click on one comes to EDM: Options, Connectors, Configure, "Use EDM for magnet links" | 1 | 0; Windows asks once about its firewall | **P2: no** (left to the bot, 2026-12-24). It was: after the first magnet link added by hand, the bar over the list offers "Open magnet links with EDM", once. It is one more question for a thing set once, and P1 already starts a copied magnet link in 1 step |
| Pausing all | 2: More, Stop all | 2 | 0 | **P3: no** (left to the bot, 2026-12-24). It was: Stop all stands in the toolbar while two or more downloads run. A button that comes and goes moves the ones beside it, to save one click |
| Finding a finished file | 1: Open or Open folder in "Download complete" | 1: Open on its row; its folder 2, on the row's menu | 0 | None |

**Easy to maintain** means, in each step:

- One way to do a thing. CN5g and CN7d take the old way out in the same step that turns the new
  one on; no switch keeps both.
- No new program to package, sign or update: the built-in connectors are EDM's own program,
  started with `--connector` ("Decided").
- No trait, setting or message until a step needs it. A step that can be done by taking code away
  is done so.
- Say in the commit how many lines the step added and removed, tests apart.
- **Stop is a good answer.** CN2 to CN5 stand without CN6 and CN7. If CN5 breaks a limit and
  cannot be mended, leave the reader where CN5d put it (a crate of its own) and tell the maintainer.

### What is wanted

1. The core keeps what every download needs: HTTP, HTTPS and FTP in ranges, resume, queues, the
   scheduler, limits, checks, the window.
2. Torrents and reading video sites move out of it into two **connectors**: processes of
   their own that EDM starts and talks to.
3. Both come with EDM and are on, so **a person sees no change** and there is
   nothing to install. Each can be switched off.
4. Anybody can write a connector for themselves, apart from EDM and from the others, in any
   language, and set it up in Options › Connectors (a TorBox key, say).
5. `queue.json`, the command line, the messages in `edm-protocol` and `docs/behaviour-contract.md`
   keep working: additions only, each optional.

### Decided (do not decide again in a step)

| About | Decision | Why |
|---|---|---|
| Form | A child process, its standard error kept in a log. Two forms: **short** (the default: started for one link, reads one line, prints one answer, ends) and **staying** (`"stays": true`: JSON-RPC 2.0, one message a line; the shipped two) | A crash stops the connector, not EDM; any language. A person's needs no loop, no ids and no `hello` |
| The built-in two | EDM's own program started again, as `--connector edm.video` or `--connector edm.torrent`, as `--warm-reading` is today. Never a second file. Ended after 60 s with nothing to do | The download does not grow by a second TLS, HTTP and tokio; nothing new to package, sign, update or let through a firewall |
| `crates/edm-connector` | Pure: no files, sockets, clock, tokio or `unsafe`. `serde`, `serde_json` only | Provable, and the connectors' own programs share it |
| The supervisor | `crates/edm-core/src/connectors.rs` and `connectors/`; `edm_core::connectors` re-exports `edm_connector`, so the shell and the window name only the core | The core starts downloads; fewer crates in `layers.rs` |
| Video | The connector *reads a page*. HLS, DASH, joining (`mkvmux`, `mp4mux`, `tsmux`), `videopage/fetch*` and `youtube/framed`'s fetching **stay in the core** | They serve any site's streams the extension catches. A framed format has no address of its own, so it cannot be handed over as an HTTP link |
| Which addresses are a video page | Pure functions kept in the core, asked only while `edm.video` is on | The window asks on every key typed; a process cannot be asked that often |
| Torrents | The line is drawn at `edm_torrent::Session`. Staging, naming, placing, tiers, sharing goals and the queue stay in the core | `crates/edm-core/src/torrent.rs` then changes little, and Android's publishing still works |
| A connector fails on a link | The row fails with its words. EDM does **not** try the next connector by itself | A private link must not be sent to a second service unasked |
| A connector is off or gone | The row is Paused, with one more optional field saying which. No new `State` | An older EDM must still read `queue.json` |
| A person's own connector | Starts **off**. Switching it on asks first: "This program runs with your rights" | It is **not** sandboxed: `sandbox.rs` holds one thread, on Linux only. The path checks stop a bad manifest, not a bad program |
| Cookies and sign-ins | Never sent, unless the manifest has `"wants": ["cookies"]` and the person allowed it | They are a person's accounts |
| Secrets | In `edm_core::secretstore`, sent only on standard input. Never in arguments, the environment, `connectors.json` or a log | Other programs can read those |
| Android | The two connectors are linked in as libraries behind the same traits; a person's own are not offered | [Android 10 and later](https://developer.android.com/about/versions/10/behavior-changes-10) refuse `execve()` on a file in the app's own writable folder, for an app that targets API 29 or later (EDM targets 35) |
| Protocol to the browser | Stays version 2. What is new is an optional field | Old extensions stay |

**Costs to know before starting.** Connectors make the core *simpler*; they do not make EDM's
download *smaller*. Measured on 2026-12-22 (`cargo bloat --release`, macOS arm64, 15.2 MB of code in
all): torrents are 1.3 MB of it, the YouTube reader 0.3 MB. As programs of their own each would
bring its own tokio, TLS and HTTP (1.5 MB in today's program, the standard library apart) and the
download would grow; as EDM's own program started again they add only the messages. What is gained:
a crash or a leak in them no longer reaches EDM, their memory goes back when they end, and a
changed site touches one crate. Making EDM itself smaller and faster is CN9, which comes first. A
new crate changes `Cargo.lock`, which `AGENTS.md` says to ask about first: allowed on 2026-12-23 for
EDM's own crates.

### What moves out, and what stays

**The rule.** A part moves if it brings a library from outside that nothing else uses, or if it
breaks when somebody else's site changes. Small code of EDM's own that serves any link stays:
moved, it would add messages and a process to keep, and gain nothing.

Code sizes are from the same measurement, by the names in the functions, so they are near and not exact.

| Part | Code | Verdict |
|---|---|---|
| Torrents: `librqbit*`, `edm-torrent`, part of `edm-core/src/torrent*` | 1.3 MB | **Moves** (CN6, CN7): the largest outside library a download does not need |
| YouTube reader: `edm-core/src/youtube*` less `framed/` | 0.3 MB with `framed/` | **Moves** (CN5): it breaks when the site changes |
| Other sites' pages: `edm-connector-video/src/pagemedia*` | 0.03 MB | **Moved** into `edm.video`: the same work, in a process already there |
| JavaScript: `edm-js` | 0.29 MB | Stays while proxy scripts (`edm-net/src/pac.rs`) need it. `edm.video` has it too |
| HLS, DASH, joining: `stream`, `dash`, `edm-media` | 0.4 MB | Stays: any site's streams, caught by the extension |
| FTP: `edm-core/src/ftp*` | 0.17 MB | Stays: a download manager's own work |
| Grabber: `edm-shell/src/lists/{crawl,offline}*`, its window | 0.08 MB | Stays (contract B60, B61): no outside library, and it works on any site |
| Metalink, WebDAV, the port of B92 (`clicknload`) | 0.02 MB | Stays: too small to gain anything, and a connector cannot send EDM links unasked |
| Queue, schedule, categories, checksums, sign-ins, proxies, limits | – | Stays: this is the core |
| A service or site EDM does not know | – | Never in the core: a person's connector |

**After it** the core is: take a link, ask a connector if one claims it, fetch over HTTP(S) or FTP,
join streams, check, name, place, queue. A new site or service is then never a reason to change it.

### Where the code is joined today

Checked in the tree on 2026-12-22. Line numbers move: search for the name.

**Torrents.** `librqbit` is named by `crates/edm-torrent` alone (`cargo xtask layers` refuses it
elsewhere), and `edm-torrent` by `edm-core` and `crates/edm-connector-torrent`.

| Where | What |
|---|---|
| `edm-torrent/src/lib.rs` | `Session::{start, add, download_bps, set_download_bps, ask_for, forget, pause, resume, reannounce, listen_addr}`, `Torrent::{id, name, info_hash, output_folder, files, stats}`, `Setup`, `Source`, `Stats`, `State`, `FileInfo`, `metainfo` |
| `edm-core/src/torrent.rs`, `torrent/{run,follow,trackers}.rs` | The only callers of those: `download_torrent`, the sharing after it, `source_of`, `tell_magnet`, `check_files`, `transfer`, `add_following`, `tcp_trackers_of`, `with_trackers` |
| `edm-core/src/download/fetch.rs` | `fetch_reporting` sends a torrent to `download_torrent` |
| `edm-core/src/download/types.rs` | `Update::Swarm`, `Update::Files` |
| `edm-core/src/queue.rs`, `queue/{actions,edit,query,runner,forget,waits}.rs`, `queue/runner/finish.rs` | `Entry::torrent_files`, the swarm, sharing, choosing files |
| `edm-shell/src/firewall.rs` | `may_ask` looks for a Windows firewall rule naming **EDM's own program**, which the listener still is: nothing to change |
| `edm-gpui/src/options/pages/torrents.rs` | Its settings (contract row B91) |

**Video.** The seam is there already: `crates/edm-core/src/videopage/provider.rs`.

| Where | What |
|---|---|
| `videopage/provider.rs` | `trait Provider { matches, is_list, is_live_playlist, list_beside, read, playlist }`, `static PROVIDERS: [&dyn Provider; 1]`. `read` answers with **JSON text**: that text is what crosses to the process |
| `videopage/fetch.rs` | `download_page` parses that text and fetches |
| `videopage/{choices,page_data}.rs` | Go round the seam: call `youtube::read`, `youtube::watch_page_of`, `youtube::video_id` themselves |
| `edm-core/src/pagemedia.rs` | `download_from` (called in `download/fetch.rs`) and `card_at` (called in `videopage/choices.rs`): any other site's page, asked of `edm.video` |
| `videopage/fetch/{streams,live}.rs` | `youtube::framed::{fetch, record_live}` |
| `engine_config.rs`; `edm-shell/src/host/served.rs`; `edm-shell/src/app/update.rs`, `edm-gpui/src/dialogs/about.rs` | `youtube::set_served`; `take_unsolved_player`, which the core keeps and hands to `edm.video` |
| `edm-desktop-base/src/view/file_info.rs` | Names `edm_core::youtube::{Playlist, PlaylistEntry}` |

**The window and the browser**, which name either. They stay; most need no change, since they read
the core's own types.

| Where | What |
|---|---|
| `edm-desktop-base/src/` | `platform/{awake,phone}.rs`, `run/headless.rs`, `view/{add_url,file_info,rows}.rs` |
| `edm-gpui/src/` | `dialogs/{details,properties,about}.rs`, `dialogs/details/opening.rs`, `window/list/removal.rs`, `window/narrow/cards.rs`, `window/table/action.rs`, `platform/drops.rs`, `options/pages/{torrents,browser}.rs` |
| `edm-shell/src/` | `app/{backend,commands,links,lookups,places,session,update}.rs`, `host.rs`, `host/{formats,served}.rs`, `settings/engine.rs`, `shell/args.rs`, `register/handlers.rs` (the system's magnet handler) |
| `edm-catcher/src/` | Magnets: `decide/{media_panel,menu,scripts}.rs`, `web/page.rs`, `web/page/clicks.rs`. YouTube: `content/handoff.rs`, `content/handoff/player.rs`, `decide/streams.rs`, `decide/streams/ranges.rs` |
| `edm-protocol/src/` | `catching.rs` (`torrent` among the extensions), `rules.rs` (`YoutubeRules`) |

**What `cargo xtask layers` asks of a new crate** (`tooling/xtask/src/layers.rs`, `manifest_rules`):
an arm naming the crate, what it may depend on, no window, no sockets. Without one: "is not a
crate the layering knows". Also: versions stand in the root `Cargo.toml` alone, a file has at most 800 lines and
a function 150, every `EDM_` switch is in `edm_core::env`'s table, folder reads are in
`edm-core/src/folders.rs`, modules are `foo.rs` beside `foo/`.

### A connector anyone can write

The measure: **two small files, made by a button, tried by a button, with no restart of EDM.**

`manifest.json`; only `name`, `entrypoint` and one matcher must be there:

```json
{ "name": "My site", "entrypoint": "connector.py", "matchers": { "domains": ["example.com"] } }
```

`connector.py` (run on 2026-12-22 with the system's Python 3.9 and one line of input):

```python
import json, sys
ask = json.loads(sys.stdin.readline())
number = ask["url"].rstrip("/").rsplit("/", 1)[1]
print(json.dumps({"targets": [{"url": f"https://files.example.com/{number}.zip"}]}))
```

**The short form.** EDM writes one line, `{"url", "settings", "quality", "cookies"}` (the last two
only where there are any), and closes the input. The connector prints lines of JSON:

| A line | Means |
|---|---|
| `{"said": "Waiting for the site"}` | Words for the row; as many as it likes |
| `{"targets": […]}` or `{"choices": […]}` | The answer, as under "Messages". What comes after it is not read |
| `{"error": "Sign in first"}` | It failed; the words are shown on the row |

Ending without an answer is a failure: "My site stopped without an answer. Show log".

**What EDM does so the writer need not:**

- Fills in what the manifest leaves out: `manifest` 1, `id` the folder's name, `version` "1",
  `modes` `["resolve"]`, `max_inflight` 1, `priority` 50, the rest empty.
- Starts `.py` with Python 3 (`py -3` on Windows, `python3` elsewhere) and `.js` with `node`; any
  other file is started itself. A Mac app is given a short `PATH`, so `/opt/homebrew/bin` and
  `/usr/local/bin` are looked in too. Not found: "My site needs Python 3, which is not on this
  computer". EDM ships neither.
- Reads the manifest again when Options › Connectors opens and on Try it. A changed program is
  used at the next link, as the short form is started for each.
- **New connector…** asks for a name and a site, makes `connectors/my.<name>/` with the two files
  above, and opens the folder. **Try it** asks for a link, runs the connector and shows what it
  answered, or the fault in words with the log. It downloads nothing.

**What keeps one apart from the rest:**

- It gets only links its own manifest matches, only its own settings, and cookies only if allowed.
- Its own process, log and data folder (`connector-data/<id>/`, which is also where it is started).
  EDM's own `EDM_…` variables are taken out of its environment (the built-in two keep them).
- Its saved secrets are replaced by `•••` in its log.
- A crash, a hang or rubbish fails that link alone. It is ended by the times under "Messages".
- EDM fetches the file, not the connector: name, folder, resuming, checks and limits are EDM's.
- It is still a program with the person's rights ("Decided"): apart, but **not** sandboxed.

### Folders and the manifest

- The built-in two have no folder: their manifests are in the program (`include_str!`).
- A person's own: `connectors/<id>/` in EDM's home, as `edm_shell::settings::home()` gives it
  (macOS `~/Library/Application Support/edm-engine`, Linux `~/.local/share/edm-engine`, Windows
  `%LOCALAPPDATA%\edm-engine`, `edm-data` beside a portable EDM, `EDM_HOME` where set).
- The folder's name is the ID. An ID that begins `edm.` is the built-in ones' alone.
- What a person chose is `connectors.json` in the home: `{"format":1,"order":["edm.torrent"],
  "connectors":{"community.torbox":{"enabled":true,"cookies":false,"settings":{"wait":true}}}}`.

Every field, for a connector with a setting (what may be left out is under "What EDM does"):

```json
{
  "manifest": 1,
  "id": "community.torbox",
  "name": "TorBox",
  "version": "1.0.0",
  "description": "Magnets through your TorBox account",
  "author": "You",
  "entrypoint": "torbox.py",
  "modes": ["resolve"],
  "max_inflight": 1,
  "matchers": { "schemes": ["magnet"], "extensions": [], "domains": [], "priority": 50 },
  "wants": [],
  "settings_schema": [
    { "key": "api_key", "type": "secret", "label": "API key", "description": "From TorBox › Settings" }
  ]
}
```

`settings_schema` types: `bool`, `string`, `secret`, `int` (`min`, `max`), `select` (`options`:
`[{"value","label"}]`); each has `key`, `label`, and may have `description` and `default` (a secret
may not). A link matches if its scheme, its path's extension or its host (`example.com` matches
`www.example.com`, not `badexample.com`) is listed. The shipped two have priority 100. **A
person's order in Options comes before `priority`.** Where the
program is a different file on Windows, `entrypoint` may be an object,
`{"windows": "tool.exe", "other": "tool"}`.

### Messages

This is the **staying** form. The short form carries the same `params` and `result` of
`connector.resolve` without the envelope, and only that request.

One line, UTF-8, at most 8 MiB, ended by `\n`. EDM asks with an `id`; the connector answers with it.

| EDM sends | Its `params` | The answer's `result` |
|---|---|---|
| `connector.hello` | `protocol: 1`, `edm` (version), `locale`, `data_dir`, `network` | `protocol: 1`, `id` |
| `connector.resolve` | `url`, `settings`, `quality`, `cookies` (if allowed), `page` (to `edm.video` alone) | one of `targets`, `choices`; from `edm.video` alone also `reading`, `card` |
| `connector.cancel` (no `id`) | `id` of the request | none |
| `engine.start` | `row`, `source` (`url` or `file`), `dir`, `only`, `trackers`, `limits`, `setup` | `name`, `info_hash`, `magnet`, `files` |
| `engine.select_files` | `row`, `only` | `{}` |
| `engine.set_limits` | `row`, `download_bps`, `upload_bps` | `{}` |
| `engine.pause`, `engine.resume`, `engine.reannounce` | `row` | `done` (bool) |
| `engine.remove` | `row`, `delete_files` | `{}` |

| The connector sends (no `id`) | `params` |
|---|---|
| `connector.progress` | `said`: words for the row while a request runs; `id` of that request, which may be left out where only one runs |
| `engine.status` | `row`, `state`, `error`, `progress_bytes`, `uploaded_bytes`, `total_bytes`, `finished`, `peers_connected`, `peers_seen`, `seeders_connected`: at least once a second while a row runs |

- `targets`: `[{"url","filename","headers","audio_track_url","size"}]`. One is fetched for the row;
  more become rows of their own, as a playlist's do. `url` must be `http`, `https` or `ftp`:
  **anything else is refused**, `file:` above all. `filename` goes through `probe::sanitize`.
- `choices`: `[{"id","label"}]`, shown in Add URL; the chosen `id` comes back as `quality`.
- `reading`: the text `Provider::read` gives today. From `edm.video` alone.
- `error.code`: `-32000` failed, `-32001` not my link, `-32002` try again later, `-32003` needs
  setting up. `error.message` is shown on the row, cut at 300 characters.
- `network` in `hello`: `only_through`, `proxy`, `identify_as_dm`. The shipped connectors **must**
  obey it, or a VPN-only person's traffic leaves by another way. Another's cannot be made to: its
  page in Options says so while Only through or a proxy is set.
- Times: `hello` 5 s; a `resolve` fails after 120 s with no line at all; 5 s after
  `connector.cancel` the process is ended. The end of standard input means "stop now": that is how a connector ends when
  EDM is killed.
- An ended process is started again when next needed; three ends within 60 s and it is
  `Broken` until a person presses Try again.

### The pure code, already proved

These five files were written and run with Kani 0.68.0 on 2026-12-22, outside the repository: all
seven proofs pass, each in under 10 s, every `cover!` reached, and each fails when a bug is planted
(the bug is named under each). **Copy them as they are** into `crates/edm-connector/src/`, with the
license header every file has. `proof_for_contract` on the three that take a slice ran past 60 s,
so those are bounded proofs (up to 4 connectors, up to 8 bytes); leave them so.

`router.rs`. Bug planted: `>` made `>=` in `pick` (a tie goes to the later ID).

```rust
/// One connector as routing sees it. The caller lists them sorted by ID, so a lower place is an
/// earlier ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub struct Candidate {
    pub matches: bool,
    pub enabled: bool,
    pub priority: i32,
}

/// The place of the connector a link goes to: of those enabled that match, the highest priority,
/// then the earliest ID.
pub fn pick(all: &[Candidate]) -> Option<usize> {
    let mut best: Option<(usize, i32)> = None;
    for (at, c) in all.iter().enumerate() {
        if c.matches && c.enabled && best.is_none_or(|(_, top)| c.priority > top) {
            best = Some((at, c.priority));
        }
    }
    best.map(|(at, _)| at)
}

#[cfg(kani)]
fn is_right_pick(all: &[Candidate], got: Option<usize>) -> bool {
    let mut at = 0;
    while at < all.len() {
        let c = all[at];
        if c.matches && c.enabled {
            let Some(won) = got else { return false };
            if won >= all.len() || c.priority > all[won].priority {
                return false;
            }
            if c.priority == all[won].priority && at < won {
                return false;
            }
        }
        at += 1;
    }
    got.is_none_or(|won| won < all.len() && all[won].matches && all[won].enabled)
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(6)]
    fn verify_pick() {
        let all: [Candidate; 4] = kani::any();
        let some = kani::slice::any_slice_of_array(&all);
        let got = pick(some);
        assert!(is_right_pick(some, got));
        kani::cover!(got.is_none() && some.len() == 4, "none of four");
        kani::cover!(got == Some(3), "the last wins");
        kani::cover!(
            some.len() > 1
                && got == Some(0)
                && some[1].enabled
                && some[1].matches
                && some[0].priority == some[1].priority,
            "a tie goes to the earlier ID"
        );
    }
}
```

`manifest.rs`. Bugs planted: `\` allowed in `is_inside`; `..` allowed in `is_id`.

```rust
/// Whether `path` names a file inside the connector's own folder on every system: relative, `/`
/// between its parts, no part empty, `.` or `..`, and no `\`, `:` or NUL.
pub fn is_inside(path: &[u8]) -> bool {
    let (mut len, mut dots) = (0usize, 0usize);
    for &b in path {
        match b {
            0 | b'\\' | b':' => return false,
            b'/' => {
                if len == 0 || (len == dots && len <= 2) {
                    return false;
                }
                (len, dots) = (0, 0);
            }
            _ => {
                len += 1;
                dots += usize::from(b == b'.');
            }
        }
    }
    !(len == 0 || (len == dots && len <= 2))
}

/// The same said another way: by looking at each place alone.
#[cfg(kani)]
fn stays_inside(path: &[u8]) -> bool {
    let edge = |at: usize| at >= path.len() || path[at] == b'/';
    if path.is_empty() || path[0] == b'/' {
        return false;
    }
    let mut at = 0;
    while at < path.len() {
        let begins = at == 0 || path[at - 1] == b'/';
        if matches!(path[at], 0 | b'\\' | b':') {
            return false;
        }
        if begins && edge(at) {
            return false;
        }
        if begins && path[at] == b'.' && (edge(at + 1) || (path[at + 1] == b'.' && edge(at + 2))) {
            return false;
        }
        at += 1;
    }
    path[path.len() - 1] != b'/'
}

/// Whether `id` can be a connector's ID, which is also its folder's name: 3 to 64 of `a-z`,
/// `0-9`, `-` and `.`, with a `.` inside and every part beginning and ending in a letter or digit.
pub fn is_id(id: &[u8]) -> bool {
    if id.len() < 3 || id.len() > 64 {
        return false;
    }
    let (mut before, mut dotted) = (b'.', false);
    for &b in id {
        match b {
            b'a'..=b'z' | b'0'..=b'9' => {}
            b'-' if before != b'.' => {}
            b'.' if before != b'.' && before != b'-' => dotted = true,
            _ => return false,
        }
        before = b;
    }
    dotted && before != b'.' && before != b'-'
}

/// Every `.` has a letter or digit at each side.
#[cfg(kani)]
fn dots_are_between(id: &[u8]) -> bool {
    let plain = |at: usize| at < id.len() && id[at].is_ascii_alphanumeric();
    let mut at = 0;
    while at < id.len() {
        if id[at] == b'.' && (at == 0 || !plain(at - 1) || !plain(at + 1)) {
            return false;
        }
        at += 1;
    }
    plain(0) && plain(id.len() - 1)
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(10)]
    fn verify_is_inside() {
        let bytes: [u8; 8] = kani::any();
        let path = kani::slice::any_slice_of_array(&bytes);
        let ok = is_inside(path);
        assert_eq!(ok, stays_inside(path));
        kani::cover!(ok && path.len() == 8, "a long path passes");
        kani::cover!(
            !ok && path.len() > 3 && path[0] == b'a',
            "one begun well is refused"
        );
    }

    #[kani::proof]
    #[kani::unwind(10)]
    fn verify_is_id() {
        let bytes: [u8; 8] = kani::any();
        let id = kani::slice::any_slice_of_array(&bytes);
        let ok = is_id(id);
        assert!(!ok || (stays_inside(id) && dots_are_between(id)));
        kani::cover!(ok && id.len() == 8, "a long ID passes");
        kani::cover!(!ok && id.len() == 8, "a long ID is refused");
    }
}
```

`settings.rs`. Bugs planted: a number taken for a switch in `check`; `Secret` shown by `redact_for_log`.

```rust
/// What a setting is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Tag {
    Bool,
    String,
    Secret,
    Int,
    Select,
}

/// What was given for it, as JSON has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Given {
    Bool,
    Text,
    Int,
    Nothing,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrong {
    Missing,
    Kind,
    Range,
}

/// Whether what was given can be the setting: `fits` is whether it is in its range, its length or
/// its options.
#[cfg_attr(kani, kani::ensures(|got: &Result<Tag, Wrong>| match got {
    Ok(tag) => *tag == want && fits && matches!((want, given),
        (Tag::Bool, Given::Bool) | (Tag::Int, Given::Int)
        | (Tag::String | Tag::Secret | Tag::Select, Given::Text)),
    Err(Wrong::Missing) => given == Given::Nothing,
    Err(Wrong::Range) => !fits,
    Err(Wrong::Kind) => given != Given::Nothing,
}))]
pub fn check(want: Tag, given: Given, fits: bool) -> Result<Tag, Wrong> {
    match (want, given) {
        (_, Given::Nothing) => Err(Wrong::Missing),
        (Tag::Bool, Given::Bool)
        | (Tag::Int, Given::Int)
        | (Tag::String | Tag::Secret | Tag::Select, Given::Text) => {
            if fits {
                Ok(want)
            } else {
                Err(Wrong::Range)
            }
        }
        _ => Err(Wrong::Kind),
    }
}

/// How a setting's value may be written in a log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Value,
    Hidden,
}

/// A secret is never written; nor is a text, which a person may have pasted one into.
#[cfg_attr(kani, kani::ensures(|got: &Shown|
    !matches!(tag, Tag::Secret | Tag::String) || *got == Shown::Hidden))]
pub fn redact_for_log(tag: Tag) -> Shown {
    match tag {
        Tag::Bool | Tag::Int | Tag::Select => Shown::Value,
        Tag::Secret | Tag::String => Shown::Hidden,
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof_for_contract(check)]
    fn verify_check() {
        let got = check(kani::any(), kani::any(), kani::any());
        kani::cover!(got == Ok(Tag::Secret), "a secret passes");
        kani::cover!(got == Err(Wrong::Kind), "a wrong kind is refused");
        kani::cover!(got == Err(Wrong::Range), "one out of range is refused");
    }

    #[kani::proof_for_contract(redact_for_log)]
    fn verify_redact_for_log() {
        let shown = redact_for_log(kani::any());
        kani::cover!(shown == Shown::Hidden, "hidden");
        kani::cover!(shown == Shown::Value, "shown");
    }
}
```

`session.rs`. Bug planted: `<` made `<=` before `Do::SendRequest`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Phase {
    Unstarted,
    Handshaking,
    Ready,
    Busy,
    Failed,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Event {
    /// Somebody wants the connector.
    Start,
    /// It answered `connector.hello` as it should, or did not.
    HelloOk,
    HelloBad,
    /// Somebody wants to send it a request.
    Send,
    /// A request ended: answered, refused or out of time.
    Ended,
    /// Its process ended by itself.
    Exited,
    /// EDM closes, or a person switches it off.
    Stop,
}

/// What the supervisor does about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Do {
    SpawnAndHello,
    SendRequest,
    Wait,
    Refuse,
    Kill,
    Nothing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub struct ConnectorSession {
    pub phase: Phase,
    pub inflight: u32,
    pub max_inflight: u32,
}

impl ConnectorSession {
    pub fn new(max_inflight: u32) -> Self {
        Self {
            phase: Phase::Unstarted,
            inflight: 0,
            max_inflight: max_inflight.max(1),
        }
    }

    /// Requests are out only while busy, and never more than allowed.
    pub fn holds(&self) -> bool {
        self.max_inflight > 0
            && self.inflight <= self.max_inflight
            && (self.inflight > 0) == (self.phase == Phase::Busy)
    }

    #[cfg_attr(kani, kani::requires(self.holds()))]
    #[cfg_attr(kani, kani::ensures(|(next, act): &(ConnectorSession, Do)| next.holds()
        && next.max_inflight == self.max_inflight
        && (*act != Do::SendRequest
            || (matches!(self.phase, Phase::Ready | Phase::Busy) && next.inflight == self.inflight + 1))
        && (!matches!(self.phase, Phase::Failed | Phase::Stopped)
            || matches!(next.phase, Phase::Failed | Phase::Stopped))))]
    pub fn step(self, event: Event) -> (ConnectorSession, Do) {
        let to = |phase, inflight, act| {
            (
                ConnectorSession {
                    phase,
                    inflight,
                    ..self
                },
                act,
            )
        };
        match (self.phase, event) {
            (Phase::Failed | Phase::Stopped, Event::Start | Event::Send) => (self, Do::Refuse),
            (Phase::Failed | Phase::Stopped, _) => (self, Do::Nothing),
            (_, Event::Stop) => to(Phase::Stopped, 0, Do::Kill),
            (Phase::Unstarted, Event::Start) => to(Phase::Handshaking, 0, Do::SpawnAndHello),
            (Phase::Unstarted, Event::Send) => (self, Do::Refuse),
            (Phase::Unstarted, _) => (self, Do::Nothing),
            (_, Event::Exited) => to(Phase::Failed, 0, Do::Nothing),
            (Phase::Handshaking, Event::HelloOk) => to(Phase::Ready, 0, Do::Nothing),
            (_, Event::HelloOk | Event::HelloBad) => to(Phase::Failed, 0, Do::Kill),
            (Phase::Handshaking, Event::Send) => (self, Do::Wait),
            (Phase::Ready | Phase::Busy, Event::Send) => {
                if self.inflight < self.max_inflight {
                    to(Phase::Busy, self.inflight + 1, Do::SendRequest)
                } else {
                    (self, Do::Wait)
                }
            }
            (Phase::Busy, Event::Ended) => {
                let left = self.inflight - 1;
                to(
                    if left == 0 { Phase::Ready } else { Phase::Busy },
                    left,
                    Do::Nothing,
                )
            }
            (_, Event::Start | Event::Ended) => (self, Do::Nothing),
        }
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof_for_contract(ConnectorSession::step)]
    fn verify_step() {
        let session: ConnectorSession = kani::any();
        let (next, act) = session.step(kani::any());
        kani::cover!(
            act == Do::SendRequest && next.inflight == 2,
            "a second request"
        );
        kani::cover!(
            act == Do::Wait && session.phase == Phase::Busy,
            "a full connector waits"
        );
        kani::cover!(
            session.phase == Phase::Busy && next.phase == Phase::Ready,
            "the last ends"
        );
        kani::cover!(
            next.phase == Phase::Failed && session.inflight > 0,
            "ended while busy"
        );
    }
}
```

`queue_item.rs`. Bug planted: `Standing::Missing` left out of `plan_item_action`.

```rust
/// How the connector a row needs stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Standing {
    Active,
    Disabled,
    Missing,
    Broken,
}

/// What is asked of the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Wish {
    Run,
    Show,
    Pause,
    Remove,
}

/// What the queue does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Go,
    /// Paused, saying which connector is not there; goes on by itself once it is Active.
    ConnectorUnavailable,
    Remove,
}

#[cfg_attr(kani, kani::ensures(|act: &Act|
    (*act == Act::Remove) == (wish == Wish::Remove)
    && (*act == Act::ConnectorUnavailable) == (wish == Wish::Run && standing != Standing::Active)))]
pub fn plan_item_action(standing: Standing, wish: Wish) -> Act {
    match (wish, standing) {
        (Wish::Remove, _) => Act::Remove,
        (Wish::Run, Standing::Disabled | Standing::Missing | Standing::Broken) => {
            Act::ConnectorUnavailable
        }
        (Wish::Run | Wish::Show | Wish::Pause, _) => Act::Go,
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof_for_contract(plan_item_action)]
    fn verify_plan_item_action() {
        let standing: Standing = kani::any();
        let act = plan_item_action(standing, kani::any());
        kani::cover!(
            act == Act::ConnectorUnavailable && standing == Standing::Missing,
            "held"
        );
        kani::cover!(
            act == Act::Remove && standing == Standing::Missing,
            "still removable"
        );
        kani::cover!(act == Act::Go, "goes");
    }
}
```

What the proofs do **not** cover: text parsing (`parse`, `matches`), the process, the pipes. Those
have tests. How the files are used:

| Name in the plan | Built from |
|---|---|
| `route_url(url, &[Connector]) -> Option<&Connector>` | Sorts by ID, turns each into a `Candidate` with `matches(url, &Matchers)`, asks `router::pick`. No connector: the core fetches the link itself, as today |
| `validate_manifest(&str, folder: &str) -> Result<Manifest, ManifestError>` | `serde_json`, then `is_id`, `is_inside` (the entrypoint), the ID equal to the folder's name |
| `validate_settings(&[Field], &Map) -> Result<Values, (String, Wrong)>` | `settings::check` for each field, with the field's `key` on an error |
| `ConnectorSession::step` | The supervisor calls it for every event and does what the `Do` says |
| `plan_item_action` | The queue calls it before a row that needs a connector runs |

### When a connector is off, gone or broken

- The row stays, with its bytes and its place in the list. It is Paused and says "Needs the
  Torrents connector, which is off". It goes on by itself once the connector is on, if EDM
  stopped it and not the person (as `Entry`'s "the schedule stopped this" mark does today).
- `Entry` gets two optional fields, `connector: Option<String>` and `needs_connector: bool`, both
  `#[serde(default, skip_serializing_if = …)]`. A row from an older EDM has neither: its link is
  routed when it runs. An older EDM reading a newer file sees a Paused row.
- Removing such a row works without the connector: the core deletes the staged files itself.
- A magnet with `edm.torrent` off fails in words; it is never tried over HTTP.

### Options › Connectors

A seventh page, after Advanced, on a computer (row B43 of the contract).

- One line for each connector: name, version, "Comes with EDM" or "Added by you", Active / Off /
  Error (with the words), what it takes ("magnet links, .torrent"), a switch.
- Move up and Move down (buttons, so a keyboard can do it).
- Configure opens the form made from `settings_schema`: `bool` a check box, `string` and `int` a
  text box, `secret` a password box showing only "Saved", `select` a pop-up. A wrong value says
  why under its box and is not saved.
- New connector…; Try it…; Add from a folder…; Remove (a person's own only; asks first, deletes its secrets too); Show log.
- Labels from a manifest are shown as they are, not through `t(…)`.

### The TorBox example

An example only: EDM does not ship it, and no step builds or tests it. It shows what a person who
wants such a service would write and add for themselves; its manifest is above. The service's
paths and field names are illustrative.

```python
import json, os, sys, time, urllib.parse, urllib.request, uuid

API = os.environ.get("TORBOX_API", "https://api.torbox.app/v1/api/torrents")
asked = json.loads(sys.stdin.readline())
key = asked["settings"]["api_key"]

def ask(path, form=None):
    headers, body = {"Authorization": f"Bearer {key}"}, None
    if form:
        mark = uuid.uuid4().hex
        parts = [f'--{mark}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n' for k, v in form.items()]
        body = ("".join(parts) + f"--{mark}--\r\n").encode()
        headers["Content-Type"] = f"multipart/form-data; boundary={mark}"
    with urllib.request.urlopen(urllib.request.Request(f"{API}/{path}", body, headers), timeout=30) as r:
        return json.load(r)["data"]

torrent = ask("createtorrent", {"magnet": asked["url"]})["torrent_id"]
while True:
    found = ask(f"mylist?id={torrent}")
    if found.get("download_finished"):
        break
    print(json.dumps({"said": "TorBox is fetching it"}), flush=True)
    time.sleep(5)

def link(file):
    query = urllib.parse.urlencode({"token": key, "torrent_id": torrent, "file_id": file["id"]})
    return {"url": ask(f"requestdl?{query}"), "filename": file["short_name"]}

print(json.dumps({"targets": [link(f) for f in found["files"]]}))
```

### Rules for whoever codes a step

1. One step, one commit. Read `AGENTS.md` and the context file it names for the crate.
2. **The limits of "First: faster, lighter, easier to use" hold after every step.** Until CN5g and
   CN7d the old way stays the default, so EDM can ship after any step.
3. A name in this plan that is not in the tree has moved: search for it. Not found: stop and say so.
4. The step's test first; see it fail; then the code.
5. Before the commit: `cargo fmt --all --check`, `cargo xtask layers`, `cargo xtask test --profile ci`;
   for `edm-connector` also `bash scripts/kani-gentle.sh`. "CI passes" below means these.
6. A new sentence a person can see goes through `t(…)`, into `assets/i18n` and into the help
   (`cargo xtask help-check`). A meant change of the window: `EDM_GOLDEN=write`.
7. No `unwrap()`, `expect()` or `unsafe`. No new crate from outside.

### Steps

`CI passes` is rule 5 above. Take them in order within a row.

| #   | Gap | Status | How it closes |
|-----|-----|--------|---------------|
| CN9 | EDM itself is not yet as fast and light as it can be | OPEN · split | The steps below. **Taken first**, before CN2: they need no connector |
| CN9a | The stored baseline and Windows' numbers are old | OPEN · bot · S | The Mac's numbers are in "First", so the steps after this one may begin. Do: on a release build with nothing else running, save the baseline of every group (over an hour on the M1 Mac); on the laptop take each line of the table in "First" three times. Where: `python3 scripts/ui-bench.py --save-baseline`, `scripts/launch-latency.py`, `scripts/memory-check.py`, `scripts/binary-size.py`; this file. Test: none, a measurement. Done when: the Mac's baseline is of 0.10.7 or later, and the table has Windows' numbers. |
| CN8 | The browser, the sizes and the papers | OPEN · split | The steps below |
| CN8d | Nobody knows what it costs | OPEN · bot · S | Do: compare with CN9a's numbers, every line of the table in "First": the installed size of each package, memory at rest and with one torrent, the time from Add to a video's qualities. EDM at rest must run no connector. Where: `scripts/binary-size.py`, `scripts/memory-check.py`; the numbers in `docs/current.md`. Test: `nothing_runs_until_it_is_needed` in `crates/edm-core/tests/connectors.rs`. Done when: the numbers are written, and every limit holds; one that does not is shown to the maintainer before CN8e. |
| CN8e | The contract's rows for connectors are not yet seen to hold | OPEN · bot · after CN8d · S | Written at the maintainer's word (2026-12-24): B120 to B124. Do: run the checks named here. Where: `docs/behaviour-contract.md`, `docs/current.md`, `docs/how-it-works.md` (the programs EDM starts), `docs/user-guide.md`, `CHANGELOG.md`. Test: `python3 scripts/contract-coverage.py`. Done when: the maintainer said yes in words, and CI and `./scripts/verify.sh --qa` pass. |

## Next release: EDM that lasts

The maintainer, 2026-12-24, of the roadmap for a future-proof EDM: "add all in docs/gaps.md for next
release", except "Easy to trust and install". It stands here at the maintainer's word, though not
every row is a defect found by running. It comes after the connectors above. Nothing ships from a
red branch.

**Not in it**: signing for Windows, the package managers, Edge Add-ons (G6 stays as it is) and
the reading of translations.

**Already rows above**, not written twice: G4 (GPUI 0.3.16), G7 (the side panel's
switch), CN9a (speed, size, rest), CN8d (what connectors cost).

**Each release, the same five:**

1. Every scheduled job is green, or its reason is a row here. One that can never pass is taken out.
2. One measured number is better than in the last release: start, memory, size or processor time.
3. One everyday task takes a click or a question less.
4. One outside risk is smaller: a patch, a dependency, a value only a new build can change.
5. It goes out everywhere, and the numbers are measured again.

| #   | Gap | Status | How it closes |
|-----|-----|--------|---------------|
| FP2 | A change at YouTube can go unseen, and part of its mending needs a new build | OPEN · split | The steps below |
| FP2a | The weekly YouTube job has checked nothing in three runs (2026-12-07, 12-14, 12-21): YouTube's bot check turned GitHub's address away for all four videos | OPEN · person · S | Do: read the same four videos from a home connection each week and before each release, and write that into the release steps; take the schedule out of the job and keep its run by hand. No runner of our own on GitHub: the repository is public, and a stranger's pull request could run on it. Where: `docs/RELEASING.md`, `.github/workflows/youtube-check.yml`. Test: `EDM_FETCH_FIRST=1 cargo run --release -p edm-core --example youtube_read -- <the four addresses>` at home, each line `OK`. Done when: one such run is written down with its date, and no scheduled job is red for the bot check. |
| FP3 | Every GPUI upgrade means fitting EDM's patches again: three files of about 1,900 lines (`vendor/patches/gpui-pre-linux.patch`, `gpui-pre-windows.patch`, `gpui-pre-wgpu.patch`) | OPEN · person · M | After G4, so that what is offered fits the newest GPUI. Do: for each `dm(…)` topic say here whether upstream has it, would want it, or it is EDM's alone; drop the first kind, and offer the second kind one topic at a time, smallest first. Sending each is the maintainer's: it is public and under their name. Done when: every topic has its answer, and those that fit upstream are sent. |
| FP4 | Nothing holds EDM to opening the files of every released version, and what stays the same from 1.0 is not written | OPEN · split | The steps below |
| FP4a | The tests of old files use a few fields written by hand, not files a released EDM saved | OPEN · bot · M | Do: with the released desktop builds from 0.10.4 on, each in an empty home, save `queue.json` with its journal, `settings.json`, a backup and a half-done download's plan; made-up addresses only, no name, folder or secret of a person. Keep them by version and open each with today's code. Where: `crates/edm-shell/tests/fixtures/released/<version>/`, a new `crates/edm-shell/tests/released_files.rs`; one line in `docs/RELEASING.md` to add each new release's. Test: `files_of_every_released_version_still_open`: every row, setting and finished piece is there. Done when: the test passes and so does `cargo xtask test --profile ci`. |
| FP4b | A person's scripts and connectors have no promise to rely on | OPEN · person · after FP4a · S | Do: with the maintainer's word, write what does not change after 1.0: the saved files above, the command line's words and exit codes, the connectors' protocol; and how a change is made (a new field is optional, a new number is read beside the old one). Where: `docs/behaviour-contract.md`, `docs/how-it-works.md`. Test: `python3 scripts/contract-coverage.py`. Done when: the maintainer said yes in words, and each promise names its test. |
| FP5 | A link found on the phone cannot be sent to EDM on the computer | OPEN · split | The steps below. Home network only: no account, no server of EDM's |
| FP5a | How the two trust each other is not decided, and today the port EDM takes links on answers its own computer only | OPEN · person · S | Do: the maintainer answers this proposal. Off at first; on, the computer listens on the home network and shows a random key of 128 bits as letters, typed once on the phone; every message is sealed with it (`chacha20poly1305`, already in EDM) and refused if seen before; it can only add links, as the browser does, never read the list, a file or a setting; switching off forgets the key. Where: the answer here, then `docs/how-it-works.md`. Test: none, a decision. Done when: the answer is written with its date. |
| FP5b | The computer does not take a link from the phone | OPEN · person · after FP5a · M | Do: the listener and its switch in Options › Browser, as FP5a decided; links go in by the same way as the browser's. Where: a new `crates/edm-shell/src/from_phone.rs` beside `clicknload.rs`, the Browser page in `crates/edm-gpui/src/options/`. Test: `only_a_paired_phone_adds_a_link` in its tests: a good message adds one row; a wrong key, a repeated message, one too large and one of any other kind add nothing. Done when: the test passes and so does `cargo xtask test --profile ci`. |
| FP5c | The phone cannot send one | OPEN · person · after FP5b · M | Do: "Send to computer" where a shared link is added, shown only once a computer is paired; when the computer does not answer, the link stays and the line says so. Where: `crates/edm-android/src/`, the phone's Add URL in `crates/edm-gpui/src/`, `docs/android.md`. Test: `a_link_is_kept_when_the_computer_does_not_answer`; then once from the emulator to the Mac. Done when: both pass, and a contract row is added with the maintainer's word. |
| FP6 | Nobody knows whether HTTP/3 would make downloads faster on a poor connection; EDM speaks HTTP/1.1 and HTTP/2 | OPEN · split | The steps below. It needs a new dependency, so it is measured before any code |
| FP6a | There is no number | OPEN · bot · S | Do: with a `curl` that has HTTP/3, fetch one file from a server that speaks both, over HTTP/2 and HTTP/3, on a clean line and with 1% and 3% of packets lost, five times each; then EDM with its usual connections on the same lines. Write the medians here. Where: this file; no code of EDM's. Test: none, a measurement. Done when: the table is here with its date. |
| FP6b | HTTP/3 is not in EDM | OPEN · person · after FP6a · L | Do: only if HTTP/3 beats EDM's usual connections by 20% or more on a lossy line, and the maintainer allows the dependency; otherwise delete FP6 and say why in `docs/current.md`. HTTP/2 stays for servers and networks that refuse it. Where: `crates/edm-net/`, `Cargo.toml`. Test: `a_server_that_refuses_http3_is_read_over_http2` in `crates/edm-core/tests/`. Done when: the test passes, the program is inside the size limit of "First", or the rows are gone. |

## Kani verification rules

Follow the Kani harness checklist and `#[kani::proof_for_contract]` pattern in `docs/context/kani.md` whenever touching core logic or adding harnesses.
