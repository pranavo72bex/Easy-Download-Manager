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
- **Configure** opens its settings under it, where it has any; pressed again,
  it closes them and forgets what was not saved. **Save** keeps them, and so
  does closing Options with OK or Done. A value that does not fit is not
  saved, and its box says why: "Write a whole number", "From … to …",
  "… or more", "… or less" or "Choose one". A password or key is kept in the
  system's own store for passwords; its box then says only "Saved". Typing
  replaces it, and emptying what you typed there forgets it. BitTorrent's opens its settings on
  the [Advanced](options-advanced.md) page.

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
