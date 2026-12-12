#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""A picture of EDM's window, for checking a visual change by eye.

It starts the real binary on a throwaway home, with a
local server and a few downloads in the states a window has to draw (done,
running, paused, failed), drives it over the control protocol, and saves
PNGs:

    python3 scripts/ui-shot.py out-dir [command-id ...]
    EDM_SHOT_SIZE=412x915 python3 scripts/ui-shot.py out-dir   # a phone-wide window

With command ids (as `commands.list` names them), each is run and the window
is photographed after it as well, so a dialog can be looked at; `click:Words`
clicks those words instead (a tab of the dialog open). A dialog's own window
is pictured beside the main one (`-dialog.png`, macOS).
Nothing outside the temporary home and the given folder is touched.
"""
import http.server
import json
import os
import pathlib
import shutil
import socket
import socketserver
import subprocess
import sys
import tempfile
import threading
import time

# UTF-8 for this script's own output, whatever the console's code page (gaps row X4).
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass

ROOT = pathlib.Path(__file__).resolve().parent.parent
BINARY = pathlib.Path(os.environ.get("EDM_BINARY") or ROOT / "target/debug/edm-gpui")
SIZE = 2 * 1024 * 1024


class Files(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        name = self.path.rsplit("/", 1)[-1]
        if name.startswith("missing"):
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(SIZE))
        self.end_headers()
        # A slow file stays running for the picture; the rest arrive at once.
        slow = name.startswith("slow")
        chunk = b"x" * 16384
        try:
            for _ in range(SIZE // len(chunk)):
                self.wfile.write(chunk)
                if slow:
                    time.sleep(0.05)
        except OSError:
            pass


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    commands = sys.argv[2:]

    server = socketserver.ThreadingTCPServer(("127.0.0.1", 0), Files)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()
    origin = f"http://127.0.0.1:{server.server_address[1]}"

    # Under /tmp, not the system's per-user temporary folder: the window
    # shows the download folder, and that folder's path is unique to the
    # computer and its user (/var/folders/xx/<id>/T on macOS), which the
    # README's pictures carried.
    home = pathlib.Path(tempfile.mkdtemp(prefix="edm-ui-shot-", dir="/tmp" if os.path.isdir("/tmp") else None))
    (home / "downloads").mkdir()
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "categorize": True, "show_progress": False,
        "show_complete": False,
        # This edition's pop-ups' number: without it EDM reads the file as an older edition's
        # and turns every pop-up back on (Download complete opened over each dialog pictured).
        "popups_version": 2,
        # EDM_SHOT_THEME=light|dark|classic|system picks the look to photograph.
        "theme": os.environ.get("EDM_SHOT_THEME", "system"),
        # EDM_SHOT_LANG=de|fr|... photographs it in that language.
        "language": os.environ.get("EDM_SHOT_LANG", ""),
        # EDM_SHOT_TEXT_SIZE=1.5|2.0 photographs it at a larger text size.
        "text_size": float(os.environ.get("EDM_SHOT_TEXT_SIZE", "1.0")),
    }), encoding="utf-8")
    # EDM_SHOT_SIZE=412x915 opens the window that size (in points), as EDM opens one it kept:
    # under 600 wide, the phone's layout, pictured on a computer.
    if os.environ.get("EDM_SHOT_SIZE"):
        width, height = (float(n) for n in os.environ["EDM_SHOT_SIZE"].lower().split("x"))
        (home / "window.json").write_text(json.dumps({
            "format": 1, "x": 120, "y": 80, "width": width, "height": height,
            "state": "windowed", "display": None,
        }), encoding="utf-8")
    env = dict(os.environ, EDM_HOME=str(home))
    app = subprocess.Popen([BINARY, "--control", "0"], env=env,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        port_file = home / "control.port"
        for _ in range(100):
            if port_file.exists() and port_file.read_text(encoding="utf-8").strip():
                break
            time.sleep(0.1)
        conn = socket.create_connection(("127.0.0.1", int(port_file.read_text(encoding="utf-8"))), timeout=30)
        replies = conn.makefile("r", encoding="utf-8")

        def call(method, **params):
            conn.sendall((json.dumps({"id": 1, "method": method, "params": params}) + "\n").encode())
            started = time.time()
            reply = json.loads(replies.readline())
            if os.environ.get("EDM_SHOT_TRACE"):
                print(method, round(time.time() - started, 2), str(reply)[:100])
            return reply

        call("auth", token=(home / "control.token").read_text(encoding="utf-8").strip())
        for name in ("Ubuntu-24.04-desktop.iso", "Annual report.pdf", "holiday-video.mp4",
                     "song.mp3", "slow-archive.zip", "missing-installer.dmg"):
            call("downloads.add", urls=[f"{origin}/files/{name}"])
        time.sleep(3)
        # One paused, as a person leaves one.
        rows = call("queue.list").get("result") or []
        slow = [r["id"] for r in rows if "slow" in r.get("url", "")]
        if slow:
            call("ui.select", ids=slow)

        def shoot(name):
            shot = call("ui.screenshot", name=name)
            if shot.get("ok"):
                target = out / f"{name}.png"
                shutil.copy(shot["result"]["path"], target)
                print(target)
            else:
                print(f"{name}: {shot.get('error')}")

        def shoot_dialog(name):
            # A dialog is a window of its own: pictured from the screen, over the rectangle
            # EDM says the last one opened stands on (macOS; as human-qa.py does).
            info = call("ui.windows").get("result", {}) or {}
            shown = [d["outer"] for d in info.get("dialogs", []) if d.get("outer")]
            if not shown or sys.platform not in ("darwin", "linux"):
                return
            x0, y0, x1, y1 = shown[-1]
            if sys.platform == "linux":
                # Under Xvfb: the screen's rectangle cropped out with ImageMagick.
                target = out / f"{name}-dialog.png"
                subprocess.run(["import", "-window", "root", "-crop",
                                f"{round(x1 - x0)}x{round(y1 - y0)}+{round(x0)}+{round(y0)}", str(target)],
                               capture_output=True)
                if target.is_file():
                    print(target)
                return
            # EDM to the front first: the rectangle is the screen's, and another app's window
            # over it (an editor) was pictured in its place.
            subprocess.run(["osascript", "-e", "tell application \"System Events\" to set frontmost of "
                            f"(first process whose unix id is {app.pid}) to true"], capture_output=True)
            time.sleep(0.5)
            target = out / f"{name}-dialog.png"
            subprocess.run(["screencapture", "-x", f"-R{round(x0)},{round(y0)},{round(x1 - x0)},{round(y1 - y0)}",
                            str(target)], capture_output=True)
            if target.is_file():
                print(target)

        shoot("window")
        for command in commands:
            # click:Words clicks those words (a tab in the dialog open), then pictures it.
            if command.startswith("click:"):
                reply = call("ui.click", text=command[len("click:"):])
            else:
                reply = call("command.run", id=command)
            if not reply.get("ok"):
                print(f"{command}: {reply.get('error')}")
            time.sleep(0.6)
            shoot(command.replace(".", "-"))
            shoot_dialog(command.replace(".", "-"))
    finally:
        app.terminate()
        try:
            app.wait(10)
        except subprocess.TimeoutExpired:
            app.kill()
        server.shutdown()
        shutil.rmtree(home, ignore_errors=True)


main()
