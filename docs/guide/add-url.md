# Add URL

Add URL takes the address of something to download. Open it with **Tasks ›
Add URL…**, the toolbar's **Add URL** button, the tray icon's **Add URL…**,
or Ctrl+N (⌘N on macOS).

Quicker still: with one link copied, press **Ctrl+V** (**⌘V** on a Mac) on the
list, and it starts.

If the clipboard holds a link when it opens, the link is already in
**Address**, selected, so a link you paste or type replaces it. Asked for
again while it is open, Add URL comes to the front as it stands.

## Fields and buttons

- **Address:** the link to download. EDM takes addresses that start with
  `http://`, `https://`, `ftp://` and `magnet:?`. The path of a `.torrent` file on this
  computer is taken too. A plain `http://` address to a site on the internet is tried as
  `https://` first, so the file comes encrypted where the site offers it;
  EDM keeps `http://` only when the secure address does not answer within
  five seconds (an address on this computer or your local network is taken
  as typed).
- **Recent:** the addresses you added here before, newest first, to pick
  again. Shown only when there are some. An address whose query holds a
  password, token, key, signature or session is never kept here.
- "The … connector takes this link": a [connector](options-connectors.md) says
  what is behind the address. It is asked once you stop typing. Where it offers
  several, **Quality** lists them: click one. Its first is taken otherwise.
- **Clear history:** forgets the Recent list.
- **Needs a sign-in:** tick it to show **User name** and **Password**. The
  login and password go into the address EDM downloads.
- **Cancel:** closes Add URL and adds nothing.
- **More options…:** opens [Download details](download-details.md) for the address,
  to choose its folder or name, or to add it for later.
- **Download:** sends the address on (see below).

## What Download does

- One address, or several separated by spaces, is added and starts at once,
  into the folder its kind goes to, under the name the server gives.
- A YouTube playlist address opens [Playlist](playlist.md).
- An address already in the list does what **Options › General › Address
  already added** says (see [Questions EDM asks](questions.md#an-address-already-in-the-list)).

When Download cannot go on, Add URL stays open, says why under the fields, and
selects the address so you can type a new one:

- "Type or paste the address of what to download." The field is empty.
- "That isn't a link EDM can download. Paste a web address like
  https://example.com/file.zip." It does not start with one of the
  beginnings above.
- "That looks like two links. Add one at a time, or use Add links from
  clipboard." Two addresses run together, or mixed with other words.

The warning goes as soon as you change the address.

An address whose site name is written with letters of another alphabet that look like Latin
ones (a Cyrillic "а" in "apple.com") is said under the field as you type it: "Look-alike
letters from another alphabet: the real name is xn--…". It may not be the site it seems. Such a
name is shown in its `xn--` form everywhere in EDM, and Download details says the same line.

## Keys

- **Return** in any field is **Download**.
- **Escape**, Ctrl+W (⌘W on macOS) and the window's close button are
  **Cancel**.
