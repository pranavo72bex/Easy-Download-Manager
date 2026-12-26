<p align="center"><img src="assets/app-icons/icon.svg" width="112" height="112" alt="EDM's icon: a white arrow over a progress bar, on blue"></p>

<h1 align="center">Easy Download Manager (EDM)</h1>

<p align="center"><strong>Faster downloads, picked up where they left off.</strong></p>

<p align="center">
  <a href="https://github.com/pranavo72bex/Easy-Download-Manager/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/pranavo72bex/Easy-Download-Manager?style=for-the-badge&amp;color=2ea44f"></a>
  <a href="https://github.com/pranavo72bex/Easy-Download-Manager/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/pranavo72bex/Easy-Download-Manager/total?style=for-the-badge"></a>
  <a href="LICENSE"><img alt="GPL v3 licence" src="https://img.shields.io/badge/licence-GPL--3.0-blue?style=for-the-badge"></a>
  <a href="https://microsoftedge.microsoft.com/addons/detail/ooafpfjpliofcdlnbdkjhonaoebcpnej"><img alt="Microsoft Edge Add-ons" src="https://img.shields.io/badge/Edge-Add--ons-0078D7?style=for-the-badge&amp;logo=microsoftedge&amp;logoColor=white"></a>
  <a href="https://addons.mozilla.org/en-US/firefox/addon/dm-download-manager/"><img alt="Firefox Add-ons" src="https://img.shields.io/badge/Firefox-Add--ons-FF7139?style=for-the-badge&amp;logo=firefoxbrowser&amp;logoColor=white"></a>
  <a href="https://idmo.app/p/easy-download-manager"><img alt="I did my own Internet Download Manager" src="https://idmo.app/badge/easy-download-manager" height="28"></a>
  <a href="https://github.com/pranavo72bex/Easy-Download-Manager/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/pranavo72bex/Easy-Download-Manager?style=for-the-badge&amp;color=yellow"></a>
</p>

<p align="center">
  <a href="https://github.com/pranavo72bex/Easy-Download-Manager/releases"><img alt="Download for Windows" src="https://img.shields.io/badge/Download-Windows-0078D6?style=for-the-badge&amp;logo=windows&amp;logoColor=white"></a>
  <a href="https://github.com/pranavo72bex/Easy-Download-Manager/releases"><img alt="Download for macOS" src="https://img.shields.io/badge/Download-macOS-000000?style=for-the-badge&amp;logo=apple&amp;logoColor=white"></a>
  <a href="https://github.com/pranavo72bex/Easy-Download-Manager/releases"><img alt="Download for Linux" src="https://img.shields.io/badge/Download-Linux-FCC624?style=for-the-badge&amp;logo=linux&amp;logoColor=black"></a>
  <a href="https://github.com/pranavo72bex/Easy-Download-Manager/releases"><img alt="Download for Android" src="https://img.shields.io/badge/Download-Android-3DDC84?style=for-the-badge&amp;logo=android&amp;logoColor=white"></a>
</p>

<p align="center"><sub>Free and open source · no ads, no account, no trial · Windows 10 and 11, macOS, Linux, Android 10 and newer · 14 languages</sub></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-dark.png">
  <img alt="The EDM window: a title bar naming the place shown with a search button at its end, a toolbar, a list of places on the left, and the downloads as a table with their size, status, time left and speed" src="docs/screenshot.png">
</picture>

| 🚀 [Download](#step-1--download-the-files) | ✨ [Why EDM](#why-EDM) | 🎬 [Demo](#see-it-in-action) | ⚙️ [How it works](#how-edm-works) | 🧰 [What it does](#what-it-does) | 📱 [On your phone](#on-your-phone-android) | 🖼️ [Screenshots](#screenshots) | 🛠️ [Install](#install) | ❓ [FAQ](#faq) | 🌍 [Languages](#languages) | 📖 [User guide](docs/user-guide.md) | 💻 [Developers](#for-developers) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |

EDM is a free download manager for Windows, macOS, Linux and Android phones. It
downloads files faster by using several connections at once, picks up where it
left off when your internet drops, and takes over the downloads you start in
your browser. On a computer you install two things, both free: **the EDM app**,
which does the downloading, and **the browser extension**, which sends your
downloads to it. On a phone, the app alone.

## Why EDM

- **Fast where downloads are slow.** Up to 16 connections a file, and more only
  while they make it faster: a server that slows each connection gets them all,
  and one that refuses extra connections is never flooded.
- **Nothing is lost.** A dropped connection, a sleep or a restart: EDM goes on
  from the last byte it saved, and checks the joins between the parts so a file
  that changed while it downloaded is caught, not saved broken.
- **Everything in one place.** Web, FTP, torrents and magnet links, and the
  videos on a page (YouTube included), with queues, a scheduler and limits.
- **The same app everywhere.** Windows, macOS, Linux and Android share one
  window and one engine, written from scratch in Rust: no ads, no account, no
  trial.
- **Private.** It sends nothing about you anywhere; it reaches other computers
  only to fetch what you ask for, and to look for a new version if you turn
  that on ([PRIVACY.md](PRIVACY.md)).

## Measured speed

EDM is benchmarked against a frozen baseline of a widely used download manager
(Reference A) on the same hardware. The baseline never changes; only EDM has to
get better. Every run checks that each file arrives whole (SHA-256 verified).

| Scenario | What the server does | EDM (median) | Reference A (floor) | Verdict |
|----------|---------------------|--------------|---------------------|---------|
| **fast** | 512 MiB, local server, no limit | **2.37 s** | 3.68 s | ✅ EDM faster |
| **per_conn** | 64 MiB, each connection capped at 1 MiB/s | **8.62 s** | 9.45 s | ✅ EDM faster |
| **flaky** | 64 MiB, 8 MiB/s shared, random cuts | **8.71 s** | 8.76 s | ✅ EDM faster |
| **outage** | 64 MiB, 8 MiB/s shared, 15 s blackout at 30% | **23.64 s** | 23.82 s | ✅ EDM faster |
| **big40** | 512 MiB, 40 MiB/s shared cap | **12.8 s** | 26.88 s (ceiling) | ✅ EDM at ceiling |
| **idle** | Window up, nothing to do, 20 s | **18.2 MB** working set | 39.2 MB floor | ✅ EDM lower |

<sub>Measured on an Intel Core i5-6200U (2 cores, 4 threads), Windows 11, EDM home on SSD, downloads on HDD. The baseline is frozen at [reference-a-baseline.json](bench/reference-a-baseline.json); `node bench/compare.mjs` judges every run. Full harness in [bench/README.md](bench/README.md).</sub>

## Better every round

EDM is worked on in rounds, and each is to make it lighter and easier to use, with no feature
added. Every round adds a bar to each graph; lower is better in all six, and a number that got
worse is shown as it is. Release builds on one M1 Mac, medians of three runs; libraries and clicks are counted.

<table>
<tr>
<td width="50%">

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f81f7"}}}}%%
xychart-beta
  title "Processor: % of a core, 20 downloads queued"
  x-axis ["11 Nov", "25 Dec"]
  y-axis "% of a core" 0 --> 30
  bar [16.3, 24.5]
```

</td>
<td width="50%">

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f81f7"}}}}%%
xychart-beta
  title "Memory: MB at rest, 100 downloads listed"
  x-axis ["11 Nov", "25 Dec"]
  y-axis "MB" 0 --> 60
  bar [53, 52]
```

</td>
</tr>
<tr>
<td width="50%">

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f81f7"}}}}%%
xychart-beta
  title "Space: MB of EDM's program (macOS arm64)"
  x-axis ["11 Nov", "25 Dec"]
  y-axis "MB" 0 --> 30
  bar [19.95, 23.79]
```

</td>
<td width="50%">

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f81f7"}}}}%%
xychart-beta
  title "Libraries: crates in the program"
  x-axis ["26 Dec"]
  y-axis "crates" 0 --> 600
  bar [543]
```

</td>
</tr>
<tr>
<td width="50%">

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f81f7"}}}}%%
xychart-beta
  title "Opening: seconds to the first frame"
  x-axis ["11 Nov", "25 Dec"]
  y-axis "seconds" 0 --> 0.5
  bar [0.43, 0.33]
```

</td>
<td width="50%">

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2f81f7"}}}}%%
xychart-beta
  title "Clicks: six everyday things, added up"
  x-axis ["26 Dec"]
  y-axis "clicks" 0 --> 12
  bar [9]
```

</td>
</tr>
</table>

| Round | Commit | What it changed for you |
|---|---|---|
| Start, 11 Nov 2026 | `f5c9d42d` | The first measurement |
| Start, 25 Dec 2026 | `3517297c` | EDM opens sooner; it takes more processor while downloading and its program is larger, which the first rounds are to mend. Libraries and clicks counted on 26 Dec |

## See it in action

<table>
  <tr>
    <td align="center" width="45%">
      <img src="docs/demo-desktop.gif" alt="EDM on a Mac: five downloads arrive, the small ones finish at once, the two large ones run side by side at up to about 40 MB/s with their parts, speed and time left">
      <br><sub><strong>On a computer</strong>: downloads side by side, and one's own window</sub>
    </td>
    <td align="center" width="28%">
      <img src="docs/demo-phone.gif" alt="EDM on an Android phone: links shared to it arrive as cards, two large ones downloading, three small ones complete">
      <br><sub><strong>On a phone</strong>: links shared to EDM</sub>
    </td>
    <td align="center" width="27%">
      <img src="docs/demo-torrent.gif" alt="EDM on a computer: a torrent is added, its pieces arrive from a local seeder and the file completes">
      <br><sub><strong>A torrent</strong>: added by its magnet link, shared by a local seeder</sub>
    </td>
  </tr>
</table>

<sub>Recorded with made-up files from a server on the same computer.</sub>

## How EDM works

```mermaid
flowchart LR
    A["A click on a link<br/>in your browser"] --> B{"EDM's extension:<br/>a file EDM takes?"}
    B -- no --> K["The browser<br/>keeps it"]
    B -- yes --> C["The EDM app"]
    P["Add URL, a shared link,<br/>a magnet, the clipboard"] --> C
    C --> D["Asks the server:<br/>how big, can it resume?"]
    D --> E["Splits the file and fetches<br/>the parts side by side:<br/>8 connections, up to 16<br/>while they make it faster"]
    E --> F["Each part saved as it comes:<br/>a drop or a restart<br/>goes on from there"]
    F --> G["The joins checked,<br/>the parts put together,<br/>the file into its folder"]
```

1. **Catching.** The extension looks at each download the browser starts. A
   file type EDM takes goes to the app over the browser's own channel to
   programs on your computer (native messaging); anything else, and everything
   when EDM is not running, stays with the browser.
2. **Asking.** EDM asks the server how big the file is and whether it can send
   it in parts. A server that cannot is downloaded in one piece, as a browser
   would.
3. **Fetching.** The file is split into parts fetched at the same time. A part
   that finishes takes over half of the slowest one, so no single slow
   connection holds the download up, and more connections are added only while
   they raise the speed.
4. **Keeping.** Every part is written to disk as it arrives, with a note of how
   far it got. A lost connection is tried again by itself; a closed laptop, a
   restart or a crash goes on from the last byte saved.
5. **Finishing.** The bytes on each side of every join are asked for again and
   compared, so a file that changed on the server while it downloaded is caught
   rather than saved broken. Then the parts become one file, sorted into a
   folder by its kind.

Torrents, videos from a page (picture and sound joined into one file) and
streams have engines of their own beside this one. The whole design:
[docs/how-it-works.md](docs/how-it-works.md).

## Quick start

1. **Get the app** for your computer from the [Releases page](https://github.com/pranavo72bex/Easy-Download-Manager/releases) and install it ([how](#install)).
2. **Open EDM once.** It tells your browsers where it is.
3. **Add the extension** from [Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/ooafpfjpliofcdlnbdkjhonaoebcpnej), [Firefox Add-ons](https://addons.mozilla.org/en-US/firefox/addon/dm-download-manager/), or the release's `edm-chrome-….zip` for Chrome, Brave, Vivaldi and Opera.

Then click any download link: it lands in EDM.

## What it does

| Feature | What happens |
| --- | --- |
| **Several connections at once** | A file is split into parts fetched side by side, and a slow part is helped by the others. |
| **Resume after a drop** | A lost connection, a sleep or a restart: the download goes on from where it stopped. |
| **Takes over the browser's downloads** | Click a link and it lands in EDM, not the browser. Alt-click leaves it with the browser. |
| **Videos from the page** | Play a video and click **Download video** in its corner, then pick a quality. YouTube needs nothing extra. |
| **Queues, schedule and limits** | Queues, a scheduler, a speed limit for everything or for one site, and a folder per site. |
| **Your downloads in the browser's toolbar** | The extension's popup lists what EDM is fetching, how far and how fast, and its last failure. |
| **Torrents** | Magnet links and `.torrent` files: peers found in seconds, the files you tick, sharing only when you turn it on. |
| **Checked files** | Each download's SHA-256 in its Properties, and a box to check it against the one a site gives. |
| **Connectors of your own** | A small program that finds the file on a site EDM does not know. Claude can write it for you ([how](#make-your-own-connector)). |
| **On your phone too** | The same app on Android 10 and newer: share a link to it from any app ([more](#on-your-phone-android)). |

## Screenshots

<table>
  <tr>
    <td align="center" width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/settings-dark.png">
        <img src="docs/settings.png" alt="Options, General: language, theme, text size, starting and updating">
      </picture>
      <br><sub><strong>Options</strong>: light or dark, 14 languages, a setting found by typing</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/about.png" alt="About EDM: version and licence">
      <br><sub><strong>About</strong>: EDM's version and licence</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/phone.png" width="260" alt="EDM on an Android phone: three downloads in a list with filter pills above and a bottom navigation bar">
      <br><sub><strong>On a phone</strong>: the same app, each download a card</sub>
    </td>
    <td align="center" width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-dark.png">
        <img src="docs/screenshot.png" alt="The main window: places on the left, the downloads as a table">
      </picture>
      <br><sub><strong>The main window</strong>: places on the left, every download with its size, status, time left and speed</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="docs/addurl-dark.png" alt="Add URL: an address field and Needs a sign-in, with Cancel and Next">
      <br><sub><strong>Add URL</strong>: paste a link, and say if it needs a sign-in</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/scheduler-dark.png" alt="The Scheduler: the queues, the hours downloads may run, the days of the week, and what to do when they are done">
      <br><sub><strong>The Scheduler</strong>: the hours and days a queue runs, and sleep or shut down after</sub>
    </td>
  </tr>
</table>

## Supported

| Kind | What EDM takes |
| --- | --- |
| **Web** | `http://`, `https://`, through HTTP or SOCKS5 proxies, with sign-ins and cookies |
| **FTP** | `ftp://` and FTPS |
| **Torrents** | magnet links and `.torrent` files |
| **Streams** | HLS and DASH playlists |
| **Browsers** | Chrome, Edge, Brave, Vivaldi, Opera and Firefox |
| **Systems** | Windows 10 and 11 (x64 and ARM), macOS (Apple chips and Intel), Linux on x86-64 and ARM (`.deb`, `.rpm`, AppImage, Arch), Android 10 and newer |
| **Languages** | English, Español, Português, Français, Deutsch, Italiano, Nederlands, Polski, Русский, Bahasa Indonesia, Türkçe, 简体中文, 日本語, 한국어 |

## On your phone (Android)

<img align="right" width="240" src="docs/phone.png" alt="EDM on an Android phone: the list of downloads as cards, each with its kind's picture, its name, a bar and Complete with its size; All, Unfinished, Places and Options at the bottom">

EDM runs on Android 10 and newer, with the same engine and the same window as
on a computer, laid out for a phone: each download a card, the menus in one
sheet, a button to add a link.

- **Share a link to EDM** from any app (the browser's Share, a chat), or open a
  magnet link or a `.torrent` file with it, and EDM downloads it.
- **It keeps going** with the screen off and after you switch apps, and picks
  up where it stopped if the app is closed.
- **Torrents and magnet links** find their peers in seconds.

**Install:** on the
[Releases page](https://github.com/pranavo72bex/Easy-Download-Manager/releases),
open the newest `android-v…` release and download the APK for your phone, then
open it. Android asks once to allow installs from your browser or Files app:
allow it, and tap **Install**.

| Your phone | Download this file |
| --- | --- |
| Almost every phone from the last ten years | `edm-…-arm64-v8a.apk` |
| An older phone with a 32-bit processor | `edm-…-armeabi-v7a.apk` |
| An emulator or a Chromebook | `edm-…-x86_64.apk` |
| Not sure | `edm-…-universal.apk` (larger, works on all of them) |

Each APK has a `.sha256` file beside it with its checksum, and every APK is
signed with the same key, so a new version installs over the old one and keeps
your list. Building it yourself: [docs/android.md](docs/android.md).

**Is this APK EDM's own?** Its signing certificate's SHA-256 is

```
f8:ad:24:17:39:50:d8:8c:bf:1c:df:83:05:f0:44:9f:ed:53:f3:ed:94:e9:0a:ed:8e:b8:56:0e:26:28:29:9f
```

Check it with Android's `apksigner` (in the SDK's build tools) before installing:
`apksigner verify --print-certs edm-….apk`, whose "certificate SHA-256 digest" must
read `f8ad24173950d88cbf1cdf8305f0449fed53f3ed94e90aed8eb8560e2628299f`. Any other
value is not EDM's.
<br clear="right">

## Install

### Step 1 — Download the files

Open the **[Releases page](https://github.com/pranavo72bex/Easy-Download-Manager/releases)**
and, under the newest release, open **Assets**. Download the file for your
computer, and the extension for your browser:

| Your computer | Download this file | Choose it when |
|---|---|---|
| Windows 10 or 11 | `edm_…_x64-setup.exe` | **Not sure? Take this one.** It installs EDM and starts it when you sign in. |
| Windows 10 or 11, without installing | `edm_…_x64-portable.zip` | You want EDM on a USB stick, or nothing written to the computer. |
| Windows on ARM (Snapdragon and other ARM laptops) | `edm_…_arm64-setup.exe` or `edm_…_arm64-portable.zip` | The same two, for an ARM processor. |
| Mac with an Apple chip (M1 or newer) | `edm_…_aarch64.dmg` | Most Macs from 2020 on. |
| Mac with an Intel chip | `edm_…_x64.dmg` | Older Macs. |
| Ubuntu, Debian, Linux Mint, Pop!_OS | `edm_…_amd64.deb` | `edm_…_arm64.deb` on an ARM computer. |
| Fedora, openSUSE, RHEL | `edm-…x86_64.rpm` | `edm-…aarch64.rpm` on an ARM computer. |
| Arch Linux | `edm-…-x86_64.pkg.tar.zst` | Or from the AUR, below. |
| Any other Linux | `edm_…_x86_64.AppImage` | `edm_…_aarch64.AppImage` on an ARM computer. |
| An Android phone | `edm-…-arm64-v8a.apk` | [On your phone](#on-your-phone-android) says which APK. |

| Your browser | Download this file |
|---|---|
| Chrome, Edge, Brave, Vivaldi or Opera | `edm-chrome-….zip` |
| Firefox | Nothing to download: it installs from [Firefox Add-ons](https://addons.mozilla.org/en-US/firefox/addon/dm-download-manager/) |

Every release lists each file's SHA-256 in `SHA256SUMS`, to check a download
was not changed on the way.

How the Windows installer is signed: see the [Code signing policy](#code-signing-policy).

### Step 2 — Install the app

EDM is not signed with a paid certificate yet, so your computer will warn
you the first time. That is expected; here is how to get past it.

<details>
<summary><strong>Windows</strong></summary>

1. If your browser says the file "isn't commonly downloaded" or might be
   harmful, open its downloads list and choose **Keep** (in Edge: **…** →
   **Keep** → **Show more** → **Keep anyway**).
2. Double-click `edm_…_x64-setup.exe`.
3. If you see **"Windows protected your PC"**, click **More info**, then
   **Run anyway**.
4. Click through the installer.

</details>

<details>
<summary><strong>Windows, portable (no installer)</strong></summary>

Prefer not to install anything, or want EDM on a USB stick? Download
`edm_…_x64-portable.zip` instead, unzip it anywhere and double-click
`edm-gpui.exe`. The empty file named `portable` beside it makes EDM keep its
settings and its list in a `edm-data` folder next to it and write nothing else
to the computer; delete the folder and EDM is gone. A portable EDM does not start
when you sign in. To let the browser extension hand downloads to this copy, run
`edm-gpui.exe --register` once in its folder (and again if you move it).

</details>

<details>
<summary><strong>Mac</strong></summary>

1. Double-click `edm_…_aarch64.dmg` (`edm_…_x64.dmg` on an Intel Mac).
2. Drag **EDM** into the **Applications** folder.
3. Open **Applications** and double-click **EDM**. When macOS says it cannot
   check EDM, click **Done** (or **Cancel**).
4. Open **System Settings → Privacy & Security**, scroll down, and click
   **Open Anyway** next to the message about EDM. Confirm with your password.

Always open EDM from **Applications**, not from the downloaded disk image.

</details>

<details>
<summary><strong>Ubuntu, Debian, Linux Mint</strong></summary>

Double-click `edm_…_amd64.deb` and click **Install**. Or, in a terminal in
the folder you downloaded it to:

```sh
sudo apt install ./edm_*_amd64.deb
```

</details>

<details>
<summary><strong>Fedora, openSUSE, RHEL</strong></summary>

In a terminal in the folder you downloaded it to:

```sh
sudo dnf install ./edm-*.rpm        # Fedora, RHEL
sudo zypper install ./edm-*.rpm     # openSUSE
```

</details>

<details>
<summary><strong>Any other Linux (AppImage)</strong></summary>

1. Right-click `edm_…_x86_64.AppImage` → **Properties** → **Permissions**,
   and tick **Allow executing file as program**.
2. Double-click it.

Keep the AppImage where it is once you have opened it: your browser is
told where it lives. (If you move it, open it once from its new place.)

</details>

<details>
<summary><strong>Arch Linux</strong></summary>

From the AUR, where [dm-appimage](https://aur.archlinux.org/packages/dm-appimage)
installs the release's AppImage (packaged and kept up by
[Cleboost](https://github.com/Cleboost/missing-aur), not by this project):

```sh
yay -S dm-appimage        # or paru, or any AUR helper
```

Or built from source, with the PKGBUILD in this repository:

```sh
git clone https://github.com/pranavo72bex/Easy-Download-Manager
cd Easy-Download-Manager/packaging
makepkg -si
```

</details>

### Step 3 — Open EDM once

Open **EDM** from your Start menu, Applications folder or app menu. That is
all it takes: the first time it opens, EDM tells your browsers where it is.

EDM keeps running in the tray (Windows, Linux) or the menu bar (Mac) when you
close its window, so your browser always has it to hand downloads to.

Until you add the extension, EDM shows a bar above its list with a button for
each browser: **Microsoft Edge**, **Firefox** and **Chrome and others**.
Click yours and it opens the page you add it from. (The same buttons are in
**Options › Browser**.)

### Step 4 — Add the extension

<details>
<summary><strong>Microsoft Edge</strong></summary>

EDM is on Microsoft Edge Add-ons, Microsoft's own store.

1. Open **[EDM on Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/ooafpfjpliofcdlnbdkjhonaoebcpnej)** in Edge.
2. Click **Get**, then **Add extension**.

</details>

<details>
<summary><strong>Chrome, Brave, Vivaldi and Opera</strong></summary>

1. Make a new, empty folder somewhere it can stay, such as
   `Documents/edm-extension`, and unzip `edm-chrome-….zip` into it, so that
   `manifest.json` is directly inside that folder. The zip has no folder of its
   own: unzipped in Downloads, its files land loose there. On Linux:
   `mkdir -p ~/edm-extension && unzip -o edm-chrome-*.zip -d ~/edm-extension`.
   **Do not delete this folder later** — the browser loads the extension from it.
2. Open the extensions page by typing this in the address bar:
   - Chrome: `chrome://extensions`
   - Edge: `edge://extensions`
   - Brave: `brave://extensions`
   - Vivaldi: `vivaldi://extensions`
   - Opera: `opera://extensions`
3. Turn on **Developer mode** (top right; in Edge it is on the left).
4. Click **Load unpacked** and choose the folder from step 1 (the one holding
   `manifest.json`; the browser says "Manifest file is missing" for any other).
5. Close the browser completely and open it again.

</details>

<details>
<summary><strong>Firefox</strong></summary>

EDM is on Firefox Add-ons, Mozilla's own store.

1. Open **[EDM — Easy Download Manager on Firefox Add-ons](https://addons.mozilla.org/en-US/firefox/addon/dm-download-manager/)** in Firefox.
2. Click **Add to Firefox**, then **Add**.
3. If Firefox asks, allow it to run in private windows only if you want it
   to; EDM leaves private-window downloads with the browser either way.

**If Firefox Add-ons says it is not available yet** (a new version waits
in Mozilla's review), install the copy Mozilla has already signed from the
Releases page instead. It is the same extension, and it stays installed:

1. On the **[Releases page](https://github.com/pranavo72bex/Easy-Download-Manager/releases)**,
   find the newest release with a `edm-firefox-….xpi` file and click it
   *in Firefox*.
2. Firefox asks whether to allow the site to install an add-on: click
   **Continue to Installation**, then **Add**.

On Ubuntu, where Firefox comes as a Snap, open EDM once *before* adding the
extension, so that it can tell Firefox where it is. If you installed Firefox
while EDM was already running, open EDM again (from the Start menu,
Applications folder or app menu): it connects to browsers installed since
each time you open it.

Firefox may briefly show its downloads panel when EDM takes a download; EDM
has the download. Firefox opens that panel itself for every download it
starts, sooner than EDM can hear back from the app, and does not let an
extension turn it off. When EDM's was the only download listed, the panel
closes again by itself; with older downloads listed it stays open showing
them, until you click elsewhere or press Esc.

</details>

### Step 5 — Try it

Click a download link on any website, for example a `.zip` or `.exe` file.
It appears in EDM instead of in the browser, and downloads there.

- **Download a video:** play it, move the mouse over it and click
  **Download video** in its top corner, then pick a quality. That is all:
  YouTube and most video sites work straight away, with nothing else to
  install. The very first video takes a little longer while EDM gets ready
  for videos; its row says so.
- **Hide the video panel:** click its **×**: **Hide for now**, or **Never on
  this site**.
- **A playlist or a channel:** **Add URL** with a YouTube or YouTube Music
  playlist address lists its videos with a tick each; pick the quality, or
  sound alone, and start. A channel's address (`/@name`, `/channel/…`,
  `/c/…`, `/user/…`, or one of its tabs) lists the channel's uploads.
- **The EDM icon in the toolbar** opens a small menu: whether EDM is
  connected, **Catch downloads** on or off, the video panel on this site on
  or off, and **Open EDM**. It never downloads anything by itself.
- **Download a link:** right-click it and choose **Download link with EDM**.
- **Add a link by hand:** copy it and press **Ctrl+V** (**⌘V** on a Mac) on
  EDM's list, or click **Add URL** and paste it. Web
  (`https://`), FTP (`ftp://`) and magnet links all work.
- **Drag a link** from the browser onto EDM's window to download it.
- **Unzip a finished download:** right-click a `.zip` in EDM's list and choose
  **Extract here** (a new folder beside it) or **Extract to…** (a new folder
  inside one you pick). Nothing is replaced, the zip is kept, and a zip
  with an entry that would land outside the folder, a link, or a password
  is refused whole before anything is written.
- **Save links in a folder:** in **Options › Downloads**, name a folder to
  watch. A `.url`, `.webloc` or text file of links, or a `.torrent`, saved
  there is added to EDM and moved into a `done` folder inside it (nothing is
  deleted). Leave it empty to turn it off.
- **Give a site its own folder and speed:** **Options › Advanced › Network › Sites
  with their own folder, speed and headers** (the site's subdomains are
  covered). A folder or speed you pick for one download still wins. A site
  rule can also give a **User-Agent** and **Request headers** for that site.
- **A server that wants its own User-Agent or headers:** a download's
  **Properties** has **User-Agent** and **Request headers** fields. The name
  given is sent on every request of that download in place of EDM's, and the
  headers, written `Name: value | Name: value`, go only to the download's
  own server.
- **Check a finished file:** **Properties** shows its SHA-256 and a box to
  check it against a digest you were given (MD5, SHA-256 or SHA-512).
  **Move/Rename** of several files takes a name pattern, such as
  `Trip {n} ({name})`; the endings are kept.
- **Change the language:** **View › Language** — English, Español,
  Português, Français, Deutsch, Italiano, Nederlands, Polski, Русский,
  Bahasa Indonesia, Türkçe, 简体中文, 日本語 or 한국어. EDM starts in your
  computer's language when it has it. Chinese, Japanese and Korean are drawn
  in your computer's own font for them.

## Make your own connector

A connector is a small program beside EDM that finds the file behind a link.
You give EDM a page's link, the connector answers with the file's address, and
EDM downloads it. You can have Claude write one for a site you use. It needs a
computer with [Python 3](https://www.python.org/downloads/), and an EDM that
has **Options › Connectors**.

**1. Ask Claude.** Fill in the first three lines and paste this into
[Claude](https://claude.ai):

````text
Write a connector for Easy Download Manager (EDM) for this site.

Site: example.com
A page I would paste into EDM: https://example.com/item/7
The file it should download, or how I get it by hand: the "Download" button on that page

A connector is a folder with two files.

1. manifest.json, for example:
{ "name": "My site", "entrypoint": "connector.py", "matchers": { "domains": ["example.com"] } }
- Leave out "id".
- "domains" are plain host names, with no https:// and no slash. Subdomains are included.
- If I must give a key or an option, add "settings_schema", a list such as
  [{ "key": "api_key", "type": "secret", "label": "API key" }]
  "type" is bool, string, int, select or secret. A select also has
  "options": [{ "value": "a", "label": "The first" }]. A secret has no "default".

2. connector.py, Python 3.9 or newer, standard library only. EDM starts it once for each link.
- It reads one line of JSON from standard input:
  {"url": "https://example.com/item/7", "settings": {}}
  "settings" holds what I filled in; a setting I left empty may be missing.
  "quality" is there too, but only after I made a choice.
- It prints JSON to standard output, one object on each line, and nothing else:
  {"said": "Looking for the file"}  what it is doing, as often as needed; print it with flush=True
  and then exactly one of these, which ends it:
  {"targets": [{"url": "https://files.example.com/7.zip"}]}  the file, or several files
  {"choices": [{"id": "hd", "label": "HD, 1.2 GB"}]}  I choose one, and EDM starts it again with "quality": "hd"
  {"error": "Sign in first"}  it failed, in words I can understand
- A target's "url" is http, https or ftp. It may also have "filename", "headers"
  (an object, such as {"Referer": "https://example.com/"}) and "size" in bytes.
- For the same link, give the same files in the same order every time.
- It must not download the file itself: EDM does that.
- Give each network request a timeout of 30 seconds, and turn every failure into an "error" line.
- Notes for debugging go to standard error, never to standard output.

Do not guess how the site works. If you cannot open the page, tell me what to copy from it for you.
Do not get around a paywall, a sign-in or copy protection.
Give me both files in full. Then explain in plain words what the program connects to and what it sends.
````

**2. Add it to EDM.** In **Options › Connectors** press **New connector…**,
give a name and the site, and press **Create**. EDM makes a folder with a
`manifest.json` and a `connector.py`, and opens it. Replace what is in both
with what Claude wrote.

**3. Try it.** Press **Try it…** and paste a link: EDM shows what the connector
answered, and downloads nothing. If something is wrong, give Claude the
message and what **Show log** says, and put its new files in the same folder.

**4. Switch it on.** It is off until you do. From then on, that site's links
go to it.

> [!WARNING]
> A connector runs as a program of yours: it can read, change and send whatever
> you can. Read what Claude wrote before you try it or switch it on, and add
> only connectors whose maker you trust.

A connector can also be told of each finished download, once you allow it under
**Configure**: to copy the file to a server, for example
([how](docs/connectors.md#told-of-finished-downloads)).

To add a connector someone gave you, press **Add from a folder…** and choose its
folder. [Writing a connector](docs/connectors.md) has every field and message,
for writing one yourself.

## More

<details>
<summary><strong>From a terminal</strong></summary>

```sh
edm-desktop --later https://example.com/a.iso     # add a link (starts EDM if needed)
edm-desktop --queue Nightly https://example.com/a.iso   # into the queue Nightly, not started
edm-desktop --quiet https://example.com/a.iso     # start it with nothing asked
edm-desktop --save-to ~/ISOs --name ubuntu.iso https://example.com/a.iso   # where and as what
edm-desktop /d https://example.com/a.iso /p ~/ISOs /f ubuntu.iso /n        # reference A's switches, as your scripts may already use them
```

</details>

<details>
<summary><strong>How video downloads work</strong></summary>

You do not need to install anything for video.

- **YouTube needs nothing extra.** EDM reads a YouTube page itself and
  fetches the picture and the sound on its own connections.
- **The first video from another site takes a little longer.** EDM
  downloads the part of itself that finds the video behind a site's player
  (about 35 MB, once, checked before it is kept) and keeps it up to date by
  itself, since video sites change often. The video's row says "Getting
  ready for videos (first time only)" while this happens. Every video
  after that starts straight away. It is also what EDM falls back on for a
  YouTube video it cannot read itself.
- **Picture and sound in one file.** Sites send picture and sound
  separately. EDM joins them into one file, in MP4 or WebM, at the quality
  you picked, 4K included. HLS playlists, live streams among them, and
  subtitles are handled by EDM too.

The extension sends the page's sign-in along with the video, so a site that
checks you are not a bot lets the download through.

Which video sites worked in the last daily check, signed out:

<!-- site-table:start -->
No daily check has run yet: the table is filled from the first scheduled run of
`.github/workflows/sites.yml` by `scripts/site-table.py`.
<!-- site-table:end -->

Queues, the Scheduler, the Grabber, a page's links and torrents are described in
[docs/user-guide.md](docs/user-guide.md), which EDM's **Help** menu opens.

</details>

<details>
<summary><strong>If something is not working</strong></summary>

- **Downloads still go to the browser.** Click the EDM icon in the browser's
  toolbar: it says whether EDM is connected, and if not, why. Check that
  **Catch downloads** is on there. Open EDM once (it connects itself to your
  browsers when it opens), then close the browser completely and open it
  again. If EDM shows a message at the top of its window, it says what is
  wrong.
- **Mac says EDM "is damaged", or there is no Open Anyway button.** Open
  **Terminal** and run
  `xattr -dr com.apple.quarantine /Applications/EDM.app`, then open EDM again.
- **The AppImage does not start (Ubuntu 22.04 or newer).** Run
  `sudo apt install libfuse2`.
- **File names in Chinese, Japanese or Korean show as blanks (Linux).**
  EDM draws them with a font your computer has, and this one has none for
  them. On Ubuntu or Debian run `sudo apt install fonts-noto-cjk`; the
  Fedora, openSUSE and Arch packages suggest one when EDM is installed.
- **Closing the window on KDE Plasma (or another Wayland desktop) minimizes
  it.** A program cannot hide its own window on Wayland, so EDM minimizes it
  and keeps downloading; bring it back from the task manager, or open EDM
  again. (Quit from the tray's menu or **Program › Exit**.)
- **No tray icon on Linux.** EDM's icon shows in any panel that shows
  "StatusNotifier" icons: KDE, Ubuntu's GNOME, Cinnamon, Xfce, LXQt, and
  waybar on niri, Sway or Hyprland. On other GNOME (Fedora, Debian) turn on
  the "AppIndicator and KStatusNotifierItem Support" extension. With no such
  panel, closing EDM's window quits EDM rather than hiding it where you could
  not get it back.
- **A download needs you to be signed in** (it finishes in the browser, or
  a video says to sign in or prove you are not a bot). Export your
  browser's cookies as `cookies.txt` with any "Get cookies.txt" add-on, then
  in EDM choose it under **Options › Advanced › Network › Cookies file**. EDM then
  sends those cookies itself, to the site they belong to.

</details>

<details>
<summary><strong>Uninstall</strong></summary>

First tell your browsers EDM is going, and remove its login item (Start on
login), so nothing is left pointing at a program that is not there. Quit EDM,
then run:

- **Windows:** in Command Prompt,
  `start "" /wait "%LOCALAPPDATA%\EDM\edm-gpui.exe" --unregister`, or in
  PowerShell,
  `Start-Process -Wait -NoNewWindow "$env:LOCALAPPDATA\EDM\edm-gpui.exe" --unregister`
  (`edm-desktop.exe` in an older EDM).
  EDM is a windowed program, so without `start /wait` (or `-Wait`) the prompt
  comes back before EDM has finished and what it says lands after it;
  `echo %errorlevel%` then shows 0 for success. EDM's uninstaller also runs
  this before it removes the files.
- **Mac:** `/Applications/EDM.app/Contents/MacOS/edm-gpui --unregister` (`edm-desktop` in an older EDM)
- **Ubuntu / Debian (.deb):** `edm-desktop --unregister`
- **Fedora / openSUSE / Arch:** `EDM --unregister`
- **AppImage:** `/path/to/EDM.AppImage --unregister`

It says each thing it removed. Then remove the app:

- **Windows:** Settings → Apps → **EDM** → Uninstall.
- **Mac:** drag **EDM** from Applications to the Bin.
- **Ubuntu / Debian:** `sudo apt remove EDM`.
- **Fedora / openSUSE:** `sudo dnf remove EDM` or `sudo zypper remove EDM`.
- **Arch:** `sudo pacman -R EDM`.
- **AppImage:** delete the file.
- **Extension:** remove it from your browser's extensions page.

Your settings, the download list and its history stay in EDM's own folder,
in case you install it again. Delete that folder too if you want them gone:

- **Windows:** `%LOCALAPPDATA%\edm-engine`
- **Mac:** `~/Library/Application Support/edm-engine`
- **Linux:** `~/.local/share/edm-engine`

The window's size and place are kept in one more folder:
`%APPDATA%\EDM\data` on Windows, `~/Library/Application Support/EDM` on a
Mac, `~/.local/share/EDM` on Linux.

</details>

## Status

Every change is checked before it ships: thousands of
tests on Windows, macOS and Linux, a list of 76 things a person does in its
window run in a real window on each system ([the list](docs/behaviour-contract.md)),
the Android app on emulators, and a daily look at real video sites
(the table under *How video downloads work*, in [More](#more)).

Not done yet, and said plainly:

- **Signing.** The Windows installer and the Mac app are not signed with a paid
  certificate yet, so the first start shows a warning ([Step 2](#step-2--install-the-app)).
- **Translations.** Some of the newer wording in the 13 languages besides English
  was put in by a machine pass and waits for a native reader
  ([help with one](docs/guide/translating.md)).
- **Some video sites** put a sign-in or a bot check in front of a signed-out
  visitor; EDM does not get around those.

What is being worked on next is in [docs/gaps.md](docs/gaps.md).

## Languages

EDM speaks **English, Español, Português, Français, Deutsch, Italiano,
Nederlands, Polski, Русский, Bahasa Indonesia, Türkçe, 简体中文, 日本語 and
한국어**. It starts in your computer's language when it has it, and **View ›
Language** changes it at any time, with no restart. Chinese, Japanese and Korean
are drawn in your computer's own font for them. A language missing, or a word
that reads wrong? [Translating EDM](docs/guide/translating.md) says how to mend
one or start a new one.

## FAQ

<details>
<summary><strong>Is EDM really free?</strong></summary>

Yes, for good: no ads, no trial, no account, no paid edition. It is open source
under the GPL v3, so anyone can read, check and build it.

</details>

<details>
<summary><strong>Why does my computer warn me the first time I open it?</strong></summary>

The Windows installer and the Mac app are not signed with a paid certificate
yet, so Windows and macOS do not know who made them. [Step 2](#step-2--install-the-app)
shows how to open it once; after that it opens like any other program.

</details>

<details>
<summary><strong>Does EDM send anything about me anywhere?</strong></summary>

No. It reaches other computers only to fetch what you ask it to, and to look
for a new version if you turn that on. There is no analytics and no crash
reporting. [PRIVACY.md](PRIVACY.md) has the details.

</details>

<details>
<summary><strong>A site's download still goes to the browser.</strong></summary>

Click EDM's icon in the browser's toolbar: it says whether EDM is connected and,
if not, why. **If something is not working**, under [More](#more), goes
through each cause.

</details>

<details>
<summary><strong>Can EDM download from sites that need a sign-in?</strong></summary>

Yes: the extension hands EDM the page's sign-in with the download, and a
`cookies.txt` exported from your browser works too. What a site does not let
you download, EDM does not either: it does not get around DRM, paywalls or bot
checks.

</details>

<details>
<summary><strong>How do I move my downloads to a new computer?</strong></summary>

**File › Back up EDM…** writes one file with your settings, queues, schedules,
site rules and list of downloads (sign-ins only with a passphrase). **File ›
Restore…** on the new computer reads it back.

</details>

## Help make EDM better

- **Found a bug?** [Open an issue](https://github.com/pranavo72bex/Easy-Download-Manager/issues/new/choose).
  For a download that failed, its **Copy details** puts what helps on the
  clipboard (your version and system, the server's answer; never a path,
  a sign-in or a cookie).
- **Have an idea?** Open an issue and say what you would like EDM to do.
- **Speak another language?** Read EDM in it and mend what is wrong:
  [Translating EDM](docs/guide/translating.md).
- **Write code?** [CONTRIBUTING.md](CONTRIBUTING.md) says how, and
  [AGENTS.md](AGENTS.md) where to start. A security problem goes privately, as
  [SECURITY.md](SECURITY.md) says.
- **Like it?** A ⭐ on GitHub is how other people find a free download manager.

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

<a href="https://github.com/pranavo72bex/Easy-Download-Manager/graphs/contributors"><img alt="The people who contributed to EDM" src="https://contrib.rocks/image?repo=pranavo72bex/Easy-Download-Manager"></a>

<a href="https://star-history.com/#pranavo72bex/Easy-Download-Manager&Date"><img alt="EDM's GitHub stars over time" src="https://api.star-history.com/svg?repos=pranavo72bex/Easy-Download-Manager&type=Date" width="600"></a>

## Built with

EDM is written in [Rust](https://www.rust-lang.org) from scratch. Its window is
drawn with [GPUI](https://www.gpui.rs) (from the Zed editor) and
[gpui-component](https://github.com/longbridge/gpui-component), the same code
on every system and on Android. Downloads go through
[tokio](https://tokio.rs), [hyper](https://hyper.rs) and
[reqwest](https://github.com/seanmonstar/reqwest) with
[rustls](https://github.com/rustls/rustls), torrents through
[librqbit](https://github.com/ikatson/rqbit), and the browser extension is Rust
compiled to WebAssembly with [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen).
Every crate and its licence: `Cargo.lock`, and [vendor/README.md](vendor/README.md)
for the ones carried here with changes.

## Downloads

- [The newest release](https://github.com/pranavo72bex/Easy-Download-Manager/releases): Windows, macOS and Linux, the Android app, and the Chrome extension
- [EDM on Microsoft Edge Add-ons](https://microsoftedge.microsoft.com/addons/detail/ooafpfjpliofcdlnbdkjhonaoebcpnej)
- [EDM on Firefox Add-ons](https://addons.mozilla.org/en-US/firefox/addon/dm-download-manager/)
- [Build from source](#for-developers)

## Documentation

- [User guide](docs/user-guide.md): queues, the Scheduler, the Grabber, a page's links and torrents
- [Writing a connector](docs/connectors.md)
- [How it works](docs/how-it-works.md)
- [Testing](docs/testing.md)
- [Where to start changing it](AGENTS.md)
- [Translating EDM](docs/guide/translating.md): mend a language, read one, or start a new one
- [The open work list](docs/gaps.md)
- [Privacy](PRIVACY.md)
- [What EDM protects you from](docs/guide/security.md): each guard and the test that holds it

## For developers

How EDM is built and measured: [docs/how-it-works.md](docs/how-it-works.md).
How it is tested, including in Docker: [docs/testing.md](docs/testing.md).
Where to start changing it: [AGENTS.md](AGENTS.md). The open work list:
[docs/gaps.md](docs/gaps.md).

### Run it and build it

From a clone, as with the flutter tool:

```sh
make run          # build what changed and start EDM with its window
make build        # installers for every platform this computer can build, into build/
make devices      # which platforms that is (macOS on a Mac; Linux and Windows with Docker)
make help         # everything else: test, analyze, format, qa, install
```

### How to run the test suite

The quick checks, on any computer with Rust:

```sh
cargo test --workspace
(cd crates/edm-catcher && cargo test)
```

The Docker QA stack: EDM built from this checkout, run headless against a
server that misbehaves on request (ranges or none, lying lengths, redirects,
hostile file names, files replaced mid-download, 4xx/5xx and Retry-After,
stalls, bad certificates, logins and cookies), a link that drops and slows
(toxiproxy), a small disk, video pages, and Chromium with the
extension. Everything is on a Docker network with no way out:

```sh
sh qa/run.sh                     # build and run once
QA_RUNS=3 sh qa/run.sh           # three runs in a row
QA_SCENARIOS="pause_resume disk_full" sh qa/run.sh
python3 qa/tests/run.py          # the scenarios on this computer, no Docker
                                 # (those needing the stack are skipped)
```

Reports (JSON and JUnit per run, and each container's log) go to
`qa/reports/`.

## Use it responsibly

Only download what you have the right to download. EDM does not get around
DRM, paywalls, sign-ins or any other protection: what a website does not
let you download, EDM does not either.

## Code signing policy

EDM is applying to [SignPath Foundation](https://signpath.org) for free code
signing of the Windows installer, through [SignPath.io](https://signpath.io).
Until a certificate is issued the installer is **not signed** (Step 2 says
how to open it). Once it is, this is the policy:

- Only what this repository builds is signed: the Windows installer and the
  program inside it, built from this source by GitHub Actions
  ([desktop.yml](.github/workflows/desktop.yml)). Nothing made elsewhere is
  signed with EDM's certificate.
- Committers and reviewers:
  [pranavo72bex](https://github.com/pranavo72bex) (the project's members are
  listed under [Contributors](https://github.com/pranavo72bex/Easy-Download-Manager/graphs/contributors)).
  A change from anyone else is reviewed by a committer before it is merged.
- Approvers: [pranavo72bex](https://github.com/pranavo72bex), the
  repository's owner. Every signing request is approved by hand.
- Everyone above signs in to GitHub and SignPath with two-factor
  authentication.

Privacy: EDM sends nothing about you anywhere. It reaches other computers
only to fetch what you ask it to download, and to check GitHub for a new
version (off until you turn it on). No program is downloaded and run.
See [PRIVACY.md](PRIVACY.md).

## License

EDM is free and open source under the [GNU General Public License v3.0 or later](LICENSE),
with additional terms under its section 7(b) in [NOTICE](NOTICE). It has no ads, no
accounts and no analytics, and it sends nothing about you anywhere (see [PRIVACY.md](PRIVACY.md)).

**Using EDM's code in your own project?** You may, under the GPL v3: your project must be
released under the GPL v3 too, keep the [NOTICE](NOTICE) file, and show this attribution
in your README (or wherever it shows its licence information):

> Based on [Easy Download Manager (EDM)](https://github.com/pranavo72bex/Easy-Download-Manager) by pranavo72bex

Releases up to desktop-v0.8.7 and extension v3.2.1 were published under the MIT licence.
