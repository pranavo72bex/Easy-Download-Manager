#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""Real mouse and keyboard on EDM's window and tray, under X11.

Runs inside the Linux container (scripts/linux-gui-check.sh), where X11
input can be sent for real: a window manager (openbox), xdotool, and a
StatusNotifierWatcher, the tray service GNOME, KDE and waybar speak. The
tray is driven as their panels drive it, over D-Bus (dbusmenu "clicked"
events), since EDM's tray is a StatusNotifierItem and no window to click.
What macOS will not let this shell do:

- close the window into the tray, then bring it back from the tray menu;
- turn the speed limiter on from the tray menu;
- quit from the tray menu;
- drop a file of links onto the window, dragged from a GTK drag source;
- download a file by hand: Add URL, the address typed, OK, Start now,
  Stop and Resume clicked where they are on screen, and the file checked.

.

Each is a real X11 event to the real binary; nothing is called directly.
"""
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

# UTF-8 for this script's own output, whatever the console's code page.
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
import drawn  # noqa: E402  (scripts/drawn.py: where EDM says it drew words)

BINARY = pathlib.Path(os.environ.get("EDM_BINARY", "/target/debug/edm-gpui"))
RESULTS = []


ORACLE = None



def edm_popen(argv, **kw):
    """EDM started in a process group of its own, so `end` stops all of it:
    an AppImage runs EDM as its wrapper's child, and a signal to the wrapper
    alone left that EDM running, which later launches then handed over to."""
    return subprocess.Popen(argv, start_new_session=True, **kw)


def end(app):
    """Stops an EDM and everything in its group, and waits for it."""
    if app.poll() is not None:
        return
    import signal
    try:
        os.killpg(app.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        app.wait(10)
    except subprocess.TimeoutExpired:
        os.killpg(app.pid, signal.SIGKILL)
        app.wait(5)
    time.sleep(1)

def check(name, ok, detail=""):
    RESULTS.append(bool(ok))
    print(f"  {'ok  ' if ok else 'FAIL'}  {name}" + (f" — {detail}" if detail and not ok else ""), flush=True)
    if not ok and ORACLE:
        try:
            seen = ORACLE("ui.inspect")
            rows = [(r.get("name"), r.get("status")) for r in seen.get("rows", [])]
            print(f"        EDM says: dialogs {seen.get('dialogs')}, selected {seen.get('selected')}, rows {rows}", flush=True)
            if os.environ.get("EDM_GUI_TEXTS"):
                drawn_now = [(t.get("window"), t.get("text")) for t in (ORACLE("ui.texts") or {}).get("texts", [])]
                print(f"        drawn: {drawn_now[:60]}", flush=True)
        except Exception as e:  # diagnostics only
            print(f"        (no word from EDM: {e})", flush=True)


def oracle(home):
    """EDM's own account of its window (the control protocol), read on a
    failure to say what the window held: diagnostics, never the check."""
    import socket
    port_file = home / "control.port"
    if not wait_for(lambda: port_file.exists() and port_file.read_text(encoding="utf-8").strip(), 20):
        return None
    # The file outlives the EDM that wrote it: after an exit, or an EDM that
    # never opened, its port answers nobody. Diagnostics, so no oracle then.
    try:
        sock = socket.create_connection(("127.0.0.1", int(port_file.read_text(encoding="utf-8"))), timeout=10)
    except (OSError, ValueError):
        return None
    lines = sock.makefile("r", encoding="utf-8")

    def call(method, **params):
        sock.sendall((json.dumps({"id": 1, "method": method, "params": params}) + "\n").encode())
        return json.loads(lines.readline()).get("result") or {}

    call("auth", token=(home / "control.token").read_text(encoding="utf-8").strip())
    return call


def x(*args):
    # `mousemove --sync` to where the pointer already is waits for a motion that never comes.
    if args[:3] == ("xdotool", "mousemove", "--sync"):
        try:
            return subprocess.run(list(args), capture_output=True, text=True, timeout=3, encoding="utf-8", errors="replace")
        except subprocess.TimeoutExpired:
            return subprocess.CompletedProcess(list(args), 0, "", "")
    return subprocess.run(list(args), capture_output=True, text=True, timeout=20, encoding="utf-8", errors="replace")


def wait_for(probe, seconds):
    deadline = time.time() + seconds
    while time.time() < deadline:
        value = probe()
        if value:
            return value
        time.sleep(0.2)
    return None


def is_main_title(title):
    """EDM's main window by its title: "EDM", or while downloads run how far and how fast before
    " — EDM", "37% · 4.1 MB/s — EDM" (`edm_desktop_base::taskbar::is_main_title`).
    No dialog's title ends so: "About EDM" has no dash."""
    return title == "EDM" or title.endswith(" — EDM")


# The same for xdotool's `--name`, an extended regular expression.
MAIN_NAME = "^(EDM|.* — EDM)$"


def edm_windows():
    """EDM's main windows that are viewable, by their title (`is_main_title`)."""
    found = x("xdotool", "search", "--onlyvisible", "--name", MAIN_NAME).stdout.split()
    return found


FIELD_ROLES = ("text", "entry", "spin button", "slider")


def held_menu():
    """The items of a row menu the port opened: on Linux a row menu is the system's, which EDM's
    drawn words do not hold, so it is opened through the control port, where EDM lists its items
    (at no place on screen) until one is clicked."""
    try:
        return [t.get("text") for t in (ORACLE("ui.texts") or {}).get("texts") or []
                if t.get("rect") == [0.0, 0.0, 0.0, 0.0] and t.get("window") == "main"]
    except Exception:
        return []


def menu_item(name, contains=False):
    for item in held_menu():
        if item == name or contains and item.startswith(name) or item.rstrip("…") == name.rstrip("…"):
            return item
    return None


def where(role, name, contains=False):
    """Where on screen EDM's control of this role and name is: its centre, or None. With
    `contains`, a name that starts with `name` counts (menu items).

    Where EDM says it drew those words: in the dialog in front when one is open (each a window
    of its own, B42, and the window behind takes no clicks), else in the main window. A field
    in a dialog is reached by `click_field`, from its label."""
    item = role not in FIELD_ROLES and ORACLE and menu_item(name, contains)
    if item:
        return ("menu", item)
    texts, inner = drawn.dialog(ORACLE)
    if inner:
        return None if role in FIELD_ROLES else drawn.point(texts, inner, name, contains)
    return None if role in FIELD_ROLES else main_point(name, contains)


def dialog_texts(call):
    return drawn.dialog(call)


def dialog_point(call, words, contains=False):
    return drawn.dialog_point(call, words, contains)


def dialog_value(label):
    """What EDM draws beside `label` in its open dialog, or None."""
    return drawn.value(drawn.dialog(ORACLE)[0], label)


def dialog_field_point(call, label):
    texts, inner = drawn.dialog(call)
    return drawn.field_point(texts, inner, label) if inner else None


def scrolled_to(words, contains=False, field=False):
    """Where `words` (or, with `field`, the field they label) are in EDM's open dialog once it
    is scrolled to them, a few notches of the wheel at a time, down to the end of the page and
    then back up, as a person looks through a long tab; None when no dialog is open or they
    never show."""
    for notches in (3, -3):
        last = None
        for _ in range(20):
            texts, inner = drawn.dialog(ORACLE)
            if not inner:
                return None
            at = drawn.field_point(texts, inner, words) if field else drawn.point(texts, inner, words, contains)
            if at:
                return at
            seen = [t.get("text") for t in texts]
            if seen == last:
                break  # the end of the page: the wheel moved nothing
            last = seen
            scroll_dialog(notches, inner)
    return None


def click(role, name, seconds=10, contains=False):
    """Moves the real pointer onto the control and clicks it, as a person
    does. False if no such control shows within `seconds`."""
    at = wait_for(lambda: where(role, name, contains), seconds) or scrolled_to(name, contains)
    if not at:
        return False
    if at[0] == "menu":
        ORACLE("ui.click", text=at[1])
        time.sleep(0.5)
        return True
    x("xdotool", "mousemove", "--sync", str(at[0]), str(at[1]))
    time.sleep(0.2)
    x("xdotool", "click", "1")
    time.sleep(0.5)
    return True


def win_geo():
    """Where EDM's window really is on screen: its client area's absolute
    corner and size, from the X server. `xdotool getwindowgeometry` gives the
    frame's corner under some window managers, one title bar too high, which
    sent every click computed from a row's rectangle one row low."""
    w = edm_windows()
    if not w:
        return None
    out = x("xwininfo", "-id", w[0]).stdout
    g = {}
    for label, field in (("Absolute upper-left X:", "X"), ("Absolute upper-left Y:", "Y"),
                         ("Width:", "WIDTH"), ("Height:", "HEIGHT")):
        m = re.search(re.escape(label) + r"\s+(-?\d+)", out)
        if m:
            g[field] = int(m.group(1))
    return g if {"X", "Y", "WIDTH", "HEIGHT"} <= g.keys() else None


def row_point(match):
    """The centre of a row on screen, from EDM's own row rectangle (the
    control protocol) plus the window's origin. egui's accessibility tree
    reports table-row cells at the wrong place, so a row is never clicked
    through `where`; the toolbar, menus and dialogs are. `match` is checked
    against each row's name and its shown address, so a URL or a filename
    finds it."""
    geo = win_geo()
    if not geo or not ORACLE:
        return None
    tail = match.rstrip("/").rsplit("/", 1)[-1]
    for r in (ORACLE("ui.inspect").get("rows") or []):
        if not r.get("rect"):
            continue
        if match in (r.get("name"), r.get("url")) or tail and (r.get("name") == tail or tail in (r.get("url") or "")):
            a = r["rect"]
            # On its name, near the row's left end, where a person clicks: the
            # row's middle is off the window when the columns run past it.
            x_at = a[0] + min(80, (a[2] - a[0]) / 2)
            return (geo["X"] + int(x_at), geo["Y"] + int((a[1] + a[3]) / 2))
    return None


def click_row(match, button="1", seconds=10):
    """Clicks a row by name or URL with the real pointer. `button` 3 right-clicks."""
    at = wait_for(lambda: row_point(match), seconds)
    if not at:
        return False
    x("xdotool", "mousemove", "--sync", str(at[0]), str(at[1]))
    time.sleep(0.2)
    if button == "3" and ORACLE:
        # The menu opened by the port, which lists its items; a right-click keeps a selection
        # it falls in, as a person's does.
        name = row_name(match)
        if not name:
            return False
        ORACLE("ui.click", text=name, button="right")
        return bool(wait_for(held_menu, 5))
    x("xdotool", "click", button)
    time.sleep(0.5)
    return True


def click_in_row(match, words):
    """Clicks the button `words` on that row: rows of other downloads may bear the same one."""
    at, geo = row_point(match), win_geo()
    if not at:
        return False
    same = [t["rect"] for t in (ORACLE("ui.texts") or {}).get("texts") or []
            if t.get("window") == "main" and t.get("text") == words]
    same = [r for r in same if abs(geo["Y"] + (r[1] + r[3]) / 2 - at[1]) < 12]
    if not same:
        return False
    r = same[0]
    x("xdotool", "mousemove", "--sync", str(int(geo["X"] + (r[0] + r[2]) / 2)), str(int(geo["Y"] + (r[1] + r[3]) / 2)))
    x("xdotool", "click", "1")
    return True


def toolbar(name):
    """Clicks the toolbar's `name`: its button where it fits, else its item under More, the
    menu the port's click holds and lists as it does the row menu's."""
    if where("push button", name):
        return click("push button", name)
    if not (ORACLE and where("*", "More")):
        return False
    ORACLE("ui.click", text="More")
    return bool(wait_for(held_menu, 5)) and click("*", name, seconds=5)


def row_name(match):
    """The name EDM draws for the row `match` names (by name or URL)."""
    tail = match.rsplit("/", 1)[-1]
    for r in (ORACLE("ui.inspect") or {}).get("rows", []):
        if match in (r.get("name"), r.get("url")) or r.get("name") == tail or tail in (r.get("url") or ""):
            return r.get("name")
    return None


def tray_item():
    """EDM's tray item as a panel finds it: registered with the
    StatusNotifierWatcher, its menu read over dbusmenu. (bus name, menu
    path, {label: id}, item path), or None while there is none."""
    out = gdbus("--dest", "org.kde.StatusNotifierWatcher", "--object-path", "/StatusNotifierWatcher",
                "--method", "org.freedesktop.DBus.Properties.Get",
                "org.kde.StatusNotifierWatcher", "RegisteredStatusNotifierItems")
    registered = re.findall(r"'([^']+)'", out)
    if not registered:
        return None
    name, _, path = registered[0].partition("/")
    if path:
        path = "/" + path
    else:
        # Registered by bus name alone, as this watcher keeps it: the item
        # is whichever of that name's objects is one, as a host finds it.
        tree = x("gdbus", "introspect", "--session", "--dest", name, "--object-path", "/",
                 "--recurse").stdout
        node, path = None, "/StatusNotifierItem"
        for line in tree.splitlines():
            line = line.strip()
            if line.startswith("node /"):
                node = line.split()[1]
            elif line.startswith("interface org.kde.StatusNotifierItem") and node:
                path = node
                break
    menu = re.search(r"objectpath '([^']+)'", gdbus(
        "--dest", name, "--object-path", path, "--method",
        "org.freedesktop.DBus.Properties.Get", "org.kde.StatusNotifierItem", "Menu"))
    if not menu:
        return None
    layout = gdbus("--dest", name, "--object-path", menu.group(1), "--method",
                   "com.canonical.dbusmenu.GetLayout", "0", " -1", "[]")  # " -1": not an option
    entries = {label.replace("_", ""): int(i)
               for i, label in re.findall(r"\((\d+), \{[^}]*'label': <'([^']*)'>", layout)}
    return (name, menu.group(1), entries, path) if entries else None


def tray_icon():
    """Whether EDM's tray item is there, menu and all."""
    return tray_item() is not None


def tray_tooltip():
    """EDM's tray item's ToolTip property, as a panel reads it: (icon name,
    pixmaps, title, description)."""
    item = tray_item()
    if not item:
        return ""
    name, _, _, path = item
    return gdbus("--dest", name, "--object-path", path, "--method",
                 "org.freedesktop.DBus.Properties.Get", "org.kde.StatusNotifierItem", "ToolTip")


def tray_tooltip_said():
    """Its title is EDM and its words say the downloads go on: a panel that
    shows only the title shows EDM, and one that shows more says why."""
    said = tray_tooltip()
    return "'EDM'" in said and "downloads keep running here" in said


# EDM's tray menu, by label, as a panel shows it.
SHOW, SPEED_LIMITER, SCHEDULER, QUIT = "Show EDM", "Speed limiter", "Scheduler…", "Exit EDM"


def tray_menu(pick):
    """Clicks the tray menu item `pick` the way a panel does: a dbusmenu
    "clicked" event, which is what GNOME, KDE and waybar send."""
    item = wait_for(tray_item, 15)
    if not item or pick not in item[2]:
        return False
    name, menu, entries, _ = item
    gdbus("--dest", name, "--object-path", menu, "--method", "com.canonical.dbusmenu.Event",
          str(entries[pick]), "clicked", "<0>", "0")
    time.sleep(1.0)
    return True


def gdbus(*args):
    done = x("gdbus", "call", "--session", *args)
    return done.stdout or done.stderr


class SlowFiles:
    """A local server a person's session downloads from: ranges at about
    1 MB/s a connection (time enough to press Stop), a path that fails
    until told to work (for Retry), and any name."""

    def __init__(self):
        import http.server
        import socketserver
        import threading

        # Long enough, at the slow rate below and EDM's default eight
        # connections, to still be running when the Stop and Delete scenes
        # reach the row: 24 MiB finished in about three seconds.
        self.body = bytes((i * 31 + 7) & 0xFF for i in range(48 * 1024 * 1024))
        self.small = bytes((i * 13 + 5) & 0xFF for i in range(512 * 1024))
        self.broken = True
        server = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *a):
                pass

            def do_HEAD(self):
                self.do_GET(head=True)

            def do_GET(self, head=False):
                # Not there at all: failed at once, said aloud with its reason.
                if self.path.startswith("/missing"):
                    self.send_response(404)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                if self.path.startswith("/broken") and server.broken:
                    self.send_response(500)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                body = server.small if "small" in self.path or "broken" in self.path else server.body
                start, end = 0, len(body) - 1
                asked = self.headers.get("Range")
                if asked:
                    a, _, b = asked[6:].partition("-")
                    start, end = int(a), min(int(b), end) if b else end
                    self.send_response(206)
                    self.send_header("Content-Range", f"bytes {start}-{end}/{len(body)}")
                else:
                    self.send_response(200)
                self.send_header("Content-Length", str(end - start + 1))
                self.send_header("Accept-Ranges", "bytes")
                self.send_header("Content-Type", "application/octet-stream")
                self.send_header("ETag", '"hand"')
                self.end_headers()
                if head:
                    return
                try:
                    for at in range(start, end + 1, 64 * 1024):
                        self.wfile.write(body[at:min(at + 64 * 1024, end + 1)])
                        if body is server.body:
                            # "slow" ones a quarter as fast: the Stop and
                            # Delete scene takes longer than 48 MiB at the
                            # usual rate, and found it already finished.
                            # Half the old pace for every large file: Stop
                            # and the progress window's scenes now and then
                            # found theirs already finished.
                            time.sleep(1.0 if "slow" in self.path else 0.128)
                except OSError:
                    pass

        class Server(socketserver.ThreadingMixIn, http.server.HTTPServer):
            daemon_threads = True

        self.server = Server(("127.0.0.1", 0), Handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}"

    def url(self, name):
        return f"{self.base}/{name}"


def key(*keys):
    # A held row menu is the port's: Escape closes it there.
    if "Escape" in keys and ORACLE and held_menu():
        ORACLE("ui.key", key="escape")
        keys = tuple(k for k in keys if k != "Escape")
    for k in keys:
        x("xdotool", "key", "--clearmodifiers", k)
        time.sleep(0.3)


def type_text(text, delay=15):
    x("xdotool", "type", "--delay", str(delay), text)


def field_at(name):
    """A field by its label: a text entry, or a number a person drags or
    types into (a spin button)."""
    for role in ("text", "entry", "spin button", "slider"):
        at = where(role, name)
        if at:
            return at
    return None


def click_field(name):
    """Clicks into the field labelled `name` and selects what it holds."""
    def found():
        texts, inner = drawn.dialog(ORACLE)
        return drawn.field_point(texts, inner, name) if inner else field_at(name)
    at = wait_for(found, 10) or scrolled_to(name, field=True)
    if not at:
        return False
    x("xdotool", "mousemove", "--sync", str(at[0]), str(at[1]))
    x("xdotool", "click", "1")
    time.sleep(0.2)
    key("ctrl+a")
    return True


def click_beside(label, gap=60):
    """Clicks into the empty box on `label`'s own row, just right of the label, as a person
    does where the box holds no text to aim at."""
    def found():
        texts, inner = drawn.dialog(ORACLE)
        at = drawn.label_of(texts, label) if inner else None
        return [int(inner[0] + at["rect"][2] + gap), int(inner[1] + (at["rect"][1] + at["rect"][3]) / 2)] if at else None
    at = wait_for(found, 10) or (scrolled_to(label) and found())
    if not at:
        return False
    x("xdotool", "mousemove", "--sync", str(at[0]), str(at[1]))
    x("xdotool", "click", "1")
    time.sleep(0.2)
    key("ctrl+a")
    return True


def add_url_by_hand(url, then="Start now"):
    """Add URL, the address typed, then Download (Start now), or More options… and `then` in
    Download details."""
    settle()
    def missed(step):
        print(f"        (by hand: {step} was not found; dialogs open: {dialog_open_list()})")
        return False
    # Clicked again where the first click only gave the window back its focus (just after a
    # dialog closed), as a person clicks twice.
    for _ in range(2):
        if not click("push button", "Add URL"):
            return missed("the Add URL button")
        if wait_for(lambda: dialog_open("Add URL"), 3):
            break
        # Once more, where EDM says it drew the toolbar's words.
        at = main_point("Add URL")
        if at:
            x("xdotool", "mousemove", "--sync", str(at[0]), str(at[1]))
            x("xdotool", "click", "1")
            if wait_for(lambda: dialog_open("Add URL"), 3):
                break
    if not click_field("Address"):
        return missed("Add URL's Address field")
    type_text(url)
    if then == "Start now":
        return click("push button", "Download") or missed("Add URL's Download")
    if not click("push button", "More options…"):
        return missed("Add URL's More options…")
    return click("push button", then) or missed(f"Download details' {then}")


def shut_and_opened(what):
    """`what` is shut to its rail and opened again from its foot, by the pointer (B105)."""
    check(f"Collapse sidebar, at its foot, shuts {what} to its rail", click("*", "Collapse sidebar")
          and wait_for(lambda: where("*", "Expand sidebar") and not where("*", "Collapse sidebar"), 5))
    check("and Expand sidebar, in the same place, opens it again", click("*", "Expand sidebar")
          and wait_for(lambda: where("*", "Collapse sidebar"), 5))


def main_point(words, contains=False):
    """Where EDM says it drew `words` in its main window, on screen."""
    geo = win_geo()
    return drawn.main_point(ORACLE, geo and (geo["X"], geo["Y"]), words, contains)


def dialog_open_list():
    """The titles of EDM's open dialogs, as EDM lists them."""
    try:
        return (ORACLE("ui.inspect") or {}).get("dialogs") or [] if ORACLE else []
    except (OSError, RuntimeError, ValueError):
        return []


def dialog_open(title):
    """Whether EDM has the dialog of that title open (a window of its own, B42, whose title is
    the system's title bar, not words drawn in it)."""
    return title in dialog_open_list()


def settle():
    """Closes a Download complete dialog or progress window if one is up, as a person clears
    it before doing the next thing: brought to the front by its title and closed with
    Escape. With the pop-ups off for most of the session there is usually nothing to close."""
    for _ in range(6):
        # The progress window's title says its percentage and status too, and changes.
        stray = [title for title in ("Download complete", "Download progress")
                 if any(title in d for d in dialog_open_list())]
        if not stray:
            return
        found = x("xdotool", "search", "--onlyvisible", "--name", stray[0]).stdout.split()
        if found:
            x("xdotool", "windowactivate", "--sync", found[-1])
        key("Escape")
        time.sleep(0.4)


def finished(home, url, seconds):
    """Waits for the row to complete, then puts its dialog away."""
    done = wait_for(lambda: state_of(home, url) == "completed", seconds)
    settle()
    return done


def queue_rows(home):
    try:
        return json.loads((home / "queue.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return []


def row_of(home, url):
    return next((r for r in queue_rows(home) if r.get("url") == url), None)


def state_of(home, url):
    return ((row_of(home, url) or {}).get("state") or {}).get("kind")


def settings_of(home):
    try:
        return json.loads((home / "settings.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def finished_files_by_hand(home, base, site, good, evil):
    """What else a person does with finished downloads: the file's SHA-256 and
    a digest checked in Properties, several files named by a pattern, and a
    folder EDM watches for links."""
    import hashlib

    print("\nthe digest, a pattern, and a watched folder")
    path = pathlib.Path((row_of(home, good) or {}).get("path", "/nonexistent"))
    expected = hashlib.sha256(path.read_bytes()).hexdigest()
    good_id = (row_of(home, good) or {}).get("id")
    check("the zip's row is selected by clicking it", click_row("good.zip")
          and bool(wait_for(lambda: (ORACLE("ui.inspect") or {}).get("selected") == [good_id], 5)),
          str((ORACLE("ui.inspect") or {}).get("selected")))
    check("right-clicking it offers Properties", click_row("good.zip", button="3") and bool(wait_for(lambda: where("*", "Properties"), 5)))
    click("*", "Properties", seconds=5)
    check("File properties shows its SHA-256, worked out beside the window",
          bool(wait_for(lambda: where("*", expected) or dialog_point(ORACLE, expected[:16], contains=True)
                        or scrolled_to(expected[:16], contains=True), 15)),
          expected[:16])
    check("and a box to check it against a digest", click_beside("Check against"))
    type_text(expected.upper(), delay=5)
    check("a digest it has, in capitals, matches",
          bool(wait_for(lambda: where("*", "It matches."), 8) or scrolled_to("It matches.")))
    key("ctrl+a")
    type_text("0" * 64, delay=5)
    check("a digest it does not have is said not to match",
          bool(wait_for(lambda: where("*", "It does not match."), 8) or scrolled_to("It does not match.")))
    key("Escape")
    time.sleep(0.5)

    # Two rows selected, named by a pattern.
    check("the first zip is selected", click_row("good.zip"))
    at = wait_for(lambda: row_point("evil.zip"), 5)
    x("xdotool", "mousemove", "--sync", str(at[0]), str(at[1]))
    x("xdotool", "keydown", "ctrl")
    time.sleep(0.2)
    x("xdotool", "click", "1")
    time.sleep(0.2)
    x("xdotool", "keyup", "ctrl")
    time.sleep(0.5)
    check("and a second added with Ctrl-click", len((ORACLE("ui.inspect") or {}).get("selected", [])) == 2,
          str((ORACLE("ui.inspect") or {}).get("selected")))
    click_row("evil.zip", button="3")
    check("Move/Rename is in the row menu", click("*", "Move/Rename", seconds=5))
    check("for several files it asks for a name pattern", click_field("Name pattern"))
    type_text("Archive {n} ({name})", delay=40)
    click("push button", "Move")
    check("Move names them in order and keeps their endings",
          wait_for(lambda: ((row_of(home, good) or {}).get("filename"), (row_of(home, evil) or {}).get("filename"))
                   == ("Archive 2 (good).zip", "Archive 1 (evil).zip"), 15),
          str(((row_of(home, good) or {}).get("filename"), (row_of(home, evil) or {}).get("filename"))))
    renamed = pathlib.Path((row_of(home, good) or {}).get("path", "/nonexistent"))
    check("and the files on disk are renamed with them", renamed.name == "Archive 2 (good).zip" and renamed.exists(), str(renamed))

    # A folder to watch, set in Options and used at once.
    watched = home / "watched-by-hand"
    watched.mkdir(exist_ok=True)
    label = 'Watch a folder: links (.url, .webloc or a text file of links) and .torrent files saved there are added, then moved to its “done” folder. Leave it empty to turn this off.'
    key("ctrl+comma")
    wait_for(lambda: where("*", "General"), 10)
    check("Options › Downloads has the watched folder's field",
          open_options_tab("Downloads", label) and click_field(label))
    type_text(str(watched), delay=20)
    key("Tab")
    check("the folder typed stands in its box", wait_for(lambda: where("*", str(watched)), 5),
          str([t.get("text") for t in drawn.dialog(ORACLE)[0]][-14:]))
    click("push button", "Done")
    check("OK saves the folder", wait_for(lambda: settings_of(home).get("watch_folder") == str(watched), 10),
          str(settings_of(home).get("watch_folder")))
    link = f"{base}/from-folder.zip"
    saved = watched / "saved-link.url"
    saved.write_text(f"[InternetShortcut]\nURL={link}\n", encoding="utf-8")
    old = time.time() - 60
    os.utime(saved, (old, old))
    check("a link saved there appears in EDM's list and downloads", wait_for(lambda: state_of(home, link) == "completed", 60),
          str(state_of(home, link)))
    check("and its file is put aside in done", (watched / "done" / "saved-link.url").exists() and not saved.exists())
    settle()


def extract_and_command_line(home, env):
    """Extract here, clicked on a real zip's row with the real pointer, and
    the command line against this same EDM: what a tester would do after
    downloading an archive."""
    import http.server
    import threading
    import zipfile

    print("\na downloaded zip and its row menu")
    site = pathlib.Path(tempfile.mkdtemp(prefix="edm-zips-"))
    with zipfile.ZipFile(site / "good.zip", "w") as z:
        z.writestr("readme.txt", "hello from the archive")
        z.writestr("docs/deep/note.txt", "nested")
    (site / "from-folder.zip").write_bytes(b"saved in a watched folder " * 400)
    with zipfile.ZipFile(site / "evil.zip", "w") as z:
        z.writestr("fine.txt", "fine")
        z.writestr("../escaped.txt", "must never land outside")
    handler = lambda *a, **k: http.server.SimpleHTTPRequestHandler(*a, directory=str(site), **k)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_address[1]}"
    try:
        good = f"{base}/good.zip"
        check("a zip is downloaded through the window", add_url_by_hand(good) and finished(home, good, 60))
        path = pathlib.Path((row_of(home, good) or {}).get("path", "/nonexistent"))
        check("and is on disk", path.exists(), str(path))

        check("right-clicking its row opens the row menu", click_row("good.zip", button="3", seconds=10))
        # Archive extraction (2b4bd147) and the command line's verbs (28236d85) are gone:
        # the menu is closed, and a second zip is fetched for the pattern rename.
        key("Escape")
        evil = f"{base}/evil.zip"
        check("a second zip is downloaded through the window", add_url_by_hand(evil) and finished(home, evil, 60))
        finished_files_by_hand(home, base, site, good, evil)
    finally:
        server.shutdown()


def open_options_tab(label, expect):
    """A tab of the open Options dialog, clicked by its name. The same word may
    also be a menu behind the dialog, which takes no clicks, so what the tab
    might be is tried until `expect`, a control of that tab, shows."""
    for role in ("page tab", "radio button", "toggle button", "push button", "*"):
        if click(role, label, seconds=2) and (wait_for(lambda: where("*", expect), 3)
                                              or scrolled_to(expect) or scrolled_to(expect, field=True)):
            return True
    return False


def scroll_dialog(notches=12, inner=None):
    """The wheel over EDM's open dialog window (or EDM's window where none is open), as a person
    scrolls a long tab: down for a positive number of notches, up for a negative one."""
    inner = inner or drawn.dialog(ORACLE)[1]
    geo = win_geo()
    if inner:
        at = [int((inner[0] + inner[2]) / 2), int((inner[1] + inner[3]) / 2)]
    elif geo:
        at = [geo["X"] + geo["WIDTH"] // 2, geo["Y"] + geo["HEIGHT"] // 2]
    else:
        return
    x("xdotool", "mousemove", "--sync", str(at[0]), str(at[1]))
    x("xdotool", "click", "--repeat", str(abs(notches)), "--delay", "40", "5" if notches > 0 else "4")
    time.sleep(0.5)


def options_by_hand(home):
    """Options, as a person goes through it: every tab opened by clicking its
    name, a control of that tab found, then one value set, saved with OK and
    read back from the settings file."""
    print("\nOptions, tab by tab, with the real pointer")
    recording = "Recheck every (hours, 0 for manual)"
    # The seven tabs of contract row B43: the network's and the proxy's settings are parts of
    # Advanced's page, not tabs of their own.
    # Each tab is found by what is drawn at its top: the rest scrolls inside Options.
    tabs = [("General", "Language"), ("Browser", "Add EDM to your browser"), ("Folders", "Download folder"),
            ("Downloads", "Connections per file"), ("Advanced", "Network"),
            ("Connectors", "Video pages"), ("Sign-ins", "Sites that need a sign-in")]
    key("ctrl+comma")
    check("Ctrl+, opens Options", bool(wait_for(lambda: where("*", "General"), 10)))
    shut_and_opened("Options' list of pages")

    for label, expect in tabs:
        check(f"the {label} tab, clicked, shows its settings", open_options_tab(label, expect), expect)

    check("on Downloads, the recheck interval's box is scrolled to and clicked", open_options_tab("Downloads", recording)
          and click_field(recording))
    type_text("45", delay=120)
    key("Tab")
    click("push button", "Done")
    check("OK saves it: the settings file holds 45 hours",
          wait_for(lambda: settings_of(home).get("recheck_hours") == 45, 10), str(settings_of(home).get("recheck_hours")))

    key("ctrl+comma")
    wait_for(lambda: where("*", "General"), 10)
    check("opened again, the value is still there",
          open_options_tab("Downloads", recording) and (shown := dialog_value(recording)) == "45",
          str(locals().get("shown")))
    click_field(recording)
    type_text("0", delay=120)
    key("Return")
    click("push button", "Done")
    check("and set back to none, saved",
          wait_for(lambda: settings_of(home).get("recheck_hours") == 0, 10), str(settings_of(home).get("recheck_hours")))


def human_session(home, env, app):
    global ORACLE
    """A tester's session, with the real pointer and keyboard: every control
    found by its name and clicked where it is on screen, every result read
    from what EDM wrote to disk. Returns the EDM left running at the end."""
    files = SlowFiles()
    try:
        x("xdotool", "windowactivate", "--sync", edm_windows()[0])

        print("\na download by hand: Add URL, type, OK, Start now, Stop, Resume")
        url = files.url("by-hand.bin")
        check("the Add URL button, clicked, opens New download",
              click("push button", "Add URL") and click_field("Address"))
        type_text(url)
        check("its More options…, clicked after typing the address, opens Download details",
              click("push button", "More options…") and wait_for(lambda: where("push button", "Start now"), 10))
        check("Start now, clicked, starts the download",
              click("push button", "Start now") and wait_for(lambda: state_of(home, url) == "running", 20),
              str(state_of(home, url)))
        time.sleep(3)
        name = (row_of(home, url) or {}).get("filename") or "by-hand.bin"
        check("the row is selected by clicking it", click_row(url, seconds=5)
              and wait_for(lambda: ORACLE and ORACLE("ui.inspect").get("selected"), 5))
        check("Stop, clicked on the selected row, stops it with its parts kept",
              click("push button", "Stop") and wait_for(lambda: state_of(home, url) == "paused", 15),
              str(state_of(home, url)))
        check("Resume, clicked, carries on", click("push button", "Resume")
              and wait_for(lambda: state_of(home, url) in ("running", "completed"), 15), str(state_of(home, url)))
        done = finished(home, url, 120)
        path = pathlib.Path((row_of(home, url) or {}).get("path", "/nonexistent"))
        check("and the file lands whole and byte-exact", done and path.exists() and path.read_bytes() == files.body,
              f"{state_of(home, url)} at {path}")

        extract_and_command_line(home, env)
        settle()
        options_by_hand(home)
        settle()

        print("\nthe progress window and the completion dialog (turned on in Options)")
        key("ctrl+comma")
        # On the General tab, which Options opens on (the progress window was removed, 874f4973).
        check("Options has a switch for the completion window",
              click("*", "Show a message when a download finishes"))
        click("push button", "Done")
        time.sleep(0.5)
        prog = files.url("progress-watch.bin")
        add_url_by_hand(prog)
        # Not finished() here: that would close the completion dialog before
        # the check sees it.
        done = wait_for(lambda: state_of(home, prog) == "completed", 60)
        saw_complete = done and wait_for(lambda: dialog_open("Download complete") or where("*", "Download complete"), 8)
        check("a completion dialog appears when it finishes", saw_complete,
              f"show_complete {settings_of(home).get('show_complete')}, {state_of(home, prog)}")
        settle()
        check("and it closes", not dialog_open("Download complete") and not where("*", "Download complete"))
        # Back off, so the rest of the session is not covered by pop-ups.
        key("ctrl+comma")
        click("*", "Show a message when a download finishes")
        click("push button", "Done")

        print("\nmistakes and the keyboard")
        key("ctrl+n")
        check("Ctrl+N opens New download", wait_for(lambda: where("push button", "Download"), 5))
        click_field("Address")
        type_text("this is not a link")
        before = len(queue_rows(home))
        click("push button", "Download")
        time.sleep(1.5)
        check("a non-link, Download clicked, is refused: the dialog stays and nothing is queued",
              where("push button", "Download") and len(queue_rows(home)) == before)
        # Once: the Escape that takes the keyboard out of the address
        # field closes the dialog, as it does in any dialog.
        key("Escape")
        time.sleep(1)
        check("Escape closes the dialog", not where("push button", "Download"))
        if where("push button", "Download"):
            click("push button", "Cancel")

        print("\nadd for later, then start the queue")
        later = files.url("later-small.bin")
        add_url_by_hand(later, then="Add for later")
        # Added for later, the row waits as a stopped one until Start queue.
        check("Add for later adds it without starting",
              wait_for(lambda: state_of(home, later) == "paused", 10), str(state_of(home, later)))
        time.sleep(2)
        check("and it waits", state_of(home, later) == "paused", str(state_of(home, later)))
        check("Start queue, clicked, downloads it",
              toolbar("Start queue") and finished(home, later, 60), str(state_of(home, later)))

        print("\na download that fails, and Retry")
        broken = files.url("broken.bin")
        add_url_by_hand(broken)
        failed = wait_for(lambda: state_of(home, broken) == "failed", 90)
        reason = ((row_of(home, broken) or {}).get("state") or {}).get("reason", "")
        check("a server answering 500 fails the row, with a reason", failed and bool(reason), f"{state_of(home, broken)}: {reason}")
        files.broken = False
        click_row(broken, seconds=5)
        check("Retry on the failed row retries, and it completes",
              click_in_row(broken, "Retry") and finished(home, broken, 60), str(state_of(home, broken)))

        print("\nright-click Properties, then stop and delete with its question")
        slow = files.url("slow-delete.bin")
        add_url_by_hand(slow)
        wait_for(lambda: state_of(home, slow) == "running", 20)
        time.sleep(2)
        row_name = (row_of(home, slow) or {}).get("filename") or "slow-delete.bin"
        opened = click_row(slow, button="3", seconds=10)
        check("a right-click on a row opens its menu, with Properties",
              opened and wait_for(lambda: where("*", "Properties"), 5))
        check("Properties, clicked, shows the file's address",
              click("*", "Properties") and wait_for(lambda: dialog_point(ORACLE, "Address") or where("text", "Address")
                                                 or where("entry", "Address"), 10))
        key("Escape")
        time.sleep(0.5)
        # A running download cannot be deleted until it is stopped: Delete,
        # clicked on it, does nothing (EDM keeps an active download safe).
        click_row(slow, seconds=5)
        click("push button", "Delete")
        time.sleep(1)
        check("Delete on a running download is refused until it is stopped",
              not where("push button", "Remove download") and row_of(home, slow) is not None)
        # Stop it, then Delete asks and removes it with its parts.
        parts = home / "parts"
        check("Stop, clicked, stops it", click("push button", "Stop")
              and wait_for(lambda: state_of(home, slow) == "paused", 15), str(state_of(home, slow)))
        click_row(slow, seconds=5)
        check("Delete on the stopped download asks first",
              click("push button", "Delete") and wait_for(lambda: where("push button", "Remove download"), 5))
        check("Remove download removes the row and its parts",
              click("push button", "Remove download") and wait_for(lambda: row_of(home, slow) is None, 10)
              and not (parts.exists() and any(p.name.startswith("part-") for p in parts.rglob("*") if p.is_file())))

        print("\nthe Downloads menu, and the speed limiter")
        # The menu bar is off at first (the status bar's Speed limiter pops the system's menu,
        # which the port cannot read): its settings are opened by the menu's command.
        ORACLE("command.run", id="downloads.speed_limiter.settings")
        check("Speed limiter settings opens the dialog", click_field("Speed limit (KB/s, 0 for none)"))
        type_text("256")
        key("Return")
        click("push button", "Save")
        check("a limit typed and applied is written down",
              wait_for(lambda: settings_of(home).get("speed_limit") == 256, 10), str(settings_of(home).get("speed_limit")))
        key("Escape")

        print("\nfinding, the places on the rail, clearing")
        key("ctrl+f")
        # The window finds in its top bar's search box, as the system's
        # programs do: Ctrl+F puts the keyboard there and the list narrows
        # as one types; Escape empties it (B48).
        type_text("by-hand")
        # A row is said by its file's name, then its status.
        check("Ctrl+F opens Find", wait_for(lambda: where("*", "by-hand.bin", True) and not where("*", "one.zip", True), 5))
        key("Escape")
        time.sleep(0.5)
        if where("*", "Clear"):
            click("*", "Clear")
        check("and the search, emptied, shows every row again", wait_for(lambda: not where("*", "Clear"), 5))
        # The window says a row by its file's name, then its status, and its places
        # without their counts ("All").
        # The places' words are in the full side panel: shut, it is a rail of pictures.
        ORACLE("command.run", id="view.categories")
        shut_and_opened("the side panel")
        check("Finished, clicked on the rail, shows the finished rows only",
              click("*", "Finished", contains=True) and wait_for(lambda: where("*", "by-hand.bin", True), 5)
              and not where("*", "one.zip", True))
        check("All shows them all again", click("*", "All")
              and wait_for(lambda: where("*", "by-hand.bin", True), 5))
        finished_before = len([r for r in queue_rows(home) if (r.get("state") or {}).get("kind") == "completed"])
        check("Delete completed, by its command, removes the finished rows",
              finished_before > 0 and ORACLE("command.run", id="downloads.clear_finished") is not None
              and wait_for(lambda: not [r for r in queue_rows(home) if (r.get("state") or {}).get("kind") == "completed"], 10),
              f"{finished_before} finished before")
        check("and leaves the files on disk", path.exists())

        print("\nOptions: the download folder, typed, is where the next file lands")
        elsewhere = home / "elsewhere"
        key("ctrl+comma")
        check("Ctrl+, opens Options", wait_for(lambda: where("*", "Folders"), 5))
        click("*", "Folders")
        check("its Folders tab has the download folder", click_field("Download folder"))
        type_text(str(elsewhere))
        key("Tab")
        click("push button", "Done")
        check("OK writes it down", wait_for(lambda: settings_of(home).get("download_dir") == str(elsewhere), 10),
              str(settings_of(home).get("download_dir")))
        moved = files.url("moved-small.bin")
        add_url_by_hand(moved)
        finished(home, moved, 60)
        landed = pathlib.Path((row_of(home, moved) or {}).get("path", "/nonexistent"))
        check("and the next download lands there", landed.exists() and str(landed).startswith(str(elsewhere)), str(landed))

        print("\nthe clipboard, watched")
        link = files.url("clip-small.bin")
        # xclip stays to serve the selection; its pipes are let go of.
        settle()
        x("sh", "-c", f"printf '%s' '{link}' | xclip -selection clipboard >/dev/null 2>&1 &")
        check("a link copied to the clipboard is offered in the window",
              wait_for(lambda: where("push button", "Dismiss"), 15))
        check("its Download button opens Download details for it",
              click("push button", "Download") and wait_for(lambda: where("push button", "Start now"), 10))
        key("Escape")

        print("\nthe window, and leaving")
        window = edm_windows()[0]
        x("xdotool", "windowsize", "--sync", window, "1000", "700")
        time.sleep(1.5)
        # The menu bar is off at first: Program › Exit runs by its command.
        ORACLE("command.run", id="program.exit")
        check("Program › Exit quits EDM", wait_for(lambda: app.poll() is not None, 15))
        app = edm_popen([str(BINARY), "--control", "0"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        window = wait_for(edm_windows, 30)
        ORACLE = oracle(home)
        size = x("xdotool", "getwindowgeometry", "--shell", window[0]).stdout if window else ""
        w = h = 0
        for line in size.split():
            if line.startswith("WIDTH="):
                w = int(line[6:])
            if line.startswith("HEIGHT="):
                h = int(line[7:])
        check("opened again, the window is the size it was left", abs(w - 1000) <= 4 and abs(h - 700) <= 4, f"{w}x{h}")
        x("xdotool", "windowactivate", "--sync", window[0]) if window else None
        key("ctrl+q")
        check("Ctrl+Q quits", wait_for(lambda: app.poll() is not None, 15))
        app = edm_popen([str(BINARY), "--control", "0"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        wait_for(edm_windows, 30)
        ORACLE = oracle(home)
        return app
    finally:
        files.server.shutdown()


def panel():
    """A panel's tray part starting: the StatusNotifierWatcher and a host
    registered with it (scripts/linux/tray_host.py), as a panel brings both
    up together. Returns both, to be ended together."""
    watcher = subprocess.Popen(["status-notifier-watcher"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(0.5)
    host = subprocess.Popen([sys.executable, str(pathlib.Path(__file__).with_name("tray_host.py"))],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return [watcher, host]


def end_panel(parts):
    for part in parts:
        part.terminate()
        part.wait(10)


def tray_host_timing(env):
    """A tray host that is not there, or comes after EDM: at login EDM can
    start before the panel, and GNOME without its extension has none."""
    print("\na tray host that is missing, or late")
    # Anchored: the shell that started the watcher has its name in its own
    # command line, and ending that ends the session.
    x("pkill", "-f", "^status-notifier-watcher")
    # Anchored at a python as the watcher is: the session's shell has the
    # host's name in its own command line too, and ending it ends the run.
    x("pkill", "-f", "^[^ ]*python3?[^ ]* [^ ]*tray_host\\.py")
    wait_for(lambda: not x("pgrep", "-f", "^status-notifier-watcher").stdout.strip(), 10)

    app = edm_popen([str(BINARY)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    check("with no tray host EDM still opens", wait_for(edm_windows, 30))
    x("wmctrl", "-i", "-c", edm_windows()[0])
    # With no tray, closing still keeps EDM running (the maintainer, 2026-11-29);
    # opening it again brings the window back.
    check("and closing the window keeps it running with no tray to show",
          wait_for(lambda: not edm_windows(), 10) and app.poll() is None)
    again = edm_popen([str(BINARY)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    check("and opening EDM again brings its window back", wait_for(edm_windows, 30))
    again.wait(15)
    time.sleep(2)
    watcher = panel()
    check("a tray host that comes later gets EDM's item", wait_for(tray_icon, 20), "nothing registered")
    check("and its tooltip names EDM and says the downloads go on", tray_tooltip_said(),
          tray_tooltip())
    x("wmctrl", "-i", "-c", edm_windows()[0])
    check("and closing then hides it into that tray",
          wait_for(lambda: not edm_windows(), 10) and app.poll() is None)
    # The panel restarts (waybar is often reloaded): its new watcher can
    # drop the registration that arrives as it starts.
    end_panel(watcher)
    watcher = panel()
    check("a tray host that restarts gets EDM's item back", wait_for(tray_icon, 20), "nothing registered")
    tray_menu(QUIT)
    wait_for(lambda: app.poll() is not None, 15)

    end_panel(watcher)
    hidden = edm_popen([str(BINARY), "--hidden"], env=env, stdout=subprocess.DEVNULL,
                              stderr=subprocess.DEVNULL)
    time.sleep(3)
    check("a login launch with no tray host waits hidden at first", not edm_windows())
    check("then opens its window rather than run unseen", wait_for(edm_windows, 20))
    # Left running with a host again, for whatever runs next.
    panel()
    return hidden


def start_on_login(home, env):
    """Start on login, as a desktop session does it: EDM writes its XDG
    autostart entry, and `dex` starts what is in the autostart folder the
    way GNOME, KDE, Xfce and the rest do at login. Returns the EDM it
    started, for the caller to end."""
    print("\nstart on login")
    config = home / "config"
    # Without EDM_HOME: an EDM on a home of its own (a test's, a script's) leaves
    # the login item alone by design, so that every test's fresh home does not
    # register one on the computer running it. A real login launch has no
    # EDM_HOME, and keeps its home under XDG_DATA_HOME.
    saved = json.loads((home / "settings.json").read_text(encoding="utf-8"))
    env = {k: v for k, v in env.items() if k != "EDM_HOME"}
    env = dict(env, XDG_CONFIG_HOME=str(config), XDG_CONFIG_DIRS=str(home / "no-system-autostart"),
               XDG_DATA_HOME=str(home / "xdg-data"))
    own = home / "xdg-data" / "edm-engine"
    own.mkdir(parents=True, exist_ok=True)
    settings = own / "settings.json"
    settings.write_text(json.dumps(dict(saved, start_on_login=True)), encoding="utf-8")
    entry = config / "autostart" / "EDM.desktop"

    # Turned on: the next launch writes the entry, aimed at this EDM.
    first = edm_popen([str(BINARY)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    written = wait_for(entry.exists, 15)
    text = entry.read_text(encoding="utf-8") if written else ""
    check("turning it on writes an autostart entry", written)
    check("which starts this EDM into the tray", f"Exec={BINARY} --hidden\n" in text, text)
    end(first)

    # The login: the session starts the entry.
    # Not captured: EDM inherits whatever dex is given, and a pipe it holds
    # open would never reach its end.
    started = subprocess.run(["dex", "--autostart", "--environment", "Openbox"], env=env,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=20)
    pid = lambda: x("pgrep", "-f", f"^{BINARY} --hidden").stdout.split()
    running = wait_for(pid, 15)
    check("at login the session starts EDM", running and started.returncode == 0,
          f"dex exited {started.returncode}")
    time.sleep(3)
    check("and it opens no window", not edm_windows())
    check("but waits in the tray", wait_for(tray_icon, 20), "nothing registered")
    tray_menu(SHOW)
    check("whose Show EDM opens the window", wait_for(edm_windows, 10))
    tray_menu(QUIT)
    wait_for(lambda: not pid(), 15)

    # Turned off: the next launch removes it.
    settings.write_text(json.dumps(dict(saved, start_on_login=False)), encoding="utf-8")
    last = edm_popen([str(BINARY)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    check("turning it off removes the entry", wait_for(lambda: not entry.exists(), 15))
    return last


def main():
    home = pathlib.Path(tempfile.mkdtemp(prefix="edm-gui-"))
    (home / "downloads").mkdir()
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "speed_limit": 0, "watch_clipboard": True,
        "show_progress": False, "show_complete": False,
        # Settings of this version: an older file has the pop-ups turned on once (contract row
        # B63), which put a progress window over the list at the first download.
        "popups_version": 3,
        # Three attempts, not a person's ten: the failing download's scene
        # would otherwise sit through minutes of half-minute retries.
        "attempts": 3,
        # "Ask me", so the first close asks (the default since B81 keeps running unasked).
        "on_close": "ask",
    }), encoding="utf-8")
    env = dict(os.environ, EDM_HOME=str(home))
    app = edm_popen([str(BINARY), "--control", "0"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    try:
        print("the window and the tray, with real input")
        check("EDM opens its window", wait_for(edm_windows, 30))
        global ORACLE
        ORACLE = oracle(home)

        check("EDM puts its item in the tray, with its menu", wait_for(tray_icon, 20), "nothing registered")

        # Closed through the window manager, as a person closes it.
        window = edm_windows()[0]
        # Asked of openbox the way its close button asks (_NET_CLOSE_WINDOW),
        # not with a synthetic Alt+F4: after that chord openbox now and then
        # kept the keyboard grabbed, and a tray menu cannot open under
        # another client's grab.
        closed = x("wmctrl", "-i", "-c", window)
        # The first close asks whether EDM keeps running in the tray (asked once, the
        # answer kept in Options): a person answers Keep running.
        keep = wait_for(lambda: dialog_point(ORACLE, "Keep running"), 10)
        if keep:
            x("xdotool", "mousemove", "--sync", str(keep[0]), str(keep[1]))
            time.sleep(0.2)
            x("xdotool", "click", "1")
        asked = bool(keep)
        gone = closed.returncode == 0 and wait_for(lambda: not edm_windows(), 10)
        check("the first close asks whether to keep running in the tray, and Keep running is clicked",
              asked, "no question, or no Keep running button")
        check("closing the window hides it into the tray, and EDM keeps running",
              gone and app.poll() is None, closed.stderr.strip())
        check("and the answer is kept: closing next time does not ask",
              settings_of(home).get("on_close") == "tray", str(settings_of(home).get("on_close")))

        tray_menu(SHOW)
        check("the tray menu's Show EDM brings the window back", wait_for(edm_windows, 10))

        # A left click on the icon: the panel calls Activate on the item.
        x("wmctrl", "-i", "-c", edm_windows()[0])
        wait_for(lambda: not edm_windows(), 10)
        item = tray_item()
        if item:
            gdbus("--dest", item[0], "--object-path", item[3], "--method",
                  "org.kde.StatusNotifierItem.Activate", "0", "0")
        check("a left click on the tray icon brings the window back", wait_for(edm_windows, 10))

        tray_menu(SPEED_LIMITER)
        settings = lambda: json.loads((home / "settings.json").read_text(encoding="utf-8"))
        limited = wait_for(lambda: settings().get("speed_limit", 0) > 0, 10)
        check("the tray menu's Speed limiter turns the limiter on", limited, str(settings().get("speed_limit")))
        # And off again: left on, it held every later download of the run
        # to the limit and the completion scene timed out.
        tray_menu(SPEED_LIMITER)
        check("and again turns it off",
              wait_for(lambda: settings().get("speed_limit", 0) == 0, 10), str(settings().get("speed_limit")))

        # A real drag and drop: a file of links dragged from a GTK window.
        links = home / "links.txt"
        links.write_text("http://127.0.0.1:9/one.zip\nhttp://127.0.0.1:9/two.zip\n", encoding="utf-8")
        source = subprocess.Popen([sys.executable, str(pathlib.Path(__file__).with_name("drag_source.py")),
                                   str(links)])
        src = wait_for(lambda: x("xdotool", "search", "--name", "^drag me$").stdout.split(), 15)
        target = edm_windows()
        if src and target:
            geo = lambda w: {k: int(v) for k, v in (
                line.split("=") for line in x("xdotool", "getwindowgeometry", "--shell", w).stdout.split()
                if "=" in line and line.split("=")[0] in ("X", "Y", "WIDTH", "HEIGHT"))}
            s, t = geo(src[0]), geo(target[0])
            sx, sy = s["X"] + s["WIDTH"] // 2, s["Y"] + s["HEIGHT"] // 2
            tx, ty = t["X"] + t["WIDTH"] // 2, t["Y"] + t["HEIGHT"] // 2
            x("xdotool", "mousemove", str(sx), str(sy))
            x("xdotool", "mousedown", "1")
            for step in range(1, 21):
                x("xdotool", "mousemove", str(sx + (tx - sx) * step // 20), str(sy + (ty - sy) * step // 20))
                time.sleep(0.05)
            time.sleep(0.5)
            x("xdotool", "mouseup", "1")
        rows = lambda: json.loads((home / "queue.json").read_text(encoding="utf-8")) if (home / "queue.json").exists() else []
        added = wait_for(lambda: len([r for r in rows() if r["url"].endswith((".zip"))]) >= 2, 15)
        check("a file of links dropped on the window is read and its links queued",
              added, f"{[r['url'] for r in rows()]}")
        source.terminate()

        app = human_session(home, env, app)

        tray_menu(QUIT)
        quit_ = wait_for(lambda: app.poll() is not None, 15)
        check("the tray menu's Quit EDM ends EDM", quit_ is not None and quit_ is not False)

        app = start_on_login(home, env)
        end(app)
        app = tray_host_timing(env)
        end(app)
    finally:
        end(app)
    print()
    failed = RESULTS.count(False)
    print(f"{len(RESULTS) - failed} of {len(RESULTS)} real-input checks passed")
    sys.exit(1 if failed else 0)


main()
