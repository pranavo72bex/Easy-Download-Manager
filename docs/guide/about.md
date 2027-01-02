# About EDM

About EDM says which version of EDM you have, links to the project's pages,
and checks for a newer version. Open it with **Help › About EDM** (on macOS
also **EDM › About EDM**). **Help › Check for updates** opens it and checks at
once. Asked for again while it is open, it comes to the front.

## What it shows

- **EDM**, "Version …", and "A free download manager, written in Rust."
- Links to the project's pages: **Source code**, **Licence (GPL v3)**,
  **Privacy** and **Code signing policy**. Hold the mouse over one to see
  its address; click it to open it in your browser.

## Checking for updates

- **Check for updates:** asks the project whether a newer version is out.
  Only an answer signed with the project's key is believed. The line under
  the button says where it stands:
  - "Not checked yet."
  - "Checking…"
  - "This is the newest version (…)."
  - "EDM … is available (you have …). Download its installer here."
  - "EDM … is out (this is …). It is on the project's releases page."
  - "No newer release yet (you have …)."
  - "Couldn't reach the update server: …"
- **What’s new:** opens the notes of the newer version, where there are
  some.
- **Download the update:** shown when a newer version has an installer for
  this computer. EDM downloads it like any other download and checks it
  against the digest the release gives; the status bar says "Downloading
  the update. EDM will offer to install it when it's verified."

Once the update is downloaded and checked, a bar above the list says "The
EDM update is downloaded and checked." with **Later**, which puts the bar
away, and **Install now**, which opens the installer and then exits EDM
(running downloads go on the next time EDM opens). On Linux the
second button is **Open folder**, which shows the downloaded file.

With **Options › General › Check for updates weekly** on, EDM checks by
itself once a week and opens About EDM when a newer version is out. With
**Install updates automatically** on as well, EDM downloads and checks the
newer version in the background instead, and the status bar says "EDM … is
ready. It starts the next time you open EDM." The EDM that is running is not
touched. That switch is there for the AppImage on Linux, for EDM installed by its
setup on Windows, and on macOS when your account can write to both EDM.app
and its parent folder. On macOS, portable copies, copies run from a disk
image, and copies that keep their data inside EDM.app still get the manual
update offer.

**Escape** closes the window.

## Tip of the day

**Help › Tip of the day** opens a small window with one tip about EDM.

- **Next tip:** shows the next one. **Return** does the same.
- **Close:** closes it. **Escape** does the same.
