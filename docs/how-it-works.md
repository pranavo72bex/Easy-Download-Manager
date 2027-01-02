# How EDM works

The technical overview: how the app and the extension fit together, how
EDM is measured, and how to build it. To install EDM, see the
[README](../README.md).

A download manager in the classic desktop shape: a desktop app that does the
downloading, and a browser extension that catches downloads and hands them
to it. Both are Rust — the app natively, the extension compiled to
WebAssembly.

Where each part of the engine lives, and the layers the app is built in, is in
this page; what is built and
what EDM does now is in [current.md](current.md); how each part is tested is in
[testing.md](testing.md).

EDM splits a file across several connections, resumes what was interrupted,
keeps a queue, and takes the downloads you start by clicking a link — the
things a download manager is used for.

```
  a click on a link in the browser
        │
        ▼
  the extension: is it a file type the app catches?    (no: the browser keeps it)
        │  native messaging: download.start {url, referrer}
        ▼
  EDM, the app: can it fetch this itself?               (no: the browser keeps it)
        │
        ├── probe: how big, can it resume?
        ├── split into ranges, fetch them all at once
        └── join, sort into its folder, show it in the queue
```

Works with Chrome, Edge, Brave, Vivaldi, Opera and Firefox, on Windows, macOS
and Linux. With no app installed the extension does nothing a browser would notice:
every download stays with the browser.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="The EDM window: a menu bar with a search box, a toolbar of Add URL, Resume, Stop and the rest, a category tree, and the downloads as a table with Name, Size, Status, Time left, Speed and Date" src="screenshot.png">
</picture>

<sub>The GPUI window on macOS, light or dark as Options › General ›
Theme says: one file finished, one in flight, one waiting for the Main
queue, one whose link no longer works. Pictured by the system from the real
window, against a queue the engine really was serving from a server on
127.0.0.1 — the sizes, speeds and states are its, not a mock-up's.
`python3 scripts/readme-shots.py` takes them again.</sub>

### How the window is built and held

The window has menus, a toolbar, a category tree, columns, a row menu, and
its dialogs: Add URL, Download details, the small progress window, Download complete, Properties, Add numbered series, Files on a
site, Scheduler, Speed limiter, Options. It is held together like this:

- **A command registry** (`edm_shell::app::commands`: each command's name,
  label and keys; the GPUI window's menus in `crates/edm-gpui/src/window/menus.rs`). The menus,
  the toolbar, the row menu, the keyboard and the control protocol all run
  the same named commands.
- **An application layer under the window** (`edm_shell::app`): what the window shows comes from it, and what a
  person asks for is done by it; the window draws and asks.
- **The window's thread does not wait on slow work.** What a handler asks
  for that can take long (a command on thousands of rows, a file moved to
  another disk, the Trash, Export) runs on one errand thread in the order
  asked (`edm_shell::app::errands`, `Backend::later`), and its answer is
  shown on the window's thread; the open and save panels are begun without
  a modal loop. `scripts/stress-check.py handlers` holds the window to an
  answer in under 100 ms throughout.
- **The whole window held to the behaviour contract**
  (`scripts/human-qa.py`, in a visible window, against the GPUI window as
  shipped), and the control port's checks (`scripts/app-check.py`). The
  window's own tests (`crates/edm-gpui/src/window_tests/`) open it in
  GPUI's test platform over a real queue and drive it through the control
  port's methods (`src/harness.rs`): menus, toolbar, row commands, dialogs
  and Options, each checked for what it does.
- **A control protocol** (`edm-desktop-base/src/run/control.rs`): `edm-gpui --control <port>` takes
  JSON lines on loopback with a private token, to list and run commands,
  add downloads, wait for the list to change (`queue.wait`), run a batch of up to 256 steps,
  read the window back and take screenshots. `--headless` runs EDM with no window at all, and
  `edm-gpui mcp` serves the same as tools to an AI client over the Model
  Context Protocol.
- **A server zoo with a ratchet**: 31 ways real
  servers behave — lying ranges, cut-off bodies, redirect loops, names only
  in a header — each with what EDM must do, held to a floor that only rises,
  with curl fetching the same files as a second opinion.
- **Never crash on outside input.** No `unwrap`, `expect` or `panic` in
  shipped code, enforced by clippy in every crate, and every reader of
  outside data fuzzed with random and hostile input — weekly at depth.
- **`cargo xtask layers`** holding the crates to their shape.

### Free, and it stays free

EDM costs nothing and needs nothing that costs money: no account, no server,
no subscription, no paid service behind it. It contains no analytics, no
crash reporting and no tracking — `cargo xtask privacy` fails the build if a
crate that reports anywhere appears, or if shipped code names any address
but the project's own release page (read only when you check for updates or
open Help). Building, testing and releasing use only free tools and GitHub's
free runners. The installers are not code-signed, because signing
certificates are sold; see [docs/RELEASING.md](RELEASING.md) for what
that means on first launch.

## Install

```sh
git clone https://github.com/pranavo72bex/Easy-Download-Manager
cd Easy-Download-Manager
make install
```

That builds and installs the desktop client, builds the extension (Rust to
WebAssembly — the wasm32 target and the matching `wasm-bindgen` CLI are
added if missing), and registers the client with every installed browser so
the extension can reach it. It then opens `chrome://extensions`, puts the
built folder on your clipboard, and prints the two clicks that remain —
*Developer mode* on, then *Load unpacked* and paste — because **no browser
lets a program install an extension**, not even with developer mode on.
Chrome took the `--load-extension` flag out of its release builds in version
137 for exactly this reason. That boundary is deliberate and it is a good
one: it is what stops any installer adding something that reads every page
you visit. A download manager whose extension is on the Web Store can get to
one click, because an installer may name a Store extension in a policy.

```sh
make register              # tell the browsers where EDM is (done by make install)
make register EXT_ID=<id>  # also allow a Chrome Web Store build's id
make doctor                # what is installed, what is missing
make uninstall             # all of it back out
```

The unpacked Chrome build's id is fixed by the public key in its manifest
(`fojpndfjodldkfbamkofdmnfedgjjejo`) and Firefox's by its manifest
(`easy-download-manager@pranavo72bex.github.io`), so registering needs no
id unless the extension came from a store. `make help` lists the rest. `PREFIX=/usr/local sudo make install`
installs system-wide instead of under `~/.local`.

### Or by hand

```sh
sh scripts/package.sh                         # dist/chrome, dist/firefox and their zips
cargo build --release -p edm-gpui
target/release/edm-gpui --register     # from a copy outside ~/Downloads on macOS
```

**Chrome, Edge, Brave, Vivaldi, Opera** — `chrome://extensions`, turn on
**Developer mode**, **Load unpacked** → `dist/chrome`.

**Firefox** — `about:debugging#/runtime/this-firefox`, **Load Temporary
Add-on** → `dist/firefox/manifest.json`. A temporary add-on is removed when
Firefox closes. People install the released extension from
[Firefox Add-ons](https://addons.mozilla.org/en-US/firefox/addon/dm-download-manager/).

On macOS the client must not be registered from `~/Downloads`, `~/Desktop`
or `~/Documents`: a browser is not allowed to run a program from those, and
the failure is silent — the host hangs in the loader and the extension
reports that EDM did not answer. `--register` refuses such a path and says
why. Install to `/Applications` (or `make install`) and register that copy.

## Using it

| | |
|---|---|
| **Click a download link** | If it is one of the file types EDM catches, the browser's download is paused, handed to EDM, and removed from the browser's list once EDM has it. EDM's window shows it. |
| **Right-click a link** | *Download link with EDM* — any link, whatever its type, and magnets. |
| **Right-click a video or audio** | *Download media with EDM*. A player that streams from a `blob:` address has no file to fetch; its page is handed over instead; EDM reads a YouTube page itself, and for any other site the extension's caught player requests are what is offered. |
| **Right-click a page** | *Download all links with EDM*: the page's links, in EDM's list to pick from. |
| **The toolbar button** | A popup: whether the EDM app answers, a switch for catching downloads, a switch for the "Download video" panel on this site, and **Open EDM**. It downloads nothing. |
| **No app** | A caught download stays with the browser as if EDM were not there. The menus and the button say, in a notification, that EDM isn't connected to this browser yet and to open EDM (again, if it is open), with `--register` for advanced users; the popup says the same and hides Open EDM. |
| **A link only the browser can fetch** | EDM asks the server once before it takes a download from the browser. A file behind a sign-in (whose cookies stay in the browser) is refused by EDM and the browser finishes it. |
| **Private windows** | Their downloads are left alone, so nothing from them lands in EDM's queue or history. |

## The desktop client

The app is all Rust, one crate per folder in `crates/`: `edm-core` is the
engine and has no idea a screen exists; `edm-net` is how it reaches a server (the HTTP client,
proxies, sign-ins, cookies, `Error`); `edm-media` is EDM's own media code (the muxers, the MP3
and GIF encoders, the decoders), files in and files out, which the engine calls; `edm-shell` is the settings, the
browser hand-off, startup and the application layer; `edm-desktop-base` is what
the program does that is not drawing (the control port, the command line,
MCP, the words); `edm-gpui` is the window, drawn with GPUI — no web view, no
Electron.

```sh
cargo run -p edm-gpui          # the window
cargo test --workspace        # the engine against a real HTTP server, a loopback BitTorrent
                              # swarm, and the window driven through its control port
cargo xtask package           # this system's .dmg, NSIS installer, .deb or AppImage
                              # (cargo packager, run in crates/edm-gpui for edm-gpui alone)
cargo xtask verify-release <folder>   # a downloaded release against its signed SHA256SUMS
```

The installers are not signed with a paid certificate, so the first launch
needs a nudge: on macOS, right-click the app and choose Open rather than
double-clicking, and on Windows tell SmartScreen to run it anyway. That is
Gatekeeper working as designed — see [RELEASING.md](RELEASING.md) for what
is signed and what a certificate would change. Each release carries the
list of crates it is built from (`crates.txt`) and the digests of its files,
signed by the project's key (`SHA256SUMS`, `SHA256SUMS.sig`); RELEASING.md's
"Checking a release" says how to check them and how to build the same bytes.

To have the browser hand downloads to it:

```sh
edm-gpui --register [<store extension id>]
```

On macOS the binary must not live in `~/Downloads`, `~/Desktop` or
`~/Documents` — a browser is not allowed to run a program from those, and the
failure is silent. Install to `/Applications` and register that;
`--register` refuses a binary in one of them and says why.

### What else the client does

| | |
|---|---|
| **Live streams** | A live HLS or DASH playlist is recorded as it plays, until it ends or Stop; the file is closed first and what was recorded kept |
| **Watched folder** | `app/watch.rs`: every five seconds a folder named in Options is read for links saved as `.url`, `.webloc`, text or `.torrent`, read as a drop is read; handled files move to its `done` folder |
| **Site rules** | `Settings::with_site_rule` gives a site's downloads a folder and a speed of their own at the moment a row is added, whatever the way in; what a person chose for one download stands |
| **Checking and naming** | Properties shows a finished file's SHA-256 (hashed on the app's runtime) and checks a pasted digest; Move/Rename of several files takes a `{n}`/`{name}` pattern |
| **Closing the window** | With a tray, closing hides the window and the queue keeps going. On Wayland a program cannot hide or unminimize its own window, so EDM minimizes it and keeps drawing; the task manager restores it |

Down the left is a rail of places, and each is a filter over the one list
rather than a list of its own — by state, or by the kind of file, with a count
beside each that is the same list counted once. Search narrows whichever place
you are in. Start All and Pause All are one command each rather than one per
row, so pausing forty downloads rewrites the queue once.

It is where the downloading happens — several connections per file, resume
from what is already on disk, a queue with a limit — and it keeps its own
settings rather than borrowing the browser's.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="settings-dark.png">
  <img alt="The Options dialog, in its tabs: General, Browser, Folders, Downloads, Advanced and Sign-ins" src="settings.png">
</picture>

| | |
|---|---|
| **Transfer** | Connections per file, files at once, and one speed ceiling shared by every connection of every download — the only kind of limit worth setting. |
| **Categories** | Finished files sorted into Videos, Audio, Documents and the rest, configurable per kind. |
| **Schedule** | A window in local time that may wrap past midnight, because "between 23:00 and 07:00" is the case people have. Outside it the queue stops and resumes from its part files later. A download paused on purpose stays paused. |
| **Proxy** | HTTP, HTTPS, SOCKS4 or SOCKS5, with credentials if it needs them. A proxy that cannot be built is reported rather than quietly bypassed. |
| **Checksums** | Paste a published SHA-256, SHA-512, SHA-1, MD5 or CRC-32 onto a row; with none pasted, a checksum file the server publishes beside the file (`name.sha256`, `SHA256SUMS` …) is fetched and used. A mismatch fails the download and removes the file — a file known to be wrong should not sit in the downloads folder looking like every other one. |
| **Mirrors** | Give it a `.meta4` or `.metalink` and it probes every mirror, drops any that disagree about the length, and hands each range its own mirror so all of them are working at once. The document's own checksum is used without being asked for. |
| **History** | Finished rows stay, with the time they finished, until you clear them. |
| **BitTorrent** | Paste a magnet or a `.torrent` and the client joins the swarm, fetches every piece, and reports on the same row as any other download — one speed ceiling covers both. The extension cannot do this at all: it has no sockets, so a magnet is a download only the app can take. With "Keep sharing a finished torrent" on (Options › Advanced, off by default), `torrent::keep_sharing` adds the torrent again, in a session of its own that listens for peers, over the files where they now are, and sends them until its ratio or its time is reached; `torrent::sharing` is what the row's status reads, and removing the row or deleting its file calls `stop_sharing`. That session never fetches: files that are no longer whole end the sharing. |

The browser extension hands downloads to it once the client has been
registered with `--register`.

### The system's programs

The few programs of the system's own that EDM starts, each behind one named function in its
crate's `platform` module, and why each is a program and not a call. EDM itself (the
native host starting the window, Safari's relay starting the host, its two connectors, which are
EDM's own program with `--connector`), a program a person names (run when the queue is done or on a
finished file, Open with's application, a connector of their own that is switched on: Python 3 or
Node.js for its `.py` or `.js`, `connectors.md`) and a test's stand-in are
not in this list.

| Program | System | Function | What for | Why a program |
|---|---|---|---|---|
| `reg.exe` `export`/`import` | Windows | `edm_shell::platform::programs::reg_exe` | the `.reg` copy of another program's magnet or `.torrent` key | only `reg.exe` writes and reads the whole `.reg` format; the rest of the registry is the API's (`edm_shell::registry`) |
| `/bin/ps -o comm= -p` | macOS, Linux | `edm_shell::platform::programs::process_name` | the browser that started the native host | no portable call names another process's program; Windows reads its process list |
| EDM's setup `/S /R` | Windows | `edm_shell::platform::programs::run_setup` | an update kept for the next start | the setup is what installs EDM; run only with the digest the signed manifest gave |
| `hdiutil attach`, `detach`; `ditto`; `codesign --verify` | macOS | `edm_shell::platform::programs::app_from_image` | the newer EDM.app out of its disk image, for an update in the background | macOS has no call for a disk image; `ditto` keeps the signature, which `codesign` then checks; the image is read only with the digest the signed manifest gave |
| `/usr/bin/open -a … --args --desktop [--hidden]` | macOS | `edm_shell::platform::programs::open_app` | EDM's window from Safari's sandbox | it opens the app outside the sandbox, as a click does |
| `open`, `open -R`; `explorer`; `xdg-open`, `gio open`, `kde-open`, `kde-open5`, `exo-open` | macOS; Windows; Linux | `edm_shell::platform::opener` | opening a finished file and showing it in its folder | each system's own opener, with its file associations |
| `security` | macOS | `edm_core::platform::programs::secret_tool` | the keychain, where Sign-ins' passwords are kept | no new crate (the secret store) |
| `secret-tool` | Linux | `edm_core::platform::programs::secret_tool` | the session's Secret Service | no new crate and no linking to libsecret, which a build on CI would need |
| `/usr/sbin/scutil --proxy` | macOS | `edm_net::platform::programs::proxy_settings` | the network settings' proxies | the proxy dictionary without a framework binding |
| `/usr/sbin/networksetup -listallhardwareports` | macOS | `edm_net::platform::programs::hardware_ports` | the interfaces' names for the second path ("iPhone USB") | the hardware ports' names without a framework binding |
| `pmset`, `osascript`; `systemctl`; `shutdown` | macOS; Linux; Windows | `edm_desktop_base::platform::power::run` | sleep, hibernate or shut down when the queue is done | each system's own way, with its own permission; Windows sleeps through `SetSuspendState` |
| `afplay`; `canberra-gtk-play`, `paplay` | macOS; Linux | `edm_desktop_base::platform::power::play`, `play_file` | the finished and failed sounds | the system's sounds and player; Windows plays them in EDM |
| `defaults read -g` | macOS | `edm_desktop_base::platform::region` | the region and 12- or 24-hour clock | the global preferences as the system keeps them |
| `gsettings get` | Linux | `edm_desktop_base::platform::system_theme::run` | a dark or light desktop | GNOME's settings without a D-Bus client |
| `/usr/sbin/screencapture` | macOS | `edm_gpui::platform::syswindow` `picture` | the window's own picture (QA's baseline) | the window as the screen shows it, without its shadow |

### On Android

The phone app is in development: coded, not yet run on a phone
([android.md](android.md)). It is the same window, not
a second one. `crates/edm-android` holds only what a phone adds.

- **Start.** `android_main` (`src/android.rs`) opens the Java side (`jvm.rs`),
  then hands `edm_desktop_base::phone::set_phone` its `phone::Phone`. It sets
  EDM's folders: `EDM_HOME` is the app's `files/EDM`, `TMPDIR` a folder in it,
  and `edm_core::folders::set_phone_folders` gets the download folder
  (`Download/EDM` in shared storage, else the app's own folder there). It hands
  `secretstore` the Keystore's store. Then it calls `edm_gpui::run_app` with
  GPUI's application on gpui-android's platform. From there EDM starts as on a
  computer: the engine, the settings, the queue, the window. When the activity
  is destroyed GPUI quits, and the downloads are stopped and saved to resume.
- **The seam.** What only a phone does goes through `edm_desktop_base::phone`:
  `PhoneServices` (notify, open, reveal, the clipboard, keep awake, the Trash),
  each with a default. Each `platform/` module's Android arm asks through it.
  What a phone lacks (the tray, the login item, the Trash, a folder chooser,
  moving the window) is refused in words.
- **JNI.** `src/android/` reaches Android: `java.rs` (notifications, the
  media index, the clipboard, the wake lock), `notify.rs` (channels, the
  ongoing notification, permissions), `open.rs` (opening a file), `intent.rs`
  (a shared link, a magnet or a `.torrent`, handed to the window as a drop),
  `keystore.rs` (an AES-GCM key in the Android Keystore that seals each secret,
  `src/sealed.rs`). `phone.rs`, `shared.rs` and `sealed.rs` are tested on the
  host.
- **The Java.** Two classes from gpui-mobile, unchanged:
  `GpuiInputActivity`, a NativeActivity that forwards the soft keyboard's
  typing to the Rust and loads `libedm_android.so`, and `GpuiPathPicker`, the
  system's file picker. A minimal Gradle project packs them with the library
  into the APK, and builds the Rust with cargo-ndk first.
- **The layout.** Below 600 points wide, edm-gpui lays the window out for a
  phone (`window/narrow.rs`): a top bar, the rows as cards, the menus in a
  sheet, the side panel as a drawer. The same views and commands; a desktop
  window narrowed by hand shows it too.

## What the extension catches

The extension has no settings of its own. Which downloads it takes is the
app's choice, kept in the app's settings (*Options › Browser*) rather than in the
add-on, and sent to the extension
when it asks (`settings.get`, re-asked at most a minute later):

```json
"catch": {
  "enabled": true,
  "extensions": ["zip", "rar", "7z", "exe", "msi", "dmg", "iso", "mp4", "mkv", "mp3", "pdf", "…"],
  "minSizeKb": 0,
  "skipHosts": []
}
```

| | |
|---|---|
| **enabled** | Off: every download stays with the browser. The menus and the button still hand things over when asked. |
| **extensions** | File types, matched against the name the browser chose, the URL, and the type the server sent. The default list: archives, installers and disk images, video, audio, documents, and `.torrent`. Empty means every type. |
| **minSizeKb** | Smaller downloads stay with the browser. An unknown size is not a reason to leave one. |
| **skipHosts** | Sites whose downloads stay with the browser, subdomains included. |

The file is `settings.json` under EDM's home (`~/Library/Application
Support/edm-engine` on macOS, `~/.local/share/edm-engine` on Linux), and
Options › Browser edits them.

The "Download video" panel's list on a YouTube page comes in two steps:
the page's own player is asked for the qualities it lists
(`extension/document.js`, in the page's world, answers a `edm-ask-qualities`
message with the player's levels and the id of the video it is playing),
which the panel shows in a moment, and EDM's reading of the page, with each
quality's size, takes that list's place when it arrives (`content/handoff.rs`).
A line clicked on the first list is taken at its height.

## How the hand-off works

**The extension** is Rust (`crates/edm-catcher/`, crate `edm-catcher`) compiled to
WebAssembly with wasm-bindgen. Every decision — which downloads are
candidates, what a menu click hands over, how long an answer about the app is
believed — is plain Rust tested on the build machine; the browser side reads
events into those types and does what they say. The background and the popup
have no hand-written JavaScript: a Manifest V3 background must register its
listeners on its first turn, so `scripts/package.sh` writes the WebAssembly
into the background's script (`pkg/background.js`), which starts it at once
(`initSync`) and Rust registers them (`web/listen.rs`); the popup's script
(`pkg/popup.js`) only starts the Rust. Its words are the browser's language:
each is named in `crates/edm-catcher/src/words.rs` and read with `i18n.getMessage` from
`extension/_locales` (English and the app's other languages), the English
where the browser gives none; the background's reasons and notifications are
English still. Permissions:
`downloads`, `contextMenus`, `nativeMessaging`, `notifications`, `storage`
(the app's catch rules, kept so a download is held at once; the popup's
switches), `webRequest` with access to all sites (the media a page's player
loads, read only, for the panel's list), plus a page
script (`extension/content.js`) that, once a page shows media, asks the
background to put the panel's code into its frame (`scripting.executeScript`
with `pkg/panel.js`, the same Rust module built as a plain script with its
WebAssembly written in), and that code draws the "Download video" panel over
players and reads nothing else. The page fetches nothing of the extension's,
and no file of it is offered to pages (no `web_accessible_resources`). On a
site whose security policy forbids WebAssembly, older Chrome holds the page
script to that policy, so the full panel cannot load there and a plain-JavaScript
panel (`content.js`) takes its place; Edge 159 lets it load, and the full panel
is shown. The right-click menu works either way.

**The protocol** is native messaging, and its vocabulary, message types and
the catch rule are one Rust crate (`crates/edm-protocol`) used by both
sides, where it used to be two languages kept in step by hand:

| extension sends | host answers |
|---|---|
| `engine.hello` | `engine.hello` with the app's version and whether it reads video pages (the field is still named `videopage` on the wire) |
| `settings.get` | `settings.get` with the `catch` rules |
| `download.start` `{id, url, referrer, caught}` | `download.started`, or `download.failed` with the reason |
| `catch.judge` (to an app that says `judges-catch`) | `catch.judged` `{take, reason}`: the app's rules as saved now |
| `menu.clicked` (an item the app served with `does: app`) | `download.started`, or `download.failed` |
| `media.streams` `{page, streams}` (to an app that says `lists-streams`) | `media.streams`: the panel's list, made by the app |

**The app moves ahead of the extension.** A store can hold the extension's update back for
days while the app updates itself, so a newer app never stops an older extension working: the
host reads every request version back to 1 and answers at version 1, a reply is only ever added
to, and the extension reads a reply of any version for the fields it knows. The extension's
hello says its version and what it can do (`Greeting`, kept by the app as `extension.json` in
EDM's home), the app's says what it can do (`features`), and a new ability is a name in
`edm_protocol::feature`, not a new version. What each released extension sends is frozen in
`crates/edm-protocol/tests/wire/`, and the tests hold every later app to answering it.

**The extension does the bare minimum; the app decides.** The extension keeps
only what needs the browser: it catches the browser's downloads and holds them, sees what the
app cannot (cookies, request headers, the page's links, the responses a player gets), draws the
browser's own surfaces (the right-click menu, the toolbar popup, the panel over a player) and
carries out a handful of fixed mechanisms the app names. The app decides:

* **the right-click menu**: the app's hello serves it (`Hello::menus`, `edm_protocol::served_menus`,
  Options' hidden items already left out). Each item names what it does by a mechanism the
  extension knows (`edm_protocol::menu_does`: a link, a player's media, all links, the selected
  links, or `app`); a click on an `app` item goes to the app as the browser said it
  (`menu.clicked`), and the app chooses what it takes (`host::menu_start`). The extension says
  an item it knows in the browser's language, one the app added in the app's words.
* **whether a download the browser started is taken**: the extension asks (`catch.judge`) and
  the app judges by its catch rules as saved now (`Judge::judged_by`), so a rule added to the
  app works with the extension as released. The extension holds a download before asking only
  where the rules the app last sent would take it, and judges with those itself where the app
  does not answer within five seconds or is older than this.
* **the words**: a reply may carry what the browser says of it (`Notice` on `download.started`
  and `download.failed`, `Hello::status` for the popup's line), shown in place of the
  extension's own; its own, in the browser's language, where none come. The app of today
  sends none.
* **the panel's list of what a player loaded**: the extension keeps the streams it saw and the
  app makes the list of them (`media.streams`, `edm_protocol::media::panel_list`: picture and
  sound joined, clips beside a video dropped, the order, the names), the extension making it
  with its own copy of the same code where the app does not answer in three seconds.

Each is a name in `edm_protocol::feature` said in both hellos, so an older side on either end
goes on as before: an extension of 3.4.0 makes its own menu and judges for itself, and a 3.5.0
extension talking to an app of 0.10.0 does the same.

**The host** is the desktop binary itself. A native messaging manifest names
an executable and cannot pass it arguments, so the binary works out that a
browser started it from what each browser passes as its first argument,
and answers only an extension it knows: the ids built in and any a manifest
it wrote allows (`shell::launcher_known`; the browser's own manifest check
is the one that counts, this holds where something else started EDM in a
browser's name). It asks the server once (through the saved proxy, with the page as referrer)
before taking a download the browser is holding (`caught`), writes the request into a directory the running app
watches, starts the app if it is not running (or rings a running one's
doorbell, a loopback port it wrote to `inbox/bell`, so the request is read
at once rather than at the next half-second poll), answers, and exits with
the port the browser owns. It is one-way past `download.started`: the app's
window is where the download is.

**Links from the phone** (`edm-shell/src/from_phone.rs`; decided by the maintainer, 2026-12-25).
Off at first; on, the computer listens on the home network (port 9667) and shows a random key of
128 bits as letters, typed once on the phone. Every message is sealed with it (ChaCha20-Poly1305)
and refused if seen before: the computer opens each connection with 16 random bytes that the
sealed message must be bound to, so nothing sent earlier opens again. A phone can only add links,
which go in through the inbox as the browser's do; it can never read the list, a file or a
setting. Anything else is closed without an answer, and so is a peer outside the private address
ranges. The phone keeps a link in Add URL until the computer has said it took it. Switching it
off forgets the key. The key is kept as a password is, in the system's store
where that works, and is in no exported settings and no backup.

**Safari** (macOS) loads a web extension only from inside an app, and sends its
native messages to that app's extension program rather than to a host. `scripts/safari-extension.sh`
(`make build-safari`) puts `EDM Safari Extension.appex` into EDM.app/Contents/PlugIns: its
Resources are `dist/safari` (`extension/manifest.safari.json`), and its program is Rust
(`crates/edm-safari`), which starts EDM's own program as the host (`EDM --native-host`) for
each message, with the person's own `HOME`, and gives Safari its answer. Safari keeps no port
open for answers, so there the extension sends each request with `runtime.sendNativeMessage`
(`decide::one_message_at_a_time`). The extension and the host it starts run in macOS's sandbox,
allowed EDM's own folder and outgoing connections (`assets/macos/safari/entitlements.plist`);
an EDM the host must start is opened through `open`, outside it. Safari has no `downloads` API:
what Safari itself downloads stays with Safari, and the menu, Alt-click, "Download all links",
the popup and the panel are the ways in. Signed ad hoc, it runs only with Safari's Develop ›
Allow Unsigned Extensions. cargo-packager makes EDM.app and the .dmg in one run, so the release's
.dmg is opened again afterwards (`safari-extension.sh --dmg`, the desktop workflow's "The Safari
extension" step): its EDM.app replaced by the one with the extension, compressed and signed again
as the packager left it. With a Developer ID (R1) the extension must go in before notarisation.

The toolbar popup lists what EDM is fetching (`downloads.list`). The host is a
process per message with no line to the window, and the control port is open only where a person
asked for it, so the window writes what runs into `going.json` in EDM's home as it reads the queue
(`app::going`): at most once a second while anything runs, once as the last stops, at once when a
download fails, and only once a browser's extension has talked to this EDM. The host reads it when
the popup asks and says nothing runs where it is over five seconds old or no EDM runs. The popup
asks every two seconds while it is open, which also connects it by itself once EDM can be reached.

The same file lists the ten downloads stopped or finished last: the stopped first,
then the latest to end. An app whose hello says `acts-on-downloads` gives each its row's id, and
the popup shows Stop beside a running one, a "Recent" section under them with Open and Open folder
(finished), Resume (stopped) or Retry (failed), and Clear finished. A button sends
`downloads.act`; the host leaves it in the inbox as `browser.<does>[.<id>]` and rings the bell, the
inbox's watcher wakes the window, and the window's tick (`Session::tick`, so EDM with no window too)
carries it out as its own command for that row, only where that command applies now
(`app::going::command_for`, `commands::applies`): Open and Open folder as the platform's
`Effect::Open`/`Effect::Reveal`, Resume download, Stop download and Delete Completed through
`commands::verb`. An older app sends no ids and no recent list, and the popup shows what it showed
before; an older extension passes the new fields by.

**Never losing a download.** A caught download is paused while the app is
asked, and cancelled only once the app says it has it. No app, no answer, a
refusal, or a server that will not serve EDM: the browser's download is
resumed — or, where it cannot be (Firefox cannot resume what a server will
not range), started again, marked so the extension does not catch it a
second time. A download the extension itself started is never caught.

**An address that runs out.** A row from the browser whose signed address
answers 403 or 410 waits for a fresh one (`Entry::fresh_link`). The browser's
next hand-off of the same file takes its place (`shell::take_from_browser`,
`DownloadList::adopt_fresh_link`) unless Download details asks first. The extension
also remembers what it handed over (`decide::Handed`) and, when the page's
player asks for one of those streams anew, offers EDM that address marked
`renews`, only to an app whose hello says it takes them: a waiting row goes
on with it, and the app drops it otherwise.

## What it cannot do

- **Cookies stay with the browser, unless you say otherwise for a site.**
  The app is a separate program and does not have the browser's session. A
  download that needs it is refused by EDM before anything is taken and
  finishes in the browser — kept, but not accelerated. The toolbar popup's
  "Hand over this site's sign-in" changes that for one site: the extension
  asks the browser for its `cookies` permission the first time, and from
  then on that site's cookies go with its downloads as the `Cookie` header
  the browser would have sent, to the host's probe and to the app, where
  the row keeps them so a resume is signed in too. A video the panel hands
  over takes its page's session, for that download alone: all of it for a
  file on the page's own site, and for a file on another (a video server
  of its own) only the cookies the browser itself sent that host from the
  tab (`decide::session_goes`, `RequestHeaders::sent_cookies`).
- **Without the app it does nothing.** There is no longer a downloader in the
  browser: with no app, downloads are the browser's own.
- **Windows has run only on CI's machines.** Windows reads host manifests
  through the registry; `--register` writes the keys through the registry's
  own API (`edm_shell::registry`, its parsing unit-tested on every OS; only
  the `.reg` copy of another program's magnet or `.torrent` key is `reg.exe`'s), and CI installs the NSIS installer, runs
  `smoke.py` and the whole of `app-check.py` against it. A person's Windows
  desktop (a GPU driver, the tray, SmartScreen, a login item) is checked by
  hand.
- **The catch rules are Options › Browser**, kept in `settings.json`.
- **A browser's context menu is clicked with real input only in Firefox on
  Linux** (`linux-firefox-check.sh`); elsewhere the checks call the handler
  the menu calls, from the worker.

## Development

Every check, what it proves and how to run it (including in Docker, on
Linux, under Wayland and KDE's compositor) is in [testing.md](testing.md).
The common ones:

```sh
cd crates/edm-catcher && cargo test                       # the extension's decisions, on the host
cd crates/edm-catcher && cargo clippy --target wasm32-unknown-unknown -- -D warnings
sh scripts/package.sh                          # build the WebAssembly, dist/chrome, dist/firefox, the zips
python3 scripts/chrome-check.py                # Chrome for Testing, handing off to a real EDM

cargo xtask check                # all of the gate that needs no window, app and extension
cargo test --workspace           # engine, protocol, shell and window tests
cargo clippy --workspace --all-targets -- -D warnings
python3 scripts/app-check.py                   # drives the built binary: lock, hand-off, proxy, schedule
sh scripts/linux-check.sh                      # the same, on Linux, in a container
python3 scripts/firefox-check.py [native]      # a real Firefox, when one is installed
```

`chrome-check.py` needs nothing but Python: it downloads Chrome for Testing
(the build that still honours `--load-extension`) into
`~/.cache/edm-chrome-for-testing`, loads `dist/chrome` into a throwaway
profile, registers a copy of the debug binary as the host with a throwaway
`EDM_HOME`, and drives it over the DevTools protocol against a local server: a
clicked link handed to EDM and fetched with its referrer, the browser's copy
erased, types the app does not list left alone, a cookie-gated file refused
by EDM and finished by the browser, the menu's handler, and a download with no
host finishing in the browser.

The window's tests (`edm-gpui/src/window_tests/`) open it in GPUI's test
platform against a real queue fetching from a server on loopback, click its
controls by the names it gives them, and check what each did to the queue.
The built window is driven through the control port (`ui.texts`, `ui.click`,
`ui.type`) by `scripts/human-qa.py` and `scripts/app-check.py`.

```
crates/edm-catcher/        the extension, in Rust (crate edm-catcher)
  src/decide.rs           every decision, tested on the host; its parts are decide/ (download,
                          menu, app, media_panel, sites, streams, timing), re-exported from it
  src/web.rs              the browser side: extension APIs, native messaging; web/ holds plumbing,
                          host, settings, streams, handoff, downloads, page, actions
  src/content.rs          the page script's panel; content/ holds rules, dom, build, show,
                          keyboard, visible, events, handoff
extension/
  manifest.json           Chrome, Edge, Brave, Vivaldi, Opera
  manifest.firefox.json   Firefox
  pkg/                    built by scripts/package.sh (not in git): the WebAssembly and its glue,
                          background.js and popup.js that start it, panel.js for a page's frame
crates/                   the app's crates, one folder each (the workspace is the root's Cargo.toml)
  edm-core/
    download/             one download: mod.rs (options, the entry points), ranged.rs (the
                          range workers, resume; ranged/limits.rs keeps to a server that
                          limits connections or requests), http.rs, mirrors.rs, hls.rs (playlists and
                          live), dash.rs (a DASH stream: fetch both tracks, join), assemble.rs, sidecar.rs (a checksum file published beside the download), space.rs (free-disk accounting), files.rs (the staged file, or a file a range where the download folder is on another disk; names)
    queue/                several downloads, a limit, and the states between: mod.rs (the state),
                          runner.rs (what starts and when), actions.rs (pause, resume, cancel,
                          remove), settings.rs, persist.rs, journal.rs (a long list saves
                          only what changed), edit.rs, recheck.rs, queues.rs
    plan.rs               how a file is cut into ranges
    probe.rs              size, name, and whether it can be resumed
    progress.rs           smoothed rate and time remaining
    retry.rs              what is worth another attempt, and when; a download's connections
                          taking turns through an outage (Together)
    limit.rs              one speed ceiling, shared
    category.rs           sorting finished files by what they are
    schedule.rs           when the queue is allowed to run
    proxy.rs              routing downloads through a proxy
    checksum.rs           verifying a finished file against a published hash
    metalink.rs           reading a list of mirrors for one file
    torrent.rs            magnets and .torrent files, through the connector edm.torrent
    dash.rs               DASH manifests read by EDM: templates, lists, byte ranges, the picture
                          and sound chosen (the fetching is download/dash.rs)
    stream.rs             HLS playlists
    mp4mux.rs, mkvmux.rs, tsmux.rs   edm-media's modules under their old paths, with the
                          engine's calls of them off the async runtime
    youtube.rs            a YouTube page read by EDM itself (the player API; the player's checks
                          answered by youtube/player.rs, the player cut down to what answers
                          them, as reference A does), and a playlist page's videos
    javascript.rs         that program (and a proxy script) run in EDM's own JavaScript
                          interpreter, the crate edm-js (lexer, parser, interpreter, built-in
                          objects, patterns; a time limit, a thread of its own); a test may
                          put a stand-in program in its place
    videopage.rs          a video page's streams fetched and joined (the module keeps its old
                          name)
    videopage/provider.rs     the sites read as video pages (`Provider`; YouTube the one): callers ask here, not a site
    videopage/fetch.rs        a page's reading, its streams fetched by EDM's engine
    videopage/choices.rs      the panel's list of qualities, from the page's own data
    videopage/page_data.rs    a YouTube watch page's own player data, read as that list
    videopage/playlist.rs     a playlist page's videos, listed to tick
    ftp.rs                FTP (ftp/: transport, target, reply, session, listing, transfer)
    (the HTTP client, proxies and the proxy script, sign-ins, cookies, the stop flag and
    `Error` are edm-net's, re-exported under their old paths: `edm_core::client`, `edm_core::pac`)
  edm-media/               EDM's own media code: files in, files out; no sockets, no
                          async runtime, none of EDM's other crates
    mp4mux.rs, mkvmux.rs  picture and sound joined into one MP4, WebM or MKV (mp4mux/: read, write,
                          text, part; mkvmux/from_mp4.rs: an MP4's samples as Matroska blocks, for a
                          pair no MP4 holds, VP8 or Vorbis beside MP4, or MKV asked)
    tsmux.rs              transport streams put into MP4 (tsmux/: demux, samples, sound, headers,
                          tracks, packed)
    fmp4.rs               fragmented MP4 boxes, for the muxers and the tests' streams
    subtitles.rs          subtitles read and written
  edm-net/                 EDM's network: how a server is reached, whatever is fetched
    http_client.rs        the client builder, its TLS (`tls_config`, shared with
                          FTPS), `Retry-After`
    trust.rs              certificates trusted beside the public roots, given before the TLS
                          set-up is made (the benchmark's, `EDM_BENCH_CA`, read by edm-core)
    proxy.rs, pac.rs      the proxy in force, the proxy configuration script (run in edm-js through
                          javascript.rs, where a test may put a stand-in)
    dns.rs, redirects.rs  names (kept a minute; under `.test`, the benchmark's DNS server where
                          `EDM_BENCH_DNS` names one, dns/ask.rs), and where a redirect may go
    auth.rs, ntlm.rs, cookies.rs   sign-ins (Basic, Digest, NTLM) and the browser's cookies
    agents.rs, limit.rs, decode.rs   the user agent a site gets, the speed ceiling, a body's
                          decoding held to a ratio
    second_path.rs        a second network path
    only_through.rs       the one network every download is held to (a VPN's): each client bound
                          to its address, FTP's sockets too; downloads wait while it is gone
    control.rs, error.rs  the stop flag a row's work checks; EDM's `Error`
  edm-torrent/             BitTorrent's engine behind EDM's words: the one crate
                          that names librqbit; a session, a torrent added to it, its stats and
                          files, a .torrent's trackers. What a download means to EDM stays in
                          edm-core's torrent.rs
  edm-protocol/            what the extension and the host say, and the catch rule
  edm-safari/              Safari's extension's program (macOS): each message to `EDM --native-host`
  edm-shell/               settings, the browser host, --register, one-instance lock, startup;
                          app/ the application layer every window drives
  edm-desktop-base/        the program but its drawing: control.rs, client.rs, headless.rs,
                          the system's services (tray, toasts, taskbar…)
  edm-gpui/                the window shipped, in GPUI: window/ (list.rs the rows and each wake's
                          read, tick.rs, table.rs, menus.rs, the bars, theme.rs), dialogs/ (one
                          file per window beside the main one), options.rs with options/pages.rs
                          and pages/ (a file per page),
                          widgets/ (what GPUI lacks), platform/ (syswindow/, tray.rs, services,
                          drags and drops), port.rs and probe.rs (the control port); harness.rs
                          and window_tests/ the window's tests
  edm-assets/              the files below compiled in: the window's pictures, the catalogs,
                          the shipped site rules
  edm-test-support/        what the crates' tests share (the logins and secrets they use);
                          only ever a dev-dependency
assets/                   what is not code: icons/ (the window's), app-icons/ and macos/
                          (the installers'), i18n/ (the catalogs, with template/ the file
                          a new language starts from and unread/ each language's strings no
                          native speaker has read: docs/guide/translating.md), rules/ (rules.json)
vendor/                   patched copies of crates.io crates (GPUI, librqbit), vendor/README.md
tooling/xtask/            cargo xtask layers | privacy | secrets | i18n
packaging/PKGBUILD        the Arch package
shared/naming-cases.json  filename cases the engine's naming is held to
scripts/package.sh        builds the extension and the store zips
scripts/chrome-check.py   the extension in Chrome for Testing, handing off to EDM
scripts/firefox-check.py  the extension in a real Firefox
scripts/app-check.py      the built binary, driven
```

## Where the code lives

A free download manager for Windows, macOS and Linux, with a browser
extension that hands it the browser's downloads.

- The app is the product: the crates in `crates/`, one Cargo workspace at the
  repository's root (`Cargo.toml`), with `tooling/xtask` beside them. `crates/edm-core` is the engine (probe, plan,
  ranged fetch, resume, assembly, queue, HLS, DASH, Metalink, BitTorrent,
  video-page handling), and on macOS the allocator the GPUI window runs with
  (`memory`: large blocks go back to the system when freed). `crates/edm-js` is EDM's own
  JavaScript interpreter (YouTube's player checks, proxy scripts), of no dependencies;
  edm-core runs its JavaScript there. `crates/edm-connector` is what a connector is to EDM (its ID,
  its settings, which one a link goes to, what a reading says), proved with Kani. `crates/edm-connector-video` reads
  YouTube's pages and lists, and any other site's page for the media it carries, as the connector `edm.video`: EDM's own program started with
  `--connector edm.video`, which edm-core asks (`videopage/provider.rs`) and whose readings it
  fetches. On Android and in the browser's host no program is started for it: it is linked in
  (`connectors::set_linked`). edm-core itself does not depend on it. `crates/edm-media` is EDM's own media code (the MP4, Matroska
  and transport-stream writers, the MP3 and GIF encoders, the AAC and AV1 readers, subtitles):
  files in, files out, no sockets and no async runtime; edm-core keeps its paths
  (`edm_core::mp4mux`) and calls it off the runtime. `crates/edm-torrent` is the one crate that
  names librqbit, BitTorrent's engine, behind EDM's own session, torrent and stats types.
  `crates/edm-connector-torrent` drives it, as the connector `edm.torrent`: EDM's own program
  started with `--connector edm.torrent` at the first torrent, which edm-core's `torrent.rs` asks.
  On Android it is linked in (`connectors::set_linked_engine`). edm-core itself does not depend on
  either. `crates/edm-net` is how EDM reaches a server: the HTTP client
  and its TLS, proxies and the proxy script, sign-ins, cookies, the speed ceiling, the stop flag
  and `Error`, re-exported by edm-core under their old names, and EDM's clock and calendar
  (`edm_core::clock`: the local time from the system, the dates servers and people write, read
  to chrono's old grammar; no date crate). `crates/edm-shell` is everything around the window that is not
  the window: settings, the native messaging host, the one-instance lock,
  startup and the inbox, and the application layer (`edm_shell::app`: the
  queue's verbs, the commands, what happened between reads and the typed
  events, schedules, hand-offs, the control port's rules, and every request
  to a server that is not a download), so another window toolkit can drive
  the same app. `crates/edm-desktop-base` is what the
  desktop program does that is not drawing, with no window toolkit: `Desktop`
  (the application's `Platform`), the login item, the control port, the
  command line, the words (`i18n`, its catalogs in `assets/i18n`: a string added to the
  window goes into every catalog, into `template/catalog.json` with an empty translation,
  and, translated without a native speaker, into each `unread/<code>.json`; `cargo xtask
  i18n` counts them, `docs/guide/translating.md`) and
  numbers (`format`), and the system's services; its modules are in three folders,
  `platform/` (the system's services), `view/` (the dialogs' models and words) and `run/`
  (the ways EDM runs, one `modes::Mode` parsed from the command line), each reached from the
  crate's root as before (`edm_desktop_base::rows`). `crates/edm-gpui` is the
  window people install on macOS, Windows and Linux, drawn in Rust with GPUI,
  no web view, plus the tray: one file per part of the window, in five
  folders (`window/`: `list.rs` the rows and their reads, `tick.rs` what each
  wake does, `table.rs`, `menus.rs`, `toolbar.rs`, `sidebar.rs`, `narrow.rs` the
  same views laid out for a phone's width below 600 points; `dialogs/`:
  one file per dialog such as `addurl.rs` and `details.rs`; `options.rs` with
  `options/pages.rs` and a file per page in `options/pages/`; `widgets/`; `platform/`: the system's window calls, the
  tray, drags and drops), and `port.rs` with `probe.rs` for the control port. The window is a library,
  `edm_gpui::run_app(args, application)`, which `main.rs` calls with GPUI's platform for the computer and the
  phone's `android_main` (`crates/edm-android`) with the phone's (gpui-android's `SharedPlatform`), after handing
  `set_phone` its `phone::Phone` and setting EDM's folders (`EDM_HOME`, `TMPDIR`, `set_phone_folders`). On Android what only the phone can do
  (a notification, opening a file and showing its folder, the clipboard, the wake lock, a share's link,
  publishing a finished file to `Download/EDM` and the folders EDM writes by path (N9), the connection
  and battery for the phone's rules (N10), the schedule's alarm (N12))
  goes through one seam, `edm_desktop_base::phone`: the app hands its `PhoneServices` to `set_phone` before
  the window starts, and each `platform/` module's Android arm (and, for publishing, the engine through
  `edm_core::folders::set_publisher`) asks through it; what a phone lacks (the
  login item, the Trash, the tray, moving the window) is refused in words or does
  nothing; the file panels are GPUI's file prompt and EDM's own folders (N9). EDM's four
  Java classes (`EdmActivity`, `EdmService`, `EdmActionReceiver`, `EdmBootReceiver`) only hand their
  events to Rust (`android/natives.rs`). `cargo packager -p edm-gpui` there builds the installers,
  from `assets/app-icons/` and `assets/macos/Info.plist`; its `Cargo.toml`
  holds EDM's version. What is not code is in one folder, `assets/`
  (the window's `icons/`, `app-icons/`, `i18n/`, `rules/`, `macos/`), and
  `crates/edm-assets` compiles in what the program reads of it, the words and the guide's
  pages packed (gzip). The older
  egui window (`crates/edm-desktop`) was removed with its
  fonts and vendored patches on 2026-11-13.
  `crates/edm-safari` is the program of EDM's Safari extension (macOS), in
  `EDM Safari Extension.appex` inside EDM.app (`scripts/safari-extension.sh`):
  it starts EDM's own host for each message Safari sends it and links
  nothing of EDM's.
  `crates/edm-protocol` is what the extension and the native host say to
  each other, and the rule for which downloads are caught — one crate used
  by both sides. A newer app must never stop an older extension: replies
  are only added to, a new ability is a name in `edm_protocol::feature`
  (not a protocol version), and the frames each released extension sends
  are frozen in `edm-protocol/tests/wire/` (add one there for each
  extension release; never edit one). The extension does the bare
  minimum: the app serves the right-click menu, judges each caught
  download by its rules as saved now, may send the words the browser
  says, and makes the panel's list of a player's streams
  (`edm_protocol::media`); a new feature goes in the app, through those
  mechanisms, not in the extension (`docs/how-it-works.md`).
- `crates/edm-catcher/` is the browser extension, in Rust (crate `edm-catcher`),
  compiled to WebAssembly. It catches downloads and hands them to the app,
  and downloads nothing itself: with no app the browser keeps them.
  `extension/` holds what the browser loads around it: two manifests, the
  icons, the popup's page, and `content.js`, which has the background put the panel's code
  (`pkg/panel.js`) into the page's frame and itself answers Alt-click
  and "Download all links", so a page that forbids WebAssembly keeps them. `scripts/package.sh` builds it into
  `extension/pkg`, `dist/chrome` and `dist/firefox`, and writes the scripts that start the background
  and the popup (`pkg/background.js`, with the WebAssembly in it so Rust registers the listeners on the
  worker's first turn, `web/listen.rs`; `pkg/popup.js`): they have no JavaScript of their own.
  What the extension says (the popup, the four menu items, the panel, its name) is listed in
  `crates/edm-catcher/src/words.rs` and said through the browser's own `i18n` from `extension/_locales`,
  one catalog per language the app speaks; a word added there needs an entry in every catalog,
  which `words/tests.rs` checks.
- `scripts/` holds the checks that drive the built program, a browser or a
  container; `docs/testing.md` lists them.
- `shared/naming-cases.json` holds the filename cases the engine is held to.

## Why connectors are built so

Decided with the maintainer in December 2026. How to write one is in [connectors.md](connectors.md).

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

## Licence

GPL-3.0-or-later, with the attribution terms of section 7(b) — see [LICENSE](../LICENSE) and [NOTICE](../NOTICE).
