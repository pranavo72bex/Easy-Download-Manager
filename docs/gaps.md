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
| G5 | Android: the on-screen keyboard's Enter did nothing in Add URL (0.10.6 and 0.10.7 on the emulator, 2026-12-23); the Download button works | PARTIAL · S | Done: `GpuiInputActivity.java` sends Enter as a key press. Left: see Enter in Add URL start the download on the emulator. |
| G6 | 0.10.7 and extension 3.7.0 are out (2026-12-23), but not everywhere people get EDM | OPEN · person · S | Left: Edge Add-ons has not been sent 3.7.0 (the maintainer cancelled the `edge` job; rerun it, or Actions › "Edge Add-ons, upload and submit"); the package managers (`docs/RELEASING.md`, "Package managers"); the next weekly benchmark, where big40's `cpuMs` should be about half of the 11 s of 2026-12-22; the Windows "Every row" report's B42 and B49. |
| G7 | The button that opens and closes the side panel (Categories) moves from the title bar, beside the traffic lights, to the side panel's foot, under Options, on macOS, Linux and Windows (the maintainer, 2026-12-24) | PARTIAL · person · S | Done: [x] contract row B105 changed; [x] the button moved, one code for the three systems (`collapse_button`, `expand_button`); [x] its test (`the_side_panel_is_opened_and_closed_from_under_options`); [x] goldens, macOS and Android; [x] README screenshots; [x] "Collapse sidebar" beside its picture, in every language; [x] the same in Options' list of pages (`the_list_of_pages_is_shut_to_a_rail_and_opened`); [x] seen on macOS. Left: [ ] seen on Linux; [ ] seen on Windows: click Collapse sidebar under Options, the panel shuts to its rail, click again, it opens, and the title bar has no such button; the same in Options. Done when both are ticked. |
| G9 | PR #398 (connectors) is not ready to merge, though no longer marked a draft: 68 boxes ticked, 8 open (2026-12-25). On `5c66fd1b`: 3,260 of 3,260 tests on the Mac, clippy and fmt clean; CI failed on two: the Arch package (mended in `dae12167`, not yet run by CI) and CodeQL (15 new alerts, 2 critical). `scripts/human-qa.py` on `ef84574a`, the debug program of `5c66fd1b`, on the Mac: 178 checks passed, none failed, 97 of 97 rows | OPEN · person · M | Left, in this order: [ ] push `dae12167`, `8a337e39` and `ef84574a`, then tick the `human-qa.py` box; [ ] CI green (a push cancels a run in progress): the Arch package seen passing, and each CodeQL alert read, then mended or dismissed with its reason; [ ] CN8e: `./scripts/verify.sh --qa`; [ ] CN8d: every line of the table in "First" measured on a release build, nothing else running (the program is 23,161,664 bytes, under the 24,043,776 limit); [ ] CN9a: the Mac's whole baseline saved (over an hour), and Windows' numbers; [ ] seen and tried by hand on Windows and on Linux, which needs those machines. Tick each in #398 as it passes. |
| G10 | Three scripts make `edm-js` panic (found by reading, then run on a copy of the crate on the Mac, 2026-12-25). The panic is caught in `edm_js::evaluate`, so EDM goes on and only that script fails, with "the JavaScript interpreter stopped unexpectedly"; not a security hole | OPEN · bot · S | Do: [ ] `/(?:(a\1)a)+/.test('aaaa')`: a back-reference inside its own repeated group sees the group's new start with its old end, so `b - a` goes below zero; it should match as empty, as in a browser. [ ] `(5n).toString(0)` divides by zero and `(98n).toString(99)` panics in `from_digit`: a BigInt's `toString` does not check the radix; outside 2 to 36 it should throw a RangeError (radix 1, by reading only, never ends and fills the memory). [ ] `var r=/a/; new RegExp(r, {toString(){ r.lastIndex=1; return 'g' }})`: the constructor still borrows the pattern while it calls the flags' `toString`; take the source out first, then call. Where: `crates/edm-js/src/regexp.rs` (`Inst::BackRef`, `Inst::Save`), `src/builtins/number.rs`, `src/builtins/regexp.rs` (panics in `src/object.rs`). Test: each script above, in `crates/edm-js/tests/builtins.rs`. Done when: all three give a browser's answer and none panics. |

## Next release: connectors

Not for this release. The maintainer, 2026-12-22: "make it a plan for next release work, not for
this release". It stands here at the maintainer's word, though it is no defect found by running.

**The maintainer said yes on 2026-12-23**, with 0.10.7 out (`desktop-v0.10.7`). Its code is
on `cn9-speed-and-size`, not on this branch. The answers:

- **Begin**, in the order of 2026-12-24: CN9, CN2, CN3, CN4, then CN10, which **releases a person's
  own connectors**, then CN5 to CN8.
- **Video and torrents ship as connectors in this release** (the maintainer, 2026-12-24: "yes"),
  once FP1a and FP1b are green and CN8d's numbers are inside the limits of "First". The steps are
  coded on `cn9-speed-and-size`.
- **`Cargo.lock`** may change for EDM's own new crates only. Nothing from outside, so no zip
  reader: a connector is added from a folder.
- **A person's own connector** is allowed beside the rule "no helper program", run with the Python
  or Node they already have. It starts off, and switching it on warns first.
- **A script connector** (2026-12-24) is the usual kind: one `.js` file that EDM's own `edm-js` runs,
  so nothing is installed and it reaches only the sites it names. Python, Node and other programs
  stay, for what a script cannot do.

One row below is one pull request, one step one commit: CN9 (first) speed and size, CN2 the pure crate, CN3 running and setting
up, CN4 `resolve`, CN10 the release of a person's own, CN5 the video
connector, CN6 `engine`, CN7 the torrent connector, CN8 the browser, sizes and papers. **To go back** at any point before CN5g or CN7d, revert the step: nothing
a person has on disk depends on it. After them, `queue.json` still opens in the older EDM.

### First: faster, lighter, easier to use

The maintainer, 2026-12-22: EDM made "faster lighter and easy to use is our first priority", and
"easy to maintain as well". This section wins over the rest of the plan: **a step that breaks a
limit below is not committed**, even if its own tests pass.

| | Limit | Last measured | How |
|---|---|---|---|
| Opening EDM, 100 rows | No slower than CN9a's number | 0.43 s on an M1 Mac, 0.67 s on the Windows laptop | `ui-bench.py --only start` |
| Click in the browser to the first request | No slower than CN9a's | Not recorded | `launch-latency.py` |
| At rest | No connector running; memory no higher | 53 MB on the Mac (footprint), 64 MB on Windows (resident) | `memory-check.py`, `ui-bench.py --only idle` |
| EDM's program | No larger than CN9a's | 24.8 MB (macOS arm64) | `binary-size.py` |
| A video page read | At most 200 ms longer | Not recorded | CN5g |
| A person's own connector, from nothing to a first answer | New connector…, edit, Try it: no terminal, no restart | – | CN3l |
| Video and torrents | Work with nothing to install, choose or allow | As today | `human-qa.py` |

Opening and memory are from the baselines in `scripts/ui-bench-baselines/`, which are
older than this release: CN9a takes them again. A difference within the spread of the runs is no
difference.

**Easy to maintain** means, in each step:

- One way to do a thing. CN5g and CN7d take the old way out in the same step that turns the new
  one on; no switch keeps both.
- No new program to package, sign or update: the built-in connectors are EDM's own program,
  started with `--connector` ("Decided").
- No trait, setting or message until a step needs it. A step that can be done by taking code away
  is done so.
- Say in the commit how many lines the step added and removed, tests apart.
- **Stop is a good answer.** CN2 to CN4 and CN10 stand without CN5 to CN8, and CN5 without CN6 and CN7. If CN5 breaks a limit and
  cannot be mended, leave the reader where CN5d put it (a crate of its own) and tell the maintainer.

### What is wanted

1. The core keeps what every download needs: HTTP, HTTPS and FTP in ranges, resume, queues, the
   scheduler, limits, checks, the window.
2. If the maintainer says yes at CN10c, torrents and reading video sites move out of it into two
   **connectors**: processes of their own that EDM starts and talks to.
3. Both then come with EDM and are on, so **a person sees no change** and there is
   nothing to install. Each can be switched off.
4. Anybody can write a connector for themselves, apart from EDM and from the others: one small
   script, or a program in any language. It is set up in Options › Connectors (a TorBox key, say).
   **This comes first.**
5. `queue.json`, the command line, the messages in `edm-protocol` and `docs/behaviour-contract.md`
   keep working: additions only, each optional.

### Decided (do not decide again in a step)

| About | Decision | Why |
|---|---|---|
| A script | One `.js` file, its manifest in the comment at its top. `edm-js` runs it inside EDM; it has no files, network or programs, and **asks EDM to fetch**. No new engine, no WebAssembly | Nothing to install; EDM holds it to the sites it names, and to the person's proxy or VPN |
| A program | A child process, its standard error kept in a log. Two forms: **short** (the default: started for one link, reads one line, prints one answer, ends) and **staying** (`"stays": true`: JSON-RPC 2.0, one message a line; the shipped two) | A crash stops the connector, not EDM; any language. A person's needs no loop, no ids and no `hello` |
| The built-in two | EDM's own program started again, as `--connector edm.video` or `--connector edm.torrent`, as `--warm-reading` is today. Never a second file. Ended after 60 s with nothing to do | The download does not grow by a second TLS, HTTP and tokio; nothing new to package, sign, update or let through a firewall |
| `crates/edm-connector` | Pure: no files, sockets, clock, tokio or `unsafe`. `serde`, `serde_json` only | Provable, and the connectors' own programs share it |
| The supervisor | `crates/edm-core/src/connectors.rs` and `connectors/`; `edm_core::connectors` re-exports `edm_connector`, so the shell and the window name only the core | The core starts downloads; fewer crates in `layers.rs` |
| Video | The connector *reads a page*. HLS, DASH, joining (`mkvmux`, `mp4mux`, `tsmux`), `videopage/fetch*` and `youtube/framed`'s fetching **stay in the core** | They serve any site's streams the extension catches. A framed format has no address of its own, so it cannot be handed over as an HTTP link |
| Which addresses are a video page | Pure functions kept in the core, asked only while `edm.video` is on | The window asks on every key typed; a process cannot be asked that often |
| Torrents | The line is drawn at `edm_torrent::Session`. Staging, naming, placing, tiers, sharing goals and the queue stay in the core | `crates/edm-core/src/torrent.rs` then changes little, and Android's publishing still works |
| A connector fails on a link | The row fails with its words. EDM does **not** try the next connector by itself | A private link must not be sent to a second service unasked |
| A connector is off or gone | The row is Paused, with one more optional field saying which. No new `State` | An older EDM must still read `queue.json` |
| Switching on a person's own | Starts **off**. The question lists what it asks for (links, sites, cookies, a saved secret); for a program it adds "This program runs with your rights". One that later asks for more is off until asked again | A person sees what they allow, and an edited file cannot widen it |
| What a script may reach | The sites of `matchers.domains` and `connects`, at each redirect too. While it has a secret or cookies, its `targets` must be there as well | Otherwise a key could leave in a download's address |
| A program's reach | Not held back | It is **not** sandboxed: `sandbox.rs` holds one thread, on Linux only. The path checks stop a bad manifest, not a bad program |
| Cookies and sign-ins | Never sent, unless the manifest has `"wants": ["cookies"]` and the person allowed it | They are a person's accounts |
| Secrets | In `edm_core::secretstore`, sent only on standard input. Never in arguments, the environment, `connectors.json` or a log | Other programs can read those |
| Android | The two connectors are linked in as libraries behind the same traits; a person's own are not offered for now, though a script could run there | Google Play's rules on scripts loaded later are not checked. For programs: Android 10 and later do not let an app run a program from its writable folder (general knowledge: check it in CN5h) |
| Protocol to the browser | Stays version 2. What is new is an optional field | Old extensions stay |

**Later, not now** (the maintainer, 2026-12-24); no step makes room for them: a connector made from a
form with no code; one that runs when a download is finished; a button and a status line among the
settings.

**Left out**: windows drawn by a connector, web views, a WebAssembly runtime, a store in EDM, and
connectors that update themselves.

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
| Other sites' pages: `edm-core/src/pagemedia*` | 0.03 MB | **Moves** into `edm.video` (CN5i): the same work, in a process already there |
| JavaScript: `edm-js` | 0.29 MB | Stays: proxy scripts (`edm-net/src/pac.rs`) and script connectors need it. `edm.video` has it too |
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
elsewhere), and `edm-torrent` by `edm-core` alone.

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
| `edm-core/src/pagemedia.rs` | `download_from` (called in `download/fetch.rs`) and `card_at` (called in `videopage/choices.rs`): any other site's page |
| `videopage/fetch/{streams,live}.rs` | `youtube::framed::{fetch, record_live}` |
| `engine_config.rs`; `edm-shell/src/host/served.rs`; `edm-shell/src/app/update.rs`, `edm-gpui/src/dialogs/about.rs` | `set_kept_players`; `set_player_clients`; `take_unsolved_player` |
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

The measure: **one small file, made by a button, tried by a button, with no restart of EDM and
nothing to install.**

#### A script: the usual kind

`connectors/my.example.js`, the whole of it:

```js
// ==EDM==
// { "name": "My site", "matchers": { "domains": ["example.com"] }, "connects": ["files.example.com"] }
// ==/EDM==
function resolve(ask) {
  if (!ask.pages.length) return { fetch: { url: ask.url } };
  const found = ask.pages[0].body.match(/href="([^"]+\.zip)"/);
  if (!found) return { error: "No file on this page" };
  return { targets: [{ url: found[1] }] };
}
```

- **The header** is a manifest: the lines between the marks, less their `//`, are the same JSON with
  the same fields. `entrypoint`, `stays` and the mode `engine` are refused in it. `connects` names
  the other sites it needs; those of `matchers.domains` are always in. The ID is the file's name
  without `.js`.
- **`resolve(ask)`** gets `url`, `settings`, `quality` and `pages`, and returns `targets`, `choices`
  or `error`, as a program does, or `fetch`: `{"url","method","headers","body"}`. EDM fetches it,
  adds `{"status","url","headers","body"}` to `pages` and calls `resolve` **again from the start**.
  Nothing is kept between calls but `pages`, so `edm_js::evaluate` serves as it is.
- `said` beside `fetch` is words for the row, and `wait` (seconds, 60 at most) puts the fetch off,
  for a service that needs time. Allowed cookies are added by EDM; the script never sees them.
- **Limits**: 10 s for a call, 8 MiB for a page and 32 MiB for all of them, 100 fetches and 30
  minutes for a link.

Run on 2026-12-24 with `edm-js` at `5f40b98d` (release build, on the Mac): 2 ms for the first call,
0.1 s with a 2 MB page, 0.4 s with 8 MB. An endless loop ended at its time, one that takes memory
without end was refused, and `fetch`, `require` and `process` are not there. It runs in EDM's own process,
and `edm-js` lets a program hold up to 512 MiB (`MOST_LARGE`): CN3m gives a script a lower limit.

#### A program: what a script cannot do

A folder with two files, for a language of one's own or other programs on the computer.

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
- **New connector…** asks for a name and a site, makes `connectors/my.<name>.js` from the script
  above, and opens the folder. **Try it** asks for a link, runs the connector and shows what it
  answered, or the fault in words with the log. It downloads nothing.

**What keeps one apart from the rest:**

- It gets only links its own manifest matches, only its own settings, and cookies only if allowed.
- A script: its own interpreter for each call, and its own log.
- A program: its own process, log and data folder (`connector-data/<id>/`, where it is started).
  EDM's own `EDM_…` variables are taken out of its environment (the built-in two keep them).
- Its saved secrets are replaced by `•••` in its log.
- A crash, a hang or rubbish fails that link alone. It is ended by the times under "Messages".
- EDM fetches the file, not the connector: name, folder, resuming, checks and limits are EDM's.
- A program still has the person's rights ("Decided"): apart, but **not** sandboxed.

### Folders and the manifest

- The built-in two have no folder: their manifests are in the program (`include_str!`).
- A person's own: `connectors/<id>/` in EDM's home, as `edm_shell::settings::home()` gives it
  (macOS `~/Library/Application Support/edm-engine`, Linux `~/.local/share/edm-engine`, Windows
  `%LOCALAPPDATA%\edm-engine`, `edm-data` beside a portable EDM, `EDM_HOME` where set).
- A script is one file beside those folders, `connectors/<id>.js`. A folder and a script of one ID:
  the script is refused, and says so.
- The folder's name is the ID. An ID that begins `edm.` is the built-in ones' alone.
- What a person chose, and what they allowed (`allowed`, CN3n), is `connectors.json` in the home: `{"format":1,"order":["edm.torrent"],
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

This is a program's **staying** form. The short form carries the same `params` and `result` of
`connector.resolve` without the envelope, and only that request.

One line, UTF-8, at most 8 MiB, ended by `\n`. EDM asks with an `id`; the connector answers with it.

| EDM sends | Its `params` | The answer's `result` |
|---|---|---|
| `connector.hello` | `protocol: 1`, `edm` (version), `locale`, `data_dir`, `network` | `protocol: 1`, `id` |
| `connector.resolve` | `url`, `settings`, `quality`, `cookies` (if allowed), `page` (to `edm.video` alone, CN5i) | one of `targets`, `choices`, `reading` |
| `connector.cancel` (no `id`) | `id` of the request | none |
| `engine.start` | `row`, `source` (`url` or `file`), `dir`, `only`, `trackers`, `limits`, `setup` | `name`, `info_hash`, `magnet`, `files` |
| `engine.select_files` | `row`, `only` | `{}` |
| `engine.set_limits` | `row`, `download_bps`, `upload_bps` | `{}` |
| `engine.pause`, `engine.resume`, `engine.reannounce` | `row` | `done` (bool) |
| `engine.remove` | `row`, `delete_files` | `{}` |

| The connector sends (no `id`) | `params` |
|---|---|
| `connector.progress` | `said`: words for the row while a request runs |
| `engine.status` | `row`, `state`, `error`, `progress_bytes`, `uploaded_bytes`, `total_bytes`, `finished`, `peers_connected`, `peers_seen`, `seeders_connected`: at least once a second while a row runs |

- `targets`: `[{"url","filename","headers","audio_track_url","size"}]`. One is fetched for the row;
  more become rows of their own, as a playlist's do. `url` must be `http`, `https` or `ftp`:
  **anything else is refused**, `file:` above all. `filename` goes through `probe::sanitize`.
- `choices`: `[{"id","label"}]`, shown in Add URL; the chosen `id` comes back as `quality`.
- `reading`: the text `Provider::read` gives today. From `edm.video` alone.
- `error.code`: `-32000` failed, `-32001` not my link, `-32002` try again later, `-32003` needs
  setting up. `error.message` is shown on the row, cut at 300 characters.
- `network` in `hello`: `only_through`, `proxy`, `identify_as_dm`. The shipped connectors **must**
  obey it, or a VPN-only person's traffic leaves by another way. A script's fetches are EDM's own, so
  they do. Another's program cannot be made to: its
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

A seventh page, after Advanced. Row B43 of the contract says six pages, so the maintainer's word
is needed for it (CN10b). Until CN5f it lists a person's own only.

- One line for each connector: name, version, "Comes with EDM" or "Added by you", Active / Off /
  Error (with the words), what it takes ("magnet links, .torrent"), a switch.
- Move up and Move down (buttons, so a keyboard can do it).
- Configure opens the form made from `settings_schema`: `bool` a check box, `string` and `int` a
  text box, `secret` a password box showing only "Saved", `select` a pop-up. A wrong value says
  why under its box and is not saved.
- New connector…; Try it…; Add… (a `.js` file or a folder); Remove (a person's own only; asks first, deletes its secrets too); Show log.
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
| CN9a | Nobody has today's numbers | OPEN · bot · S | Do: on a release build with nothing else running, take each line of the table in "First" three times; write the medians and the commit there, and save the baseline. Where: `python3 scripts/ui-bench.py --save-baseline`, `scripts/launch-latency.py`, `scripts/memory-check.py`, `scripts/binary-size.py`; this file. Test: none, a measurement. Done when: the table has this release's numbers for macOS; Windows' are taken on the laptop. |
| CN9b | EDM's program grew by a quarter and nobody can say why | OPEN · bot · after CN9a · M | Do: the macOS arm64 program was 19,952,080 bytes in the baseline of commit `f5c9d42d` and is 24,844,960 now. Run `cargo bloat --release -p edm-gpui --crates` at both, compare, and halve the search by commit where a crate's growth is not plain. Take out what is not used; write down what is, with its size. Where: `Cargo.toml` files, `[profile.release]`; `scripts/binary-size.json`. Test: `scripts/binary-size.py`. Done when: each growth over 200 KB has its reason in `docs/current.md`, and no limit of "First" is worse for it. |
| CN9c | Where the time to open goes is not known | OPEN · bot · after CN9a · M | Do: read the start's own marks (`EDM_FINISH_TRACE`, `finish_trace::mark`), list the stages longest first, and put off until after the first drawn frame whatever that frame does not show. One change, one measurement, one commit; one that gains less than the spread of the runs is taken back. Where: `crates/edm-shell/src/shell/start.rs`, `crates/edm-gpui/src/lib.rs`. Test: `ui-bench.py --only start` before and after, in the commit. Done when: no stage over 30 ms is left that the first frame can do without. |
| CN9d | The everyday things are not counted in clicks | OPEN · bot · after CN9a · S | Do: count the clicks and questions from a fresh install for: a link pasted, a link clicked in the browser, a video, a torrent, pausing all, finding a finished file. Give the maintainer the table with one proposal for each that has a step it could do without; the contract holds until they say yes. Where: `scripts/human-qa.py` drives it; the table goes here. Test: none, a count. Done when: the maintainer has answered each proposal and the yeses are steps here. |
| CN9e | At rest, EDM works harder the longer the list is: 0.2% of a core with 100 rows, 1.3% with 10,000 (`scripts/ui-bench-baselines/darwin-arm64.json`) | OPEN · bot · after CN9a · M | Do: profile the idle spell with 10,000 rows, name what goes through every row while nothing changes, and do it only when the list changes. The cause is not known yet: find it before changing anything. Where: begin at `crates/edm-gpui/src/window/list/opening.rs` (the window's clock) and `window/tick.rs`. Test: `ui-bench.py --only idle --rows 100,10000` before and after, in the commit. Done when: 10,000 rows cost no more at rest than 100, within the spread of the runs. |
| CN9f | Small clocks run while nothing happens (read in the code, their cost not measured) | OPEN · bot · after CN9a · S | Do: measure each first, and leave one that costs nothing. Click'n'Load, when switched on (it is off at first), looks for a connection every 200 ms: wait in `accept` instead, and have `apply` connect once to end it. The computer's accent is asked for every 5 s, on Linux by starting `gdbus` each time: ask when the window comes to the front. Where: `crates/edm-shell/src/clicknload.rs`, `crates/edm-desktop-base/src/platform/accent.rs`. Test: the Click'n'Load listener test still sees the port let go; a changed accent is taken up on coming to the front. Done when: at rest neither wakes EDM by a clock, or the measurement says why it stays. |
| CN2 | The pure crate and its proofs | OPEN · split · after CN9a | The steps below; nothing uses the crate yet, so EDM does not change |
| CN2a | No `edm-connector` crate | OPEN · bot · after CN9a · S | Do: make the crate with the five proved files above and `lib.rs`; `serde`, `serde_json` with `workspace = true`; add its arm `(&[], true, true)`, and `edm-connector` to `edm-core`'s list. Where: `crates/edm-connector/`, root `Cargo.toml`, `tooling/xtask/src/layers.rs` (`manifest_rules`). Test: `a_tie_goes_to_the_earlier_id` in `router.rs`; the layers tests. Done when: CI passes. |
| CN2b | Kani runs `edm-core` alone | OPEN · bot · after CN2a · S | Do: add `-p edm-connector`; add its `src/**` to both path lists; add the seven proofs to the table of proved code. Where: `scripts/kani-gentle.sh`, `.github/workflows/kani.yml`, `docs/context/kani.md`. Test: plant each bug named above, see its proof fail, take it out. Done when: `bash scripts/kani-gentle.sh` passes with the seven in its output. |
| CN2c | A manifest cannot be read | OPEN · bot · after CN2a · M | Do: `Manifest`, `Mode`, `Matchers`, `Field`, `Entrypoint` (serde, with the defaults of "A connector anyone can write") and `validate_manifest`, whose errors name the field and say what to write; unknown fields are ignored, `manifest` other than 1 refused, text over 64 KiB refused. Where: `crates/edm-connector/src/manifest.rs`, tests in `manifest/tests.rs`. Test: `the_example_is_read`, `three_fields_are_enough`, `a_bad_manifest_is_refused` (a table: `../x`, `/x`, `a\b`, NUL, `C:x`, an ID that is not the folder's, two fields of one key, a secret with a default). Done when: CI passes. |
| CN2g | A script holds no manifest | OPEN · bot · after CN2c · S | Do: `manifest_of_script(text, id)`: the JSON between `// ==EDM==` and `// ==/EDM==`, which must come before any code, through `validate_manifest`; `connects` as a field of `Manifest`; `entrypoint`, `stays` and the mode `engine` refused in a script. Where: `crates/edm-connector/src/script.rs`, `manifest.rs`. Test: `the_example_script_is_read`, `a_script_without_its_header_says_so`, `a_script_cannot_name_a_program`. Done when: CI passes. |
| CN2h | What a connector asks for has no list | OPEN · bot · after CN2g · S | Do: `asks_for(&Manifest) -> Vec<Asks>` (links, sites, cookies, a secret, a program's rights), `asks_more(allowed, now)`, and `may_reach(url, &Manifest)`: http or https, a host named or under one named. The window puts the words. Where: `crates/edm-connector/src/asks.rs`. Test: `a_new_site_asks_more`, `fewer_sites_do_not`, `a_host_that_only_ends_alike_is_not_reached` (`badexample.com`). Done when: CI passes. |
| CN2d | A link has no connector chosen for it | OPEN · bot · after CN2c · S | Do: `matches(url, &Matchers)` and `route_url`; scheme and host whatever their case, the extension from the path without its query. Where: `crates/edm-connector/src/router.rs`. Test: `a_link_goes_where_it_should` (a table: magnet, `.torrent?x=1`, `www.example.com`, `badexample.com`, a disabled one, none). Done when: CI passes. |
| CN2e | Settings are not checked | OPEN · bot · after CN2c · S | Do: `Value`, `Values`, `validate_settings`, defaults filled in; a `Secret` type whose `Debug` writes `Secret(…)` and which has no `Display`; `log_line(&Values)` built on `redact_for_log`. Where: `crates/edm-connector/src/settings.rs`. Test: `each_kind_is_checked`; `a_secret_is_never_written` (`Debug` and `log_line` do not hold it). Done when: CI passes. |
| CN2f | Messages have no types | OPEN · bot · after CN2e · M | Do: the requests, answers and notices of "Messages" as serde types; `write_line`, `read_line` (8 MiB at most; not JSON, an unknown `id` and a wrong version are errors, never a panic). Where: `crates/edm-connector/src/rpc.rs`. Test: `each_message_reads_back`, `rubbish_is_an_error`. Done when: CI passes. |
| CN3 | EDM can start a connector and set it up | OPEN · split · after CN2f, CN2h | The steps below; links still go the old way |
| CN3a | Installed connectors are not found | OPEN · bot · after CN2f, CN2g · M | Do: `found(shipped, own) -> Vec<Found>` (each folder's manifest and each `<id>.js`'s header, or why it is bad); the folder reads in `folders.rs`; an entrypoint that is a link out of its folder is refused (`canonicalize`); an `edm.` ID in the person's folder is refused. Where: `crates/edm-core/src/connectors.rs`, `connectors/found.rs`, `folders.rs`, `paths.rs` (`CONNECTORS`, `CONNECTORS_FILE`). Test: `a_bad_folder_does_not_hide_the_others`, `a_link_out_is_refused`, `a_script_is_found`, `a_script_and_a_folder_of_one_id`. Done when: CI passes. |
| CN3b | No connector to test with | OPEN · bot · after CN2f · S | Do: a small program that answers `hello` and `resolve`, and by a word in the link hangs, ends, writes rubbish, a 9 MiB line, or 1 MiB on standard error. Where: `crates/edm-test-support/` (a `[[bin]]`, `connector-stand-in`; std alone). Test: its own `it_answers_hello`. Done when: CI passes. |
| CN3c | A connector's process is not run | OPEN · bot · after CN3a, CN3b · M | Do: `Process`: start it as `host_command` does (`kill_on_drop`, `no_window_async`, `appimage_env`), write while reading, match answers by `id`, drive `ConnectorSession::step`, keep the times under "Messages", standard error to `connectors/<id>.log` (1 MiB, then begun again). Where: `crates/edm-core/src/connectors/process.rs`; copy the way of `crates/edm-net/src/javascript.rs`. Test: `crates/edm-core/tests/connectors.rs`: one test for each misbehaviour of CN3b; `closing_its_input_ends_it`. Done when: CI passes. |
| CN3j | The short form is not run | OPEN · bot · after CN3c · M | Do: `ask_once`: start it for one link, write the line, close the input, read `said` lines and one answer; `command_for(entrypoint)` (the table of `.py` and `.js`, used by CN3c too); the data folder, the `EDM_…` variables taken out and secrets hidden in the log, for both forms. Where: `crates/edm-core/src/connectors/{once,command}.rs`; the stand-in of CN3b gets `--once`. Test: in `crates/edm-core/tests/connectors.rs`: `one_line_in_one_answer_out`, `no_answer_is_said_in_words`, `a_secret_is_hidden_in_the_log`, `edms_variables_are_not_passed`. Done when: CI passes on the three systems. |
| CN3d | No one place knows what is on | OPEN · bot · after CN3c · M | Do: `Connectors`: what is found, on and in what order; `route(url)`, `call(id, …)`, `standing(id)`; starts a process when first needed; three ends in 60 s is `Broken`; a changed setting ends the process. Where: `crates/edm-core/src/connectors/registry.rs`. Test: `three_ends_in_a_minute_is_broken` (tokio's paused clock), `one_switched_off_is_never_asked`. Done when: CI passes. |
| CN3e | Choices are not kept | OPEN · bot · after CN3d · M | Do: read and write `connectors.json` (`write_atomic`; unreadable: set aside as the settings are, the defaults used); secrets in `secretstore` under `dm:connector:{ns}:{id}:{key}`; no system store: say so and do not save the secret. Where: `crates/edm-shell/src/connectors.rs`; the way of `settings/secrets.rs`. Test: `a_secret_is_not_in_the_file` (`MemoryStore`), `an_unreadable_file_is_set_aside`. Done when: CI passes. |
| CN3f | EDM does not start or close them | OPEN · bot · after CN3e · S | Do: load the registry at the start, pass the language and the network settings, end every process when EDM closes. Where: `crates/edm-shell/src/shell/start.rs` (`start`, `apply`), the place that calls the queue's `shut_down`. Test: `closing_ends_every_connector` in `crates/edm-shell/tests/`. Done when: CI passes. |
| CN3g | Options has no Connectors page | OPEN · bot · after CN3f · M | Do: `Tab::Connectors`, its place in `TABS`, `tab_settings`; the list, the switch, Move up and down, Show log; not on Android. Shown only with the new switch `EDM_CONNECTORS=1` until CN10b. Where: `crates/edm-desktop-base/src/view/options.rs`; `crates/edm-gpui/src/options/pages.rs` (`built`, `summary`), `options/pages/connectors.rs`, `options/pagelist.rs`; `edm_core::env`'s table. Test: `crates/edm-gpui/src/window_tests/options/connectors.rs`: `one_is_switched_off_and_stays_off`. Done when: CI passes and `python3 scripts/human-qa.py` does. |
| CN3h | Settings cannot be filled in | OPEN · bot · after CN3g · M | Do: the form from `settings_schema`; errors from `validate_settings` under each box; a saved secret shows "Saved", never itself. Where: `crates/edm-gpui/src/options/pages/connectors/form.rs`. Test: `each_kind_of_setting_is_drawn_and_saved`, `a_saved_secret_is_not_shown`. Done when: CI passes. |
| CN3i | One cannot be added or removed | OPEN · bot · after CN3g · M | Do: Add… takes a folder or one `.js` file, and a `.js` dropped on the page is the same: check the manifest, copy to a temporary folder beside, rename (no links followed, 200 MiB and 2,000 files at most); it starts off. Remove asks, ends it, deletes its folder or file, choices and secrets. Never a zip. Where: `crates/edm-core/src/connectors/install.rs`, `options/pages/connectors.rs`. Test: `a_failed_add_leaves_nothing`, `a_new_one_starts_off`, `one_script_is_added`, `removing_takes_its_secrets`. Done when: CI passes. |
| CN3n | Switching one on does not say what it asks for | OPEN · bot · after CN3i · S | Do: the question lists `asks_for` in plain words; a yes keeps the list as `allowed` in `connectors.json`. When a manifest is read again and `asks_more`, the connector is off and its line says "It asks for more now". Where: `crates/edm-core/src/connectors/registry.rs`, `crates/edm-shell/src/connectors.rs`, `options/pages/connectors/ask.rs`. Test: `no_leaves_it_off`, `asking_for_more_switches_it_off`, `the_question_names_each_site`. Done when: CI passes and `python3 scripts/human-qa.py` does. |
| CN3m | A script is not run | OPEN · bot · after CN3d, CN2h · M | Do: `run_script`: the loop and the limits of "A script", each call through `edm_net::javascript::run`, each fetch through EDM's own client (proxy, Only through, sign-in as a download has them); `may_reach` before each fetch and at each redirect; a named site that leads to this computer or the home network refused, unless it is named by that address; cookies only if allowed; secrets hidden in the log; Pause ends it between calls; at most 128 MiB for a script, one script call at a time. `Connectors::call` uses it for a script. Where: `crates/edm-core/src/connectors/script.rs`; the memory limit as a setting of `crates/edm-js/src/interp.rs`; the redirects as `crates/edm-net/src/redirects.rs` has them. Test: in `crates/edm-core/tests/connector_scripts.rs`: `the_example_answers`, `a_site_not_named_is_refused`, `a_redirect_out_is_refused`, `an_endless_one_is_ended`, `the_101st_fetch_is_refused`, `one_that_takes_memory_is_ended`, `it_goes_through_the_proxy`. Done when: CI passes on the three systems. |
| CN3k | One cannot be begun with a button | OPEN · bot · after CN3n, CN3m · S | Do: New connector…: a name and a site; `my.<name>` through `is_id`, a number added if the folder is there; write the script of "A connector anyone can write" with that name and site (kept as `crates/edm-core/src/connectors/template.js`, `include_str!`), open the folder. Where: `crates/edm-core/src/connectors/template.rs`, `options/pages/connectors.rs`. Test: `a_new_one_answers_a_link` (made, switched on, asked), `a_second_of_the_name_is_apart`. Done when: CI passes. |
| CN3l | Its writer cannot see what is wrong | OPEN · bot · after CN3k, CN4a · S | Do: Try it…: read the manifest again, ask with the link given, show the targets or choices, or the fault (a script's with its line, where `edm-js` gives one), and the log's last 20 lines; add no row. It works for one that is off, after the same question as switching on. Where: `Connectors::try_link` in `connectors/registry.rs`; `options/pages/connectors/try_it.rs`. Test: `trying_downloads_nothing`, `a_bad_manifest_names_its_field`. Done when: CI passes and `python3 scripts/human-qa.py` does. |
| CN4 | A connector's answer becomes a download | OPEN · split · after CN3f | The steps below; only a person's own connectors use it so far |
| CN4a | An answer is not checked | OPEN · bot · after CN3d, CN2h · S | Do: turn a `resolve` answer into `Resolved::{Targets, Choices, Reading}`; refuse a `url` that is not http, https or ftp, a header with a line break, a script's target that `may_reach` refuses while it has a secret or cookies, more than 5,000 targets, `reading` from any but `edm.video`; names through `probe::sanitize`. Where: `crates/edm-core/src/connectors/resolved.rs`. Test: `a_file_address_is_refused`, `a_name_cannot_leave_its_folder`, `a_script_with_a_key_cannot_send_it_away`. Done when: CI passes. |
| CN4b | A row's link is not sent to its connector | OPEN · bot · after CN4a · M | Do: at the top of `fetch_reporting`, before the torrent test, ask `route`; one target is fetched under the row's own ID with its headers and `audio_track_url`; `connector.progress` shows as the row's words; Pause sends `connector.cancel`. Resolve again when the row resumes: such links expire. Where: `crates/edm-core/src/download/fetch.rs`, `connectors/fetch.rs`. Test: `crates/edm-core/tests/connectors.rs`: `a_resolved_link_is_downloaded`, `a_resumed_one_is_resolved_again_and_keeps_its_bytes`, `no_connector_changes_nothing`. Done when: CI passes. |
| CN4c | Many targets are not rows of their own | OPEN · bot · after CN4b · M | Do: more than one target adds the others beside the first, in its queue and folder, as a playlist's videos are added; each keeps the source link and its place among the targets, so it can be resolved again. Where: `connectors/fetch.rs`, `crates/edm-core/src/queue/runner/finish.rs`; the playlist's way in `crates/edm-shell/src/app/lookups.rs`. Test: `three_targets_are_three_rows`, `resuming_the_third_fetches_the_third`. Done when: CI passes. |
| CN4d | A row does not wait for its connector | OPEN · bot · after CN4b · M | Do: `Entry::connector` and `needs_connector`; ask `plan_item_action` before a run; switching a connector on lets those rows go on, as `paused_by_schedule` does. Where: `crates/edm-core/src/queue.rs`, `queue/runner.rs`, `queue/queues.rs`. Test: `off_pauses_and_on_goes_on`, `one_a_person_paused_stays_paused`, `an_old_queue_file_reads_the_same` (a file without the fields is written back without them). Done when: CI passes. |
| CN4e | Add URL does not show a connector's choices | OPEN · bot · after CN4b · M | Do: show `choices` where a video's qualities stand; ask once the typing stops for 400 ms, not on each key; say which connector takes the link. Where: `crates/edm-shell/src/app/lookups.rs`, `crates/edm-desktop-base/src/view/add_url.rs`, `crates/edm-gpui/src/dialogs/addurl.rs`. Test: a window test, `a_connectors_choices_are_offered`. Done when: CI passes and `python3 scripts/human-qa.py` does. |
| CN4f | No guide for writing one | OPEN · bot · after CN4c, CN3l · S | Do: `docs/connectors.md`: first "A connector anyone can write", one page, for a person who has written one small script; a script; then every field, programs, the staying form and the TorBox example; with the warning that a program is not sandboxed. The example stays text in the guide; nothing of TorBox ships. Where: that file; a link in `docs/user-guide.md`. Test: `the_guides_manifests_are_valid` in `edm-connector` reads each manifest and the script's header out of the guide. Done when: CI passes. |
| CN10 | A person's own connectors go out | OPEN · split · after CN4e, CN4f | The steps below. Released before anything is moved out of the core |
| CN10a | Nobody knows what connectors cost EDM | OPEN · bot · after CN3l, CN4c, CN4d, CN4e · S | Do: take "First" again but for video and torrents, with no connector and with one script on and unused; at rest nothing of a connector runs. Where: `scripts/ui-bench.py`, `scripts/memory-check.py`, `scripts/binary-size.py`; the numbers in `docs/current.md`. Test: `nothing_runs_until_it_is_needed` in `crates/edm-core/tests/connectors.rs`. Done when: the numbers are written and every limit holds; one that does not is shown to the maintainer before CN10b. |
| CN10b | The page is behind a switch and the contract does not know it | OPEN · person · after CN10a, CN4f · S | Do: with the maintainer's word, change row B43 (seven pages) and add rows for: one made, one added, what switching on asks, one switched off and its rows waiting, one removed; then take `EDM_CONNECTORS` out. Where: `docs/behaviour-contract.md`, `docs/current.md`, `docs/how-it-works.md` (the programs EDM starts), `docs/user-guide.md`, `CHANGELOG.md`; `edm_core::env`'s table. Test: `python3 scripts/contract-coverage.py`. Done when: the maintainer said yes in words, and CI and `./scripts/verify.sh --qa` pass. |
| CN10c | It is not decided whether video and torrents move out | OPEN · person · after CN10b · S | Do: once a release with CN10b is out, give the maintainer CN10a's numbers, what people reported, and the costs under "Decided". Yes: CN5 to CN8 are open. No: delete CN5 to CN7 and CN8b to CN8e, and what this plan says of the built-in two; CN8a stays. Where: this file. Test: `python3 scripts/gaps-check.py`. Done when: the answer stands here with its date. |
| CN5 | Reading video pages is a connector | OPEN · split · after CN10c | The steps below; the reader in the core stays the default until CN5g |
| CN5a | Two files go round the provider | OPEN · bot · after CN10c · S | Do: add to `Provider` what `choices.rs` and `page_data.rs` call in `youtube` directly, and call it there. Where: `crates/edm-core/src/videopage/{provider,choices,page_data}.rs`. Test: the tests there are; `crates/edm-core/tests/seam_check.rs` if it lists the callers. Done when: `grep -rn 'youtube::' crates/edm-core/src/videopage` names only `provider.rs`, the playlist types and `framed`, and CI passes. |
| CN5b | The reader takes the core's own types | OPEN · bot · after CN5a · M | Do: the reader takes a plain `Ask` (address, quality, languages, H.264 first or not, sign-in, proxy, folder for kept players) in place of `&download::Options` and the core's switches (`sound_language`, `prefer_h264`, `env`); `provider.rs` fills it in. Where: `crates/edm-core/src/youtube.rs`, `youtube/*.rs`. Test: `youtube_cover.rs`, `youtube_format_match.rs` unchanged. Done when: outside `youtube/framed*` the reader names nothing of `edm-core` that is not from `edm-net`, `edm-media` or `edm-js`, and CI passes. |
| CN5c | Framed reading and framed fetching are one | OPEN · bot · after CN5b · M | Do: `keep_framed`, `pick_of`, `mark_reading`, `same_quality` go to the reader's side; `Framed`, `Pick`, `Playlist`, `PlaylistEntry` to `edm-connector` (`reading.rs`, serde types); fetching stays. Where: `crates/edm-core/src/youtube/framed.rs`, `crates/edm-connector/src/reading.rs`. Test: `youtube_framed.rs` unchanged. Done when: `framed/` names nothing of the reader but those types, and CI passes. |
| CN5d | No crate for the reader | OPEN · bot · after CN5c, CN2f · M | Do: move the reader to `crates/edm-connector-video` (a library; may depend on `edm-connector`, `edm-net`, `edm-js`, `edm-media`; no window). The core's `YouTube` provider calls the library for now, so `edm-core` may depend on it until CN5g. What tells an address for a video page (`video_id`, `playlist_address`, `is_list`, `list_beside_video`) stays in the core. Where: that crate, `tooling/xtask/src/layers.rs`. Test: the reader's own tests move with it. Done when: CI passes, with no test lost (count them before and after). |
| CN5e | The reader is no program | OPEN · bot · after CN5d, CN3c · M | Do: `src/main.rs`: `hello` (sets the network as EDM's), `resolve` answering `reading` or a playlist, `connector.cancel`; its `manifest.json` (`edm.video`, `max_inflight` 4, `wants` cookies). It ends when its input does. Where: `crates/edm-connector-video/`. Test: `tests/program.rs`: `it_reads_the_kept_page` against the local server the `youtube_cover.rs` tests use; `it_goes_through_the_proxy_given`. Done when: CI passes. |
| CN5f | EDM's program does not run it | OPEN · bot · after CN5e · S | Do: `--connector ID`, read first of all, before any setting, window or lock: it calls the connector's `run()` and ends with it; a name EDM does not have ends with 2. The registry starts EDM's own program so, taken from `current_exe`, and ends it after 60 s idle. The connector's `main.rs` is for tests and is not packaged. Where: `crates/edm-desktop-base/src/run/modes.rs` (`Mode::Connector`, beside `Mode::Warm`), its `Cargo.toml`, `tooling/xtask/src/layers.rs`, `crates/edm-core/src/connectors/command.rs`. Test: `connector_is_read_first` in `run/modes/tests.rs`; `an_idle_one_is_ended` (paused clock); `scripts/smoke.py` asks the built program for `hello`. Done when: CI passes and the limits of "First" hold. |
| CN5g | The core still reads pages itself | OPEN · bot · after CN5f, CN4d · M | Do: the provider asks `edm.video` through the registry; Android uses the library through `connectors::set_linked`, called in `edm-android`; send the served player clients and take back an unsolved player's name in messages of their own; drop the core's dependency on the reader, on a computer. Where: `videopage/provider.rs`, `crates/edm-core/src/connectors/linked.rs`, `crates/edm-shell/src/host/served.rs`, `app/update.rs`. Test: `off_says_so_in_words`; `youtube_cover.rs` through the program. Done when: CI, `python3 scripts/youtube-check.py` and `python3 scripts/human-qa.py` pass, and reading a page takes no more than 200 ms longer than before (say both times). |
| CN5h | Android is not checked | OPEN · bot · after CN5g · S | Do: on the emulator, add a video page and a plain file; look that Options does not offer to add a connector. Check what Android's own documentation says of running programs from an app's folder, and correct "Decided". Where: `scripts/android-emulator-check.sh`. Test: that script. Done when: it passes. |
| CN5i | The core reads other sites' pages itself | OPEN · bot · after CN5g · M | Do: move `pagemedia` to `edm-connector-video`; where an address turned out to be a page, the core asks `edm.video` with `page: true` and gets `targets` (the media, the title as its name) and, for Add URL, `card` (title, picture address); it fetches both itself. With `edm.video` off a page is what it is today when it carries no media. Where: `crates/edm-core/src/{pagemedia.rs,download/fetch.rs,videopage/choices.rs}`, `crates/edm-connector-video/src/pagemedia.rs`, `connectors/resolved.rs`. Test: `pagemedia`'s own tests move with it (count them before and after); `off_a_page_is_a_page`. Done when: CI passes and `python3 scripts/sites-check.py` finds what it found before. |
| CN6 | A connector can run a download itself | OPEN · split · after CN10c | The steps below; torrents still run in the core |
| CN6a | The core holds the torrent session itself | OPEN · bot · after CN10c · M | Do: a trait `Engine` with exactly what `torrent.rs`, `run.rs` and `follow.rs` call on `Session` and `Torrent` ("Where the code is joined today"), and one implementation on `edm-torrent`. Where: `crates/edm-core/src/torrent/engine.rs`, `torrent.rs`, `torrent/{run,follow}.rs`. Test: every `torrent*.rs` test unchanged. Done when: `edm_torrent::{Session, Torrent}` are named by `engine.rs` alone, and CI passes. |
| CN6b | The stand-in connector has no engine | OPEN · bot · after CN3b, CN10c · S | Do: `engine.start` writes a small file into `dir` with `engine.status` as it goes; pause, resume, remove, `only`; by a word in the link it ends halfway. Where: `crates/edm-test-support/`. Test: its own `it_runs_pauses_and_goes_on`. Done when: CI passes. |
| CN6c | The engine's messages have no caller | OPEN · bot · after CN6a, CN6b, CN3d · M | Do: `Engine` a second time, over a connector: `engine.*` requests, `engine.status` to the row by its `row`; no status for 30 s fails the row in words; a process that ends fails its rows as "try again", which start again from the staged bytes. Where: `crates/edm-core/src/torrent/remote.rs`, `connectors/registry.rs`. Test: `crates/edm-core/tests/connectors.rs`: `two_rows_do_not_mix`, `ended_halfway_it_goes_on_from_its_bytes`. Done when: CI passes. |
| CN6d | Another's engine cannot be used | OPEN · bot · after CN6c, CN4b · M | Do: a link routed to a connector whose modes hold `engine` and not `resolve` runs through it: `Update::Files` and `Update::Swarm` filled from its messages, the finished files placed by the core. The connector may write in `dir` alone: a file it names outside it is refused. Where: `crates/edm-core/src/download/fetch.rs`, `connectors/fetch.rs`. Test: `a_file_outside_its_folder_is_refused`, `it_is_placed_as_any_download`. Done when: CI passes. |
| CN7 | Torrents are a connector | OPEN · split · after CN6c | The steps below; the core's own session stays the default until CN7d |
| CN7a | The torrent engine is no program | OPEN · bot · after CN6c · M | Do: `crates/edm-connector-torrent` (a library and `main.rs`) on `edm-torrent`: the `engine.*` requests, all rows in one process, each with a session as today; its manifest (`edm.torrent`, scheme `magnet`, extension `torrent`). It obeys `network`: with a proxy or Only through set, nothing listens and nothing goes round it, as `download_torrent` does now. Where: that crate, `tooling/xtask/src/layers.rs`. Test: `tests/program.rs`: two of them fetch from one another on this computer; `through_a_proxy_it_does_not_listen`. Done when: CI passes. |
| CN7b | Reading a `.torrent` needs the engine's crate | OPEN · bot · after CN7a · S | Do: `metainfo` (names, files, trackers, hash) is what the core needs before a row runs; ask the connector for it, or keep a small reader of the core's own if one is in the tree already. Take the first unless a window waits on it. Where: `crates/edm-core/src/torrent/{run,trackers}.rs`. Test: `torrent_names.rs`, `torrent_features.rs` unchanged. Done when: `edm_torrent::` is named by `torrent/engine.rs` alone, and CI passes. |
| CN7c | EDM's program does not run it | OPEN · bot · after CN7a, CN5f · S | Do: `--connector edm.torrent`; it is not idle while a row downloads or shares. Where: `crates/edm-desktop-base/src/run/modes.rs`, its `Cargo.toml`, `layers.rs`. Test: `a_sharing_one_is_not_ended`; `scripts/smoke.py` asks it for `hello`. On Windows `firewall.rs` still names the program that listens. Done when: CI passes and the limits of "First" hold. |
| CN7d | The core still holds the torrent engine | OPEN · bot · after CN7b, CN7c, CN4d · M | Do: `edm.torrent` is used by default; Android links the library (`connectors::set_linked`); `edm-core` no longer depends on `edm-torrent` on a computer. A torrent begun by the release before goes on from its staged bytes. Where: `crates/edm-core/{Cargo.toml,src/torrent.rs}`, `crates/edm-android/`, `layers.rs`. Test: every `torrent*.rs` test through the program; `a_row_from_the_last_release_goes_on` (its `queue.json` and parts kept as a fixture). Done when: CI, the ignored torrent tests and `python3 scripts/human-qa.py` pass, and rows B91 and B113 of the contract hold. |
| CN8 | The browser, the sizes and the papers | OPEN · split · after CN7d | The steps below |
| CN8a | The extension does not know what connectors take | OPEN · bot · after CN10c · M | Do: `CatchRules` gets `link_schemes` and `link_extensions`, optional, filled from the connectors that are on; without them the extension does as now. `PROTOCOL_VERSION` stays 2. A person's connector adds a scheme or an extension only; pages it names by domain are not watched. Where: `crates/edm-protocol/src/catching.rs`, the place in `crates/edm-shell/src/host.rs` that answers `settings.get`. Test: `an_old_reply_still_reads`, `an_old_extension_still_reads_it`. Done when: CI passes. |
| CN8b | The extension takes magnets whatever is on | OPEN · bot · after CN8a · M | Do: leave a magnet or `.torrent` click to the browser while nothing that is on takes it; hide the video panel on YouTube while `edm.video` is off. Where: `crates/edm-catcher/src/web/page/clicks.rs` (`magnet_click`), `decide/{menu,media_panel}.rs`. Test: in `edm-catcher`: `a_magnet_is_left_when_nothing_takes_it`, `without_the_field_it_is_taken`. Done when: CI passes and the extension check in Edge does. |
| CN8c | Settings of the two connectors stand in two places | OPEN · bot · after CN7d · S | Do: BitTorrent's settings stay in `settings.json` and on their page; the Connectors page's Configure for `edm.torrent` goes to that page. With the connector off that page says so at its top. Where: `options/pages/{connectors,torrents}.rs`. Test: `configure_goes_to_bittorrent`. Done when: CI passes. |
| CN8d | Nobody knows what it costs | OPEN · bot · after CN7d · S | Do: compare with CN9a's numbers, every line of the table in "First": the installed size of each package, memory at rest and with one torrent, the time from Add to a video's qualities. EDM at rest must run no connector. Where: `scripts/binary-size.py`, `scripts/memory-check.py`; the numbers in `docs/current.md`. Test: CN10a's `nothing_runs_until_it_is_needed`, now with the built-in two. Done when: the numbers are written, and every limit holds; one that does not is shown to the maintainer before CN8e. |
| CN8e | The contract does not know the built-in two | OPEN · person · after CN8b, CN8c, CN8d · S | Do: with the maintainer's word, add rows for `edm.video` and `edm.torrent`: each on at first, switched off, its rows waiting. Where: `docs/behaviour-contract.md`, `docs/current.md`, `docs/how-it-works.md` (the programs EDM starts), `docs/user-guide.md`, `CHANGELOG.md`. Test: `python3 scripts/contract-coverage.py`. Done when: the maintainer said yes in words, and CI and `./scripts/verify.sh --qa` pass. |

## Next release: EDM that lasts

The maintainer, 2026-12-24, of the roadmap for a future-proof EDM: "add all in docs/gaps.md for next
release", except "Easy to trust and install". It stands here at the maintainer's word, though not
every row is a defect found by running. It comes after the connectors above, but FP1 is first of all:
nothing ships from a red branch.

**Not in it**: signing for Windows, the package managers, Edge Add-ons (G6 stays as it is) and
the reading of translations.

**Already rows above**, not written twice: G4 (GPUI 0.3.16), G5 (Enter on Android), G7 (the side
panel's switch), CN9a, CN9b, CN9e and CN9f (speed, size, rest), CN9d (clicks), CN8d (what connectors
cost).

**Each release, the same five:**

1. Every scheduled job is green, or its reason is a row here. One that can never pass is taken out.
2. One measured number is better than in the last release: start, memory, size or processor time.
3. One everyday task takes a click or a question less (CN9d's table).
4. One outside risk is smaller: a patch, a dependency, a value only a new build can change.
5. It goes out everywhere, and the numbers are measured again.

| #   | Gap | Status | How it closes |
|-----|-----|--------|---------------|
| FP1 | The next release's branch, `cn9-speed-and-size`, fails its Desktop run (51580039897, commit `869254ec`, 2026-12-24) and its plan is told two ways | OPEN · split | The steps below |
| FP1a | 64 tests fail in Coverage (Linux); those read say "`own_program` is not built", while the plain Linux tests do not fail this way | OPEN · bot · S | Do: find why the example is not at `target/llvm-cov-target/debug/examples/own_program` under `cargo llvm-cov`, and have the Coverage job build it there before the tests; do not skip the tests. Where: the Coverage job in `.github/workflows/desktop.yml`; `connectors` in `crates/edm-core/tests/common/mod.rs`. Test: `nothing_runs_until_it_is_needed` and the torrent tests, in that job. Done when: Coverage (Linux) is green with its floor unchanged. |
| FP1b | Tests of the Options window fail on Windows (16) and Linux (4), and pass on macOS; those read time out waiting for a line ("Video quality", "First site") while the Connectors page is on screen | OPEN · bot · M | Do: find the cause first (not known; the pages changed in `da63132b`, where settings went under their connector), then mend the window or the test, whichever is wrong; no longer wait in place of a cause. Where: `crates/edm-gpui/src/window_tests/options.rs`, `window_tests/options/connectors.rs`, `crates/edm-gpui/src/harness.rs`. Test: `a_sound_language_picked_in_options_is_kept` and `a_bad_manifest_names_its_field`. Done when: Tests are green on all three systems. |
| FP1c | This file differs on the two branches, and they conflict: here CN2 to CN8 stand as not begun; on `cn9-speed-and-size` most of their rows are done and gone | PARTIAL · person · after FP1a, FP1b · S | Done: the maintainer's answer, both ship as connectors in this release (2026-12-24, written in "Next release: connectors"). Left: Do: merge the branches; keep that branch's connector rows and the answer, and keep G7 and this whole section from here. Not before CN8d's numbers are inside the limits of "First". Where: this file, `docs/current.md`. Test: `python3 scripts/gaps-check.py`. Done when: the branches are merged and the check passes. |
| FP2 | A change at YouTube can go unseen, and part of its mending needs a new build | OPEN · split | The steps below |
| FP2a | The weekly YouTube job has checked nothing in three runs (2026-12-07, 12-14, 12-21): YouTube's bot check turned GitHub's address away for all four videos | OPEN · person · S | Do: read the same four videos from a home connection each week and before each release, and write that into the release steps; take the schedule out of the job and keep its run by hand. No runner of our own on GitHub: the repository is public, and a stranger's pull request could run on it. Where: `docs/RELEASING.md`, `.github/workflows/youtube-check.yml`. Test: `EDM_FETCH_FIRST=1 cargo run --release -p edm-core --example youtube_read -- <the four addresses>` at home, each line `OK`. Done when: one such run is written down with its date, and no scheduled job is red for the bot check. |
| FP2b | The browser name EDM asks YouTube's pages with, and the web client's version used where a page tells none, are fixed in the program; the served rules replace only the player's clients | OPEN · bot · after FP1c · S | Do: two optional fields in `YoutubeRules`, `page_agent` and `web_version`; absent or empty, EDM's own are used, so older rules and older EDMs go on as now. Where: `crates/edm-protocol/src/rules.rs`, `crates/edm-shell/src/host/served.rs`, and `PAGE_AGENT` and `WEB_CLIENT_VERSION` in `youtube.rs` (`crates/edm-core/src/`, or `crates/edm-connector-video/src/` once that branch is in; there the values must reach the connector's process). Test: `the_served_rules_name_the_page_agent_and_the_web_version` in `crates/edm-shell/src/host/served/tests.rs`, with rules that name them and rules that do not. Done when: the test passes and so does `cargo xtask test --profile ci`. |
| FP3 | Every GPUI upgrade means fitting EDM's patches again: three files of about 1,900 lines (`vendor/patches/gpui-pre-linux.patch`, `gpui-pre-windows.patch`, `gpui-pre-wgpu.patch`) | OPEN · person · M | After G4, so that what is offered fits the newest GPUI. Do: for each `dm(…)` topic say here whether upstream has it, would want it, or it is EDM's alone; drop the first kind, and offer the second kind one topic at a time, smallest first. Sending each is the maintainer's: it is public and under their name. Done when: every topic has its answer, and those that fit upstream are sent. |
| FP4 | Nothing holds EDM to opening the files of every released version, and what stays the same from 1.0 is not written | OPEN · split | The steps below |
| FP4a | The tests of old files use a few fields written by hand, not files a released EDM saved | OPEN · bot · after FP1c · M | Do: with the released desktop builds from 0.10.4 on, each in an empty home, save `queue.json` with its journal, `settings.json`, a backup and a half-done download's plan; made-up addresses only, no name, folder or secret of a person. Keep them by version and open each with today's code. Where: `crates/edm-shell/tests/fixtures/released/<version>/`, a new `crates/edm-shell/tests/released_files.rs`; one line in `docs/RELEASING.md` to add each new release's. Test: `files_of_every_released_version_still_open`: every row, setting and finished piece is there. Done when: the test passes and so does `cargo xtask test --profile ci`. |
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
