#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
"""Three things of EDM's window on Windows, pressed by the real mouse. The side panel is shut to
its rail and opened again from under Options, and Options' list of pages the same (contract row
B105); Options is dragged by its title (row B42). The toolbar's More opens the system's own menu
for a person, its greyed item does nothing, and its Start queue downloads what waits.

    set EDM_BINARY=target\\release\\edm-gpui.exe
    python scripts/windows-more-check.py [folder for the pictures]

The control port only says where words are drawn; every press is the pointer's. It moves the
mouse for a few seconds, so leave it alone meanwhile.
"""

import ctypes
import functools
import http.server
import json
import os
import pathlib
import socket
import subprocess
import sys
import tempfile
import threading
import time
from ctypes import wintypes

import drawn

if sys.platform != "win32":
    sys.exit("windows-more-check: needs Windows (Linux's More: scripts/linux/gui.py)")

user32 = ctypes.WinDLL("user32")
HWND, HMENU, UINT = wintypes.HWND, wintypes.HMENU, wintypes.UINT
CALLBACK = ctypes.WINFUNCTYPE(wintypes.BOOL, HWND, wintypes.LPARAM)
for name, result, args in [
    ("EnumWindows", wintypes.BOOL, [CALLBACK, wintypes.LPARAM]),
    ("GetWindowThreadProcessId", wintypes.DWORD, [HWND, ctypes.POINTER(wintypes.DWORD)]),
    ("GetClassNameW", ctypes.c_int, [HWND, wintypes.LPWSTR, ctypes.c_int]),
    ("GetWindowTextW", ctypes.c_int, [HWND, wintypes.LPWSTR, ctypes.c_int]),
    ("IsWindowVisible", wintypes.BOOL, [HWND]),
    ("SetWindowPos", wintypes.BOOL, [HWND, HWND] + [ctypes.c_int] * 4 + [UINT]),
    ("GetWindowRect", wintypes.BOOL, [HWND, ctypes.POINTER(wintypes.RECT)]),
    ("GetDpiForWindow", UINT, [HWND]),
    ("ClientToScreen", wintypes.BOOL, [HWND, ctypes.POINTER(wintypes.POINT)]),
    ("SendMessageW", ctypes.c_ssize_t, [HWND, UINT, wintypes.WPARAM, wintypes.LPARAM]),
    ("GetMenuItemCount", ctypes.c_int, [HMENU]),
    ("GetMenuStringW", ctypes.c_int, [HMENU, UINT, wintypes.LPWSTR, ctypes.c_int, UINT]),
    ("GetMenuState", UINT, [HMENU, UINT, UINT]),
    ("GetMenuItemRect", wintypes.BOOL, [HWND, HMENU, UINT, ctypes.POINTER(wintypes.RECT)]),
    ("mouse_event", None, [wintypes.DWORD] * 4 + [ctypes.c_size_t]),
]:
    function = getattr(user32, name)
    function.restype, function.argtypes = result, args

MN_GETHMENU, MF_BYPOSITION, MF_GREYED = 0x01E1, 0x0400, 0x0003
FAILED = []


def check(what, right, saw=""):
    print(("ok    " if right else "FAIL  ") + what + ("" if right else f"  [{saw}]"), flush=True)
    if not right:
        FAILED.append(what)
    return right


def wait_for(condition, seconds=15):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        got = condition()
        if got:
            return got
        time.sleep(0.2)
    return condition()


def windows(pid, wanted):
    """`pid`'s visible windows whose (class, title) `wanted` takes."""
    found = []

    def each(hwnd, _):
        owner, words = wintypes.DWORD(), ctypes.create_unicode_buffer(200)
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(hwnd):
            user32.GetClassNameW(hwnd, words, 200)
            kind = words.value
            user32.GetWindowTextW(hwnd, words, 200)
            if wanted(kind, words.value):
                found.append(hwnd)
        return True

    user32.EnumWindows(CALLBACK(each), 0)
    return found


def menu_items(pid):
    """The system menu EDM has open: each item's words, whether it is greyed and its middle on
    screen. Empty where none is open."""
    open_menus = windows(pid, lambda kind, _: kind == "#32768")
    menu = user32.SendMessageW(open_menus[0], MN_GETHMENU, 0, 0) if open_menus else 0
    items = {}
    for n in range(user32.GetMenuItemCount(menu) if menu else 0):
        words, rect = ctypes.create_unicode_buffer(200), wintypes.RECT()
        user32.GetMenuStringW(menu, n, words, 200, MF_BYPOSITION)
        user32.GetMenuItemRect(None, menu, n, ctypes.byref(rect))
        items[words.value.split("\t")[0]] = {
            "greyed": bool(user32.GetMenuState(menu, n, MF_BYPOSITION) & MF_GREYED),
            "at": ((rect.left + rect.right) // 2, (rect.top + rect.bottom) // 2),
        }
    return items


def click(at):
    user32.SetCursorPos(int(at[0]), int(at[1]))
    time.sleep(0.4)
    user32.mouse_event(0x2, 0, 0, 0, 0)
    time.sleep(0.05)
    user32.mouse_event(0x4, 0, 0, 0, 0)
    time.sleep(0.5)


def drag(at, by):
    """Presses at `at`, moves by `by` in small steps, as a hand does, and lets go."""
    user32.SetCursorPos(int(at[0]), int(at[1]))
    time.sleep(0.4)
    user32.mouse_event(0x2, 0, 0, 0, 0)
    for step in range(1, 11):
        time.sleep(0.05)
        user32.SetCursorPos(int(at[0] + by[0] * step / 10), int(at[1] + by[1] * step / 10))
    time.sleep(0.2)
    user32.mouse_event(0x4, 0, 0, 0, 0)
    time.sleep(0.5)


def place(hwnd):
    rect = wintypes.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rect))
    return rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top


def picture(folder, name):
    path = pathlib.Path(folder).resolve() / name
    path.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["powershell", "-NoProfile", "-Command",
                    "Add-Type -AssemblyName System.Windows.Forms,System.Drawing;"
                    "$b=[Windows.Forms.Screen]::PrimaryScreen.Bounds;"
                    "$i=New-Object Drawing.Bitmap $b.Width,$b.Height;"
                    "[Drawing.Graphics]::FromImage($i).CopyFromScreen(0,0,0,0,$i.Size);"
                    "$i.Save($env:EDM_PICTURE)"],
                   env=dict(os.environ, EDM_PICTURE=str(path)), check=False)


def port(home):
    """A caller of EDM's control port."""
    file = home / "control.port"
    if not wait_for(lambda: file.exists() and file.read_text(encoding="utf-8").strip(), 40):
        sys.exit("EDM's control port never opened")
    sock = socket.create_connection(("127.0.0.1", int(file.read_text(encoding="utf-8"))), timeout=20)
    lines = sock.makefile("r", encoding="utf-8")

    def call(method, **params):
        sock.sendall((json.dumps({"id": 1, "method": method, "params": params}) + "\n").encode())
        answer = json.loads(lines.readline())
        if answer.get("error"):
            raise RuntimeError(f"{method}: {answer['error']}")
        return answer.get("result") or {}

    call("auth", token=(home / "control.token").read_text(encoding="utf-8").strip())
    return call


def state_of(home, url):
    try:
        rows = json.loads((home / "queue.json").read_text(encoding="utf-8") or "[]")
    except (OSError, ValueError):
        return None
    return next((r["state"]["kind"] for r in rows if r.get("url") == url), None)


def on_screen(hwnd, at):
    """A point of `hwnd`'s content, as EDM counts it, on screen."""
    scale = user32.GetDpiForWindow(hwnd) / 96
    corner = wintypes.POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(corner))
    return corner.x + at[0] * scale, corner.y + at[1] * scale


def shut_and_open(call, hwnd, window, pictures):
    """Clicks `window`'s ("main" or "dialog") Collapse sidebar, then the rail's Expand sidebar."""
    def at(words):
        texts = [t for t in call("ui.texts").get("texts") or [] if t.get("window") == window]
        return drawn.point(texts, (0, 0), words)

    def press(words):
        there = wait_for(lambda: at(words))
        if there:
            click(on_screen(hwnd, there))

    # A window may open with its rail: then it is opened first.
    if wait_for(lambda: at("Collapse sidebar") or at("Expand sidebar")) and at("Expand sidebar"):
        press("Expand sidebar")
    for words, then in (("Collapse sidebar", "Expand sidebar"), ("Expand sidebar", "Collapse sidebar")):
        if pictures:
            picture(pictures, f"{window}-{words.split()[0].lower()}.png")
        press(words)
        check(f"{window}: a click on {words} leaves {then} in its place",
              wait_for(lambda: at(then) and not at(words), 5), (at(words), at(then)))
    return at("Collapse sidebar")


def sidebar(call, pid, main, pictures):
    user32.SetWindowPos(main, HWND(-1), 10, 10, 1000, 700, 0)
    time.sleep(2)
    button = shut_and_open(call, main, "main", pictures)
    if not check("Collapse sidebar is drawn", button):
        return
    named = [t for t in call("ui.texts").get("texts") or [] if "sidebar" in t.get("text", "")]
    check("one button only, so none in the title bar", len(named) == 1, named)
    # The port does not list Options' words there: it is the row above, 36 px up.
    click(on_screen(main, (button[0], button[1] - 36)))
    options = wait_for(lambda: windows(pid, lambda _, t: t == "Options"))
    if not check("a click on the row above opens Options", options):
        return
    user32.SetWindowPos(options[0], HWND(-1), 0, 0, 0, 0, 0x1 | 0x2)  # above the main window; same size and place
    time.sleep(1)
    shut_and_open(call, options[0], "dialog", pictures)
    # By its title, in the middle of the bar at its top (contract row B42).
    before = place(options[0])
    scale = user32.GetDpiForWindow(options[0]) / 96
    drag((before[0] + before[2] / 2, before[1] + 18 * scale), (60, 40))
    after = place(options[0])
    if pictures:
        picture(pictures, "dialog-dragged.png")
    check("Options is dragged by its title, its size kept",
          after[0] - before[0] >= 30 and after[1] - before[1] >= 20 and after[2:] == before[2:],
          (before, after))
    user32.SendMessageW(options[0], 0x10, 0, 0)  # WM_CLOSE
    check("Options closes", wait_for(lambda: not windows(pid, lambda _, t: t == "Options")))


def run(home, site, url, pictures):
    app = subprocess.Popen([os.environ["EDM_BINARY"], "--control", "0"],
                           env=dict(os.environ, EDM_HOME=str(home)), stdout=subprocess.DEVNULL)
    try:
        call = port(home)
        main = wait_for(lambda: windows(app.pid, lambda _, t: t == "EDM" or t.endswith(" — EDM")), 40)
        if not check("EDM opens its window", main):
            return
        main = main[0]
        sidebar(call, app.pid, main, pictures)
        # Narrow, so that some buttons go under More, and above whatever else is open.
        user32.SetWindowPos(main, HWND(-1), 60, 40, 700, 600, 0)
        time.sleep(2)

        def more():
            at = drawn.main_point(call, (0, 0), "More")
            return on_screen(main, at) if at else None

        call("downloads.add", urls=[url], later=True)
        waiting = wait_for(lambda: state_of(home, url))
        check("a file added for later waits", waiting not in (None, "downloading", "completed"), waiting)
        at = wait_for(more)
        if not check("More is drawn in the narrow window", at):
            return

        def opened():
            click(at)
            return wait_for(lambda: menu_items(app.pid), 5)

        items = opened()
        if pictures:
            picture(pictures, "more-open.png")
        print("      the menu:", {words: "greyed" if i["greyed"] else "on" for words, i in items.items()})
        if not check("a click on More opens the system's menu", items):
            return
        greyed, start = items.get("Stop all"), items.get("Start queue")
        if not check("it holds Stop all greyed and Start queue on",
                     greyed and start and greyed["greyed"] and not start["greyed"], items):
            return
        click(greyed["at"])
        check("a click on the greyed Stop all changes nothing", state_of(home, url) == waiting, state_of(home, url))
        items = menu_items(app.pid) or opened()
        if not check("the menu is open for another choice", "Start queue" in items, items):
            return
        click(items["Start queue"]["at"])
        check("a click on Start queue downloads the file",
              wait_for(lambda: state_of(home, url) == "completed", 30), state_of(home, url))
        whole = (site / "later.bin").read_bytes()
        check("whole", any(f.is_file() and f.read_bytes() == whole
                           for f in (home / "downloads").rglob("later.bin")))
        check("the menu is gone and EDM answers", not menu_items(app.pid) and call("ui.inspect"))
    finally:
        app.terminate()
        app.wait(10)


def main():
    user32.SetProcessDPIAware()
    with tempfile.TemporaryDirectory(prefix="edm-more-", ignore_cleanup_errors=True) as folder:
        home, site = pathlib.Path(folder, "home"), pathlib.Path(folder, "site")
        (home / "downloads").mkdir(parents=True)
        site.mkdir()
        (site / "later.bin").write_bytes(os.urandom(300_000))
        (home / "settings.json").write_text(json.dumps({
            "download_dir": str(home / "downloads"), "show_progress": False, "show_complete": False,
            "popups_version": 3, "on_close": "exit"}), encoding="utf-8")
        server = http.server.ThreadingHTTPServer(
            ("127.0.0.1", 0), functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(site)))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        run(home, site, f"http://127.0.0.1:{server.server_port}/later.bin", sys.argv[1] if len(sys.argv) > 1 else None)
        server.shutdown()
    print(f"windows-more-check: {len(FAILED)} failed" if FAILED else "windows-more-check: all passed")
    return 1 if FAILED else 0


sys.exit(main())
