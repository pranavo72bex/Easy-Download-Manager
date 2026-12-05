# Security review: a page of the list served beyond the loopback (gaps row W25)

Written first, as the row asks, before any listener is added. Nothing here is built. The
control port today listens on 127.0.0.1 only, behind a token (`run/control.rs`); everything
below is about what changes the moment something listens on a network address.

## What is wanted

A person with EDM on a home server (`--headless`, no screen) opens a page from a phone or
laptop on their own network and sees the list, adds a link, pauses and resumes. Nothing else.
No file browsing, no settings, no deleting, no running programs.

## Who may be the attacker

1. Anyone on the same network (a guest, a hotel, a compromised device).
2. A web page in the person's own browser that talks to the address (cross-site request
   forgery, DNS rebinding).
3. Someone who saw the page's address or one device's token (a shared screenshot, a lost phone).
4. A device that is paired and later lost or sold.

Not in scope: the open internet (EDM never asks a router to open a port; the page is for the
local network, and a person who puts it on the internet by hand has been told in the setting's
words that it is not meant for that), and an attacker with a shell on the computer (they have
the token files already).

## Requirements

* **Off by default; nothing listens until it is turned on.** The setting says what it opens in
  the same sentence. Turning it off closes the listener at once and forgets every pairing.
* **A chosen address.** The person picks the interface (this computer's LAN address, never
  `0.0.0.0` unless typed): a laptop with a VPN or a second network does not open the page on
  both.
* **TLS with a key EDM makes and the client pins.** A plain `http://` page on a LAN is read by
  anyone on it. EDM makes a self-signed key at the first turn-on; pairing shows its
  fingerprint, and a client keeps it. A key that changes is refused by the client.
* **Pairing, not a shared password.** Pairing shows a one-time code (six words or a QR code) in
  EDM's window that expires in two minutes and works once. A device that presents it gets its
  own token of rights "read and add" (`control.add.token`'s rights, `Rights::Add`): never
  "everything". Tokens are 256 bits from the operating system's generator, kept as a hash.
* **Revocation.** Options lists each device, when it was last used and its address, with Revoke.
  A revoked token stops at the next request. Turning the page off revokes all.
* **A rate limit and a lock.** Five wrong codes or tokens in a minute from an address block that
  address for ten minutes, and the window says so. No answer differs between "no such token"
  and "wrong token".
* **Origin and Host checks.** A request whose `Host` is not the address EDM is served on, or
  whose `Origin` is present and is not that address, is refused: this ends DNS rebinding and
  cross-site forgery. The token travels in a header, never in a cookie, so a page cannot ride the
  browser's own credentials. The page sends `Content-Security-Policy: default-src 'self'`, no
  inline script and no third-party resource, and `X-Frame-Options: DENY`.
* **The same rights code as the loopback.** The remote listener calls the control port's
  `Rights` check; it is not a second list of what a client may do. Only `queue.list`,
  `downloads.add`, `downloads.pause` and `downloads.resume` are reachable; the rest answer "this
  device may not do that".
* **What an added address may reach.** A device that adds `http://192.168.1.1/` makes EDM ask
  the router: the same rule as a link caught in a browser applies (EDM's inward-redirect and
  private-address rules, `redirects.rs`), and the setting offers "downloads added from other
  devices may only reach the internet" (on by default).
* **A trace.** Every request is in "Activity from scripts" (`control::activity`) with the
  device's name; the parameters are never kept.
* **No secrets out.** `queue.list` for a remote client leaves out addresses' userinfo and query
  strings, cookies, headers and passwords, as the loopback's list does for an assistant that has
  only the read token. Downloaded files are never served.
* **Limits.** At most 8 paired devices, 4 connections each, a request body at most 64 KiB, an
  idle connection closed after 30 seconds, a handshake that does not finish in 5.

## Residual risks (said in the setting, not hidden)

* A paired device holds "read and add" until revoked: it can fill the disk with downloads. The
  existing disk-space and queue limits apply.
* Whoever holds the unlocked paired phone can use it. The same is true of the phone's own app.
* The listener's code is new attack surface: a parse error in the request line is a remote bug.
  It is small (one route table, no templates, no uploads) and is a fuzz target before it ships
  (`fuzz/`, gaps row H11).

## Build order

1. The listener with TLS, pairing, tokens with rights and the rate limit, with no page: a
   client of its own in the tests (a network test over 127.0.0.1 with another Host header
   proves the Host check).
2. Options › Remote: the switch, the interface, the device list and Revoke (a window change: a
   contract row, its check and golden).
3. The page: list, Add, Pause, Resume. Plain HTML and one script file served by EDM itself.
4. The fuzz target and the audit of the finished listener by a second reviewer before the
   setting is shown.
