#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""Pictures the GPUI and the Blood window on the same six made-up downloads (macOS).

    python3 scripts/blood-window-compare.py <blood program> <folder for the pictures> [command [row]]

Writes gpui.png and blood.png. With a command (`file.properties`), GPUI runs it on download
`row` (1 to 6; 6 failed, 2 is finished) before its picture. The Blood window takes no
commands: to picture a state of it, build a copy that starts in that state.
Uses a new empty home in the folder, never a person's own downloads.
"""

import http.server
import json
import os
import pathlib
import socket
import socketserver
import subprocess
import sys
import tempfile
import threading
import time

GPUI = os.path.expanduser("~/.cache/cargo-target/debug/edm-gpui")
SIZE = 2 * 1024 * 1024
FILES = ["Ubuntu-24.04-desktop.iso", "Annual%20report.pdf", "holiday-video.mp4", "song.mp3",
         "slow-archive.zip", "missing-installer.dmg"]
WINDOWS = """import CoreGraphics
let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String:Any]]
for w in all where "\\(w[kCGWindowOwnerPID as String]!)" == CommandLine.arguments[1] {
  let b = w[kCGWindowBounds as String] as! [String:Any]
  if (b["Height"] as! Double) > 200 { print(w[kCGWindowNumber as String]!) }
}
"""


class Files(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_HEAD(self):
        self.do_GET()

    def do_GET(self):
        name = self.path.rsplit("/", 1)[1]
        if name.startswith("missing"):
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Length", str(SIZE))
        self.end_headers()
        if self.command == "HEAD":
            return
        try:
            for _ in range(SIZE // 16384):
                self.wfile.write(b"x" * 16384)
                if name.startswith("slow"):
                    time.sleep(0.3)
        except OSError:
            pass


def picture(pid, to, swift):
    """The front window of `pid`."""
    found = subprocess.run(["swift", str(swift), str(pid)], capture_output=True, text=True).stdout.split()
    if not found:
        sys.exit(f"no window to picture for {to.name}")
    subprocess.run(["screencapture", "-x", "-o", "-l", found[0], str(to)], check=True)
    print(to)


def end(program):
    program.terminate()
    try:
        program.wait(12)
    except subprocess.TimeoutExpired:
        program.kill()


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    blood, out = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
    home = pathlib.Path(tempfile.mkdtemp(dir=out))
    (home / "downloads").mkdir()
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "categorize": True, "show_progress": False,
        "show_complete": False, "popups_version": 3, "theme": "dark"}))
    (home / "window.json").write_text(json.dumps({
        "format": 1, "x": 120, "y": 80, "width": 900, "height": 600, "state": "windowed", "display": None}))
    swift = home / "windows.swift"
    swift.write_text(WINDOWS)
    env = dict(os.environ, EDM_HOME=str(home))
    server = socketserver.ThreadingTCPServer(("127.0.0.1", 0), Files)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()

    gpui = subprocess.Popen([GPUI, "--control", "0"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        port = home / "control.port"
        for _ in range(100):
            if port.exists() and port.read_text().strip():
                break
            time.sleep(0.1)
        link = socket.create_connection(("127.0.0.1", int(port.read_text())), timeout=20)
        lines = link.makefile("r")

        def call(method, **params):
            link.sendall((json.dumps({"id": 1, "method": method, "params": params}) + "\n").encode())
            said = json.loads(lines.readline())
            if not said.get("ok"):
                sys.exit(f"{method}: {said}")

        call("auth", token=(home / "control.token").read_text().strip())
        for name in FILES:
            call("downloads.add", urls=[f"http://127.0.0.1:{server.server_address[1]}/files/{name}"])
        time.sleep(5)
        if len(sys.argv) > 3:
            call("ui.select", ids=[int(sys.argv[4]) if len(sys.argv) > 4 else 2])
            call("command.run", id=sys.argv[3])
            time.sleep(2.5)
        picture(gpui.pid, out / "gpui.png", swift)
    finally:
        end(gpui)
    window = subprocess.Popen([blood], env=env)
    try:
        time.sleep(5)
        picture(window.pid, out / "blood.png", swift)
    finally:
        end(window)


if __name__ == "__main__":
    main()
