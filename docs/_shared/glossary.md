# Glossary

What the code's words mean, and the name to use.

The code names some things several ways. This says what each word means, and which name is
the one to use in new code. The names in the right-hand column are the ones in the code
.

### The list

| Word | What it is | In the code |
|------|------------|-------------|
| **download** | One file EDM is fetching or has fetched, as a person thinks of it. | The word for the person: menus, docs, messages. |
| **row** | The same thing as the list stores it: one download's address, state, progress, folder and options. | `edm_core::Entry` (`queue/mod.rs`, "One row"). Code says "row" for an `Entry`; prefer it in new code over "entry" or "item". |
| **id** | A row's number, stable for as long as the list keeps the row. | `edm_core::Id` (`u64`). |
| **the list** / **the queue** | Every row EDM knows, and the runner that starts them. | `edm_core::DownloadList` (`queue.rs`, "A queue of downloads"): one per program, cheap to clone. |
| **a queue** (named) | A line rows wait in to be started later: "Main queue", "Recheck queue", or one a person makes. | A row's `queue: String` field; the Scheduler's queues. Not the `DownloadList`. |
| **place** | An entry in the side panel: All, a kind, a person's category, Unfinished, Finished, a named queue. A filter over the one list. | `edm_shell::app::places::Place`. |
| **state** | Where a row has got to: Queued, Running, Paused, Completed, Failed (with its reason), Cancelled. | `edm_core::State`. "Settled" means Completed, Failed or Cancelled. |

### One download, inside the engine

| Word | What it is | In the code |
|------|------------|-------------|
| **probe** | The first request: what the server says of the file (its size, name, whether it takes ranges). | `probe::Probe` (`edm-core/src/probe.rs`). |
| **job** | The shared state of one download while it runs: its plan, ranges, files and connections. | `download::Job` (`download/mod.rs`, "Shared state for one download"). |
| **range** / **segment** | One stretch of a file's bytes, both ends included, fetched by one connection at a time. A range can be split while it runs. | `edm_core::Segment` (`plan.rs`). "Range" is the word in comments and docs; `Segment` is the type. |
| **ledger** | How much of a range is safely on disk, written after the bytes it speaks for. | `done-NNNN` files beside the plan. |
| **seam** | Where one range ends and the next begins; its bytes are fetched again and compared. | `assemble::check_seams`. |
| **staged file** | The file a ranged download writes every range into, at its own offset, before it is moved into place. | `Job::staged()`. |
| **part** | A file of its own for one piece of a stream or FTP download, named only when whole; also a cut of a video (a **span**: "from 1:30 to 2:05"). | `part_path` (`part-NNNN`); `clip::Span` for the cut. |
| **piece** | One request of a stream: an HLS segment, a DASH media piece, or a ranged slice of a one-file track. | `stream::Part` (HLS), `edm_core::dash::Piece` (DASH). |
| **stream** | A video or sound served as a playlist of pieces (HLS, DASH) rather than one file. | `edm-core/src/stream.rs`, `edm_core::dash`. |
| **control** | What lets a running download be paused or cancelled from outside. | `edm_core::Control`. |
| **limiter** | The speed limit, shared by every connection it covers. | `edm_core::Limiter` (the engine's); `edm_gpui::limiter::Limiter` is the Speed limiter window. |
| **by range** | A ranged download whose folder is on another drive than its staging: each range goes in a file of its own (`range-NNNN`), joined into the finished file, where on one drive every range is written into the one staged file. | `Job::by_range`, `stage_by_range`, `range_path` (`download/files.rs`). |
| **span** (of a range) | How many bytes of the file a range holds; a range's own file can hold more (an attempt that ended past where a split later cut it), which the join leaves out. | `Segment::span()`; `join_parts`' `spans`. |
| **lead** / **overlap** | The few bytes before a range, fetched with it and compared with the end of the range before, to catch a server that sends the wrong place under the right label. | `Job::overlaps`, `LEAD_BYTES` (`assemble.rs`). |
| **join** | Putting a finished download's parts or ranges together as the one file: a rename where it can, a copy where it must. | `assemble::join_parts`, `copy_parts_blocking`. |
| **finish** | Everything after the last byte: checks, the name and folder it is given, the join, the digest, the staging folder emptied. | `assemble::finish`; its stages in `finish_trace` (`EDM_FINISH_TRACE`). |
| **heavy work** | Work that grows with a file's length and costs the computer, not the network (a digest, a join), run a few at a time. | `crate::heavy::run`. |
| **turns** | How a download's connections ask a server that has gone away: one at a time, evenly, so it is asked about ten times a second, not hundreds. | `retry::Together`. |
| **note** | A line a download puts on its row while it runs ("checked beside…"), in every language. | `Update::Note`, `edm_core::NOTES` (`download/mod.rs`). |
| **digest** / **checksum** | A file's hash, typed in, given by the browser, named by the server's answer (`Repr-Digest`, `Digest`, `Content-MD5`) or found in a file beside it (a **sidecar**), checked once the file is whole. | `edm_core::Checksum` (`checksum.rs`, `from_headers`); `download/sidecar.rs`. |
| **mirror** | Another place the same file can be fetched from (a Metalink lists them); its ranges are shared out between them where they agree. | `metalink::Metalink`, `download/mirrors.rs`. |
| **second path** | A second network (a phone's connection, a second Wi-Fi) that every other connection of a ranged download goes out on. | `edm_core::second_path` (one file for each system). |
| **live** | A stream with no end (a live HLS or DASH playlist), recorded until its server or the person stops it. | `download/dash_live.rs`, `download/hls/`. |
| **torrent** / **swarm** | A BitTorrent download, and the peers it is fetched from. | `edm_core::torrent` (`Swarm`, `TorrentOptions`). |
| **sign-in** | A site's cookies the browser handed over with one download, sent with that download alone; or a `cookies.txt` a person chose. | `cookies::SignIn`, `edm_core::cookies`. |
| **category** / **kind** | What a finished file is (Video, Music, Documents, Compressed, Programs, or a person's own), which decides its folder. "Kind" is the side panel's word for the built-in ones. | `edm_core::Category`, `Categories`, `category::Custom`. |
| **heap give-back** | At rest, the memory EDM has freed handed back to the system (macOS and Linux). | `edm_core::heap::give_back`. |

### Around the engine

| Word | What it is | In the code |
|------|------------|-------------|
| **backend** | What a window or `--headless` holds: the queue, the settings in force, and the problems no row carries. | `edm_shell::app::backend::Backend`. |
| **session** | What one run of a window remembers that is not saved: When done, what was said, the watched folder's state. | `edm_shell::app::session::Session`. |
| **presentation** | Whatever shows EDM to a person: the GPUI window, or the loop of `--headless`. | `edm-gpui`, `edm-desktop-base/src/run/headless.rs`. |
| **host** (browser's) | The small program a browser starts to hand a download to EDM (native messaging). | `edm_shell::host`. |
| **host** (address's) | The server's name in an address: `example.com`. | `edm_core::host_of`. |
| **host** (JavaScript's) | Was the computer's JavaScript engine, run for YouTube's checks; EDM now runs its own interpreter in process. | `edm-js`, `edm_core::javascript`. |
| **reference A**, **reference B** | The download managers EDM is measured against. Never named in code, comments or docs. | `bench/`, `docs/engine-local/` (git-ignored). |

### Video pages

| Word | What it is | In the code |
|------|------------|-------------|
| **reading** | What EDM learns of a video page before it downloads it: its title, its streams, the quality chosen, as JSON the downloader reads. | `edm_core::youtube::read`, `videopage` (`fetch.rs`, `choices.rs`). |
| **panel** | The browser's "Download video" list of a page's qualities. | `videopage::choices`; the extension's side. |
| **player client** | Who EDM says it is when it asks YouTube's player for a video's streams: its own TV client, or one the served rules name, asked in turn. | `youtube::PlayerClient`, `player_clients`. |
| **player script** / **checks** | YouTube's JavaScript, and the `n` value and signature its addresses carry, which EDM answers by running the part of the script that answers them. | `youtube/player.rs`, `youtube::solve`, `edm_core::javascript` (`edm-js`). |
| **unsolved player** | A player script whose checks EDM could not answer this run: noted by its id, and the window asks for fresh rules. | `youtube::unsolved_players`, `take_unsolved_player`. |
| **remux** / **mux** | Putting a picture and a sound (or a stream's pieces) into one file without re-encoding: MP4, Matroska/WebM, MPEG-TS. | `mp4mux`, `mkvmux`, `tsmux`. |
| **clip** / **span** (of a video) | A cut of a video from one time to another. | `edm_core::clip` (`clip::Span`). |

### The window, the browser and the rules

| Word | What it is | In the code |
|------|------------|-------------|
| **settings** | What a person chose in Options, saved in EDM's home. | `edm_shell::settings::Settings`. Not `edm_core::download::Options`, which is how one download is carried out, nor `edm_gpui::options::Options`, the Options window. |
| **home** | EDM's own folder: the settings, the list, the inbox, served rules. | `edm_shell::settings::home()`. |
| **inbox** | The folder the browser's host drops a handed-over download in, for the window to take up. | `edm_shell::host::inbox`. |
| **hand-off** | A download the browser hands to EDM, and where it goes: a waiting row, the same click dropped, added, or asked about. | `edm_shell::app::handoff`, `Session::next_handed`. |
| **hello** | The first thing the extension and the app say to each other: versions, settings, the served rules. | `edm_protocol::Hello`, `Request`, `Reply`. |
| **served rules** / **site rules** | `rules.json`: the sites' rules and YouTube's clients the app hands the extension and the engine, newer ones fetched with the update check, so a site's fix needs no new release. | `edm_protocol::Rules`, `edm_shell::host::served`, `update::fetch_rules`. |
| **update check** | The weekly look for a newer EDM (and newer rules), where a person allows it. | `edm_shell::app::update` (`check`, `weekly`, `fresh_rules`). |
| **watched folder** | A folder EDM looks in for saved links, each added and then moved into `done`. | `edm_shell::app::watch` (`Watched`). |
| **control port** | JSON lines over 127.0.0.1 that let a test or an AI assistant drive the window; off unless asked for. | `edm_desktop_base::control`, `edm_shell::app::control_api`. |
| **schedule** / **Scheduler** | When a queue may run, and the window that edits it. | `edm_core::Schedule` (`schedule.rs`); `edm_desktop_base::scheduler`. |
| **quota** / **download limits** | No more than so many megabytes every so many hours. | `quota::Allowance`, `Meter`. |
| **secret store** | Where passwords and sign-ins are kept: the system's (Credential Manager, Keychain, Secret Service), under a key. | `edm_core::secretstore`. |
| **backup** | File › Back up EDM…'s one `.dmbackup` file of the settings and the list, the sign-ins sealed with a passphrase; File › Restore… puts it back. | `edm_shell::backup`, `edm_core::secretstore::passphrase`, `DownloadList::adopt`; `edm_gpui::dialogs::backup`. |
| **Mark of the Web** | Where a file came from, written beside it on Windows so SmartScreen treats it as downloaded. | `edm_core::motw`. |
| **contract row** | One line of `docs/behaviour-contract.md`: what a person does and what then happens, fixed until the maintainer approves a change. | `docs/behaviour-contract.md`; checked by `scripts/human-qa.py`. |
| **gaps row** | One line of the work list, by its number or letter and number (175, Y3, A21). | `docs/gaps.md`. |
