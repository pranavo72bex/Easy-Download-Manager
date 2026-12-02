# Add trackers

Add trackers gives a torrent more trackers to find peers through, beside the ones
it lists. Open it with **Add trackers…** on a torrent's right-click menu, with one
torrent chosen. The item is greyed for a download that is not a torrent and once
the torrent has finished.

## Fields and buttons

- The torrent's name.
- A field for tracker addresses, separated by spaces or commas. Each starts with
  `http://`, `https://` or `udp://`.
- **Cancel:** closes the window and changes nothing.
- **Add:** keeps the addresses on the torrent. A running torrent uses them from
  its next start. If an address is not a tracker's, or the torrent has them all
  already, the window stays open and says so.

Behind a proxy, only the `http` and `https` trackers are used.

## Keys

- **Return** in the field is **Add**.
- **Escape**, Ctrl+W (⌘W on macOS) and the close button are **Cancel**.
