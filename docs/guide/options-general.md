# Options › General

How EDM looks, starts and talks to you. See [Options](options.md) for how
the window works.

Each change is used and kept as you make it: the page says **Auto-saved** beside its name.
**Done** closes the window; **Cancel** puts back what the settings were when it opened.

## Appearance & Language

- **Language:** the language of EDM's window, from the languages EDM has.
- **Theme:** **Auto** follows the computer's (or the phone's) light or dark
  setting as it changes; **Light** and **Dark** keep one.
- **Color:** the colour of the progress bars, switches, the chosen place and links:
  **Multicolor** (EDM's own blue), Blue, Purple, Pink, Red, Orange, Yellow, Green or
  Graphite. Every window takes it at once.
- **Text size:** how large everything in EDM's windows is drawn: 60%, 80%,
  100%, 120%, 150% or 200%. Drag the slider or click a percentage. It is used at once,
  in every window, and kept even if you then click Cancel. **View › Larger**
  and **Smaller**, and Ctrl with + and −, step through the same sizes. Where the
  toolbar's buttons no longer fit across the window, those at its end go under
  **More** (three dots) at the right.
- **Show menu bar** (on a computer): the menus Tasks, File, Downloads, View and Help in the
  macOS menu bar, or across the top of the window on Windows and Linux. Off at first: the
  toolbar, a download's right-click menu and Options hold what they hold, and every key works
  without them. On a phone, the same commands are under **More options** at the foot of
  Options' list of pages.

## Starting and updating

- **Open at sign-in:** EDM starts when you sign in to the computer.
- **Lock EDM** (on a phone): "EDM asks for your phone’s fingerprint, face,
  pattern or PIN when it opens, and shows nothing in the recent apps. A
  phone with no screen lock set leaves EDM open." Off at first. EDM is
  covered ("EDM is locked", with **Unlock**) when it opens and again when it
  has been out of sight for half a minute; downloads go on meanwhile.
- **On close:** what closing EDM's window does. **Ask me**
  asks each time, **Keep running in the tray** keeps EDM downloading with its
  icon in the tray, **Exit EDM** quits.
- **Address already added:** what happens when you add, or
  the browser sends, an address that is in the list already: **Show it** at
  first. **Ask me**
  asks (see [Questions EDM asks](questions.md); its **Remember my choice**
  sets this), **Show it** chooses the download that has it, **Download
  again** adds it as a new download, **Replace the old file** downloads it
  again and replaces the old file once the new one is whole.
- **File already exists:** what happens when a download from
  another address is the same file as a finished download or a file in the
  folder (its name and size): **Show it** at first. **Ask me** asks (see [Questions EDM
  asks](questions.md); its **Remember my choice** sets this), **Show it**
  shows the one already here and downloads nothing, **Download again**
  downloads it beside it.
- **Check for updates weekly:** EDM asks the project's release page
  once a week whether there is a newer EDM (see [About EDM](about.md)).
- **Install updates automatically** (off at first): a newer EDM the weekly
  check finds is downloaded and checked in the background, and is the one
  that starts the next time you open EDM. The switch is available for the
  Linux AppImage, EDM installed by its setup on Windows, and macOS copies
  where your account can write to both EDM.app and its parent folder. On
  macOS it is hidden for portable copies, copies run from a disk image,
  and copies that keep their data inside EDM.app.

## Sounds

- **Play a sound when a download finishes** and **Play a sound when a
  download fails**: the usual sound, or one of your own.
- "A sound file of your own for each, or empty for the usual sound (.wav)."
  There is a field for each of **Download complete**, **Download failed**,
  **Queue started** and **Queue finished**. **Choose…** picks a WAV file;
  **Play** plays the one set.
- **Use the Mica backdrop** (Windows 11 only): "Lets the desktop show
  faintly through the window, as Windows' own apps do." It is used from
  EDM's next start.

## Pop-ups

- **Show progress when a download starts** (on a computer, off at first): a
  small window you can resize, with the download's name, how much of it is
  done, its speed and time left, its parts, and its speed over the last
  minute. **Stop** and **Resume** are in it, and **›** goes to the next
  running download. It closes after the last one. Closed by you, it stays
  closed until another download starts; double-click a download that is
  running or stopped to open it again. While this is on, a download from the
  browser opens this window alone, not EDM's main one. It opens at the size
  you left it. The pin keeps it over other windows until you turn it off,
  after a restart too (not under Wayland).
- **Show a message when a download finishes:** the
  [Download complete](download-complete.md) window.
- **Offer to download links I copy:** "EDM looks at what you copy and offers
  to download any link."
- **Take a copied link at once, without offering it first:** a link you copy
  opens Download details straight away instead of being offered in a bar.
  Greyed while the one above is off.
- **Ask where to save browser downloads:** "Shows Download details before a
  download from your browser starts." Off, a download the browser hands over
  starts at once.
- On a phone, **Ask where to save videos** stands here too: see
  [Video pages' settings](options-connectors.md#video-pages-settings).
- **Start downloading while Download details is open:** "The file is fetched
  while you choose where it goes; Start now puts it there, Cancel removes
  it."
- **Offer a new link when a download’s link has expired:** "Asks you to
  click the file again on its page, to get a link that works." See
  [Update download link](update-link.md).

## Adding and keeping files

- **Keep the file’s date from the server:** "A saved file gets the date the
  website gives it, not today's."

## The list

**Double-clicking a download** in the list (on the phone, **Tapping a download**): **shows its properties**,
**opens the file**, or **opens its folder**.

## Settings file

- **Save settings to a file…** writes EDM's settings to a file you choose
  (`edm-settings.json`), to carry to another computer. It says "Saved to …,
  without any password.": passwords are never written to it.
- **Load settings from a file…** reads such a file into this window. It
  says "Loaded. Look them over, then OK to use them.": nothing is used until
  you click OK.
- If the file cannot be written or read, EDM says "… could not be written:
  …" or "… couldn't be read: …" with the reason.
