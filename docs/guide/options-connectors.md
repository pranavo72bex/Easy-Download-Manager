# Options › Connectors

This page is on a computer only: a phone has no connectors.

"A connector is a program beside EDM that finds or fetches a link’s file. The first one here that takes a link gets it."
**Video pages** comes with EDM and reads YouTube's pages: it can be switched off, not removed.

One of your own is a folder with a `manifest.json` that names its program and
the links it takes. **Add from a folder…** copies it into `connectors`, in
EDM's own folder; it starts off. At most 2,000 files and 200 MiB, and links in
it are left out. One that is wrong is not added, and the page says why. One
that is there already has to be removed first.

**New connector…** asks for a **Name** and a **Site**, such as `example.com`.
**Create** makes a folder with a `manifest.json` and a small Python program
that already takes the site's links, and opens it for you to change. It starts
off too. A name that is there already gets a number after it. [Writing a
connector](../connectors.md) says what to change.

For each one:

- **Its switch** turns it on or off. One of your own is asked about first:
  "This program runs with your rights. Switch it on only if you trust who made it."
  **Switch on** says yes.
- **Remove…**, for one of your own, asks first:
  "Its folder is deleted, with its settings, its saved passwords and all it kept."
  **Remove** ends it and does so.
- **Under its name:** its version; "Comes with EDM" or "Added by you";
  "Active", "Off" or "Error"; and what it takes, such as "… links", an
  ending such as `.torrent`, or a site.
- **Move up** and **Move down** change which is asked first.
- **Show log** opens what the program wrote. It is grey until there is
  something to read.
- **Try it…** asks for an **Address** and, with **Try it**, shows what the
  program answers to it under "It answered:", or what is wrong, and the end of
  what it wrote under "Its log ends with:". Its manifest is read again first,
  so a change to it counts at once. Nothing is downloaded, and one that is off
  stays off: that is asked about first, as its switch is, and **Go on** says
  yes. Meanwhile it says "Asking it…"; **Close** ends it.
- **Its sign-in**, under **Configure**, only where its manifest asks for
  cookies: "Give … my sign-in to the site of each link it takes". It starts
  off, and a click is kept at once.
  "The program can then act as you on that site."
- **Finished downloads**, under **Configure**, only where its manifest asks for
  them: "Tell … about each finished download". It starts off too.
  "The program is given its name, place, size and link." What it says went wrong
  is shown over the list; the download stays finished.
- **Configure** opens its settings under it, where it has any; pressed again,
  it closes them and forgets what was not saved. **Save** keeps them, and so
  does closing Options with OK or Done. A value that does not fit is not
  saved, and its box says why: "Write a whole number", "From … to …",
  "… or more", "… or less" or "Choose one". A password or key is kept in the
  system's own store for passwords; its box then says only "Saved". Typing
  replaces it, and emptying what you typed there forgets it. The settings of EDM's own
  two are below; those are kept at once, as the rest of Options.

What may be said here:

- "It kept stopping. Switch it off and on to try it again." Its program ended
  or gave no answer several times, so EDM asks it nothing more.
- "Not switched on: a script was driving the window a moment ago; click again":
  what makes EDM run a program is yours to set, not a script's. Of a trial it
  says "Not tried: a script was driving the window a moment ago; click again".
- "… asks to choose again after a choice", on a download: the program gave
  choices once more when it had been told which one to fetch.
- "… no longer names this file", on a download: the link named many files, each
  a row, and now names fewer. Look at the link's page, and remove the row if the
  file is gone.
- "Needs the … connector, which is off", on a download: that connector says where
  its file is, so it waits. Switch the connector on here, and it goes on by
  itself.
- "Needs the … connector, which is not on this computer", on a download: the
  connector was removed. Add it again, and it goes on.
- "Needs the … connector, which keeps failing", on a download: switch the
  connector off and on here to try it again.
- "Its manifest does not take this link, so EDM would not ask it.": the trial
  asked all the same; `matchers` in its `manifest.json` is what to change.

## Video pages' settings

**Configure** under **Video pages** has them. On a phone they are on
[Downloads](options-downloads.md) and [General](options-general.md).

- **Ask where to save videos:** "Shows Download details before a video from
  a page starts." Off, a video you pick in the browser's **Download video**
  starts without asking.
- **Video quality:** the quality a video is downloaded at unless you pick
  another: **Best available**, **Up to 1080p**, **Up to 720p**, **Up to
  480p** or **Audio only**. See [Videos and their qualities](videos.md).
- **Sound language:** **The video’s own** (at first), or a language by its
  own name: English, Español, Français, Deutsch and others. "Where a video
  has its sound in several languages, this one is taken; where none speaks
  it, the video's own." A dubbed video (a YouTube video with dubs, or a
  stream offering several sound tracks) is saved with the one chosen.
- **Embed subtitles in videos from player pages:** "A video's subtitles are
  saved inside its file, to turn on in your player."
- **Save streams that arrive as .ts as MP4:** "Streamed videos are saved as
  MP4 files, which more players open."
- **Prefer H.264:** on at first. "Above 1080p a video often comes as AV1 or
  VP9, which some players cannot open. With this on, the tallest H.264
  picture is taken instead."

## BitTorrent's settings

**Configure** under **BitTorrent** has them. On a phone they are on
[Advanced](options-advanced.md).

- **Block the peers listed at this address (optional):** "A list in the P2P
  format, plain or gzipped, on the web or on this computer. One on the web
  is fetched through the proxy and read again once a day; a torrent stops,
  saying why, if the list can't be read."
- **Keep sharing a finished torrent:** "Its files stay where they are, and
  other peers are sent them until it has sent the times its size below, or
  for the minutes below, whichever comes first. Off, a torrent stops once
  its files are whole." It is off unless you turn it on, since sharing sends
  from your connection.
  - **Until it has sent (times its size)**
  - **For at most (minutes)**
  - **Send at most (KB/s, 0 for no limit)**
- **Tell peers as little as possible about EDM:** "Peers and trackers are
  given a plain name and a random id, with no version, instead of EDM’s own.
  A tracker that refuses unknown clients may then refuse the torrent." Off at
  first.
- **Ask the router to open a port for torrents:** "Lets peers reach EDM
  through the router, so torrents go faster. Off, EDM still downloads,
  reaching peers itself. Not used behind a proxy or with no public
  discovery." On at first.
- "The first torrent makes Windows ask whether EDM may use public and private
  networks. Allowed, other peers can reach EDM and torrents go faster;
  refused, EDM still downloads, reaching peers itself. Change it later in
  Windows Security, Firewall, Allow an app through firewall."

On Windows these stand first:

**Magnet links open with:** and **.torrent files open with:** say which
program Windows opens them with: EDM, **another program**, **nothing yet**,
or **the app chosen in Windows’ Default apps**. It says **Looking…** while
it asks Windows.

- **Use EDM for magnet links** and **Use EDM for .torrent files** make EDM the
  program that opens them.
- **Give magnet links back** and **Give .torrent files back** return them to
  the program that had them before.
- "EDM keeps what another program had, and can give it back. Where Windows'
  Default apps has a choice, that choice decides: change it in Settings,
  Apps, Default apps."
- "The first magnet link you click may make Windows ask which app opens it:
  choose EDM there. EDM can't answer for you."
