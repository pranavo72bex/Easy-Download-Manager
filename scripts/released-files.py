#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""Has a released EDM save the files that `crates/edm-shell/tests/released_files.rs` opens.

    python3 scripts/released-files.py 0.10.8 /path/to/EDM.app/Contents/MacOS/edm-gpui

Run it once for each release (docs/RELEASING.md), with that release's own program, on a Mac or
Linux. EDM runs in a home of its own, so it registers nothing and reads nothing of yours. Every
address, name and passphrase is made up, and the one server is this script's, on this computer.
"""

import http.server
import json
import os
import pathlib
import shutil
import socket
import subprocess
import sys
import threading
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
# Written into the saved files, so a plain path that names nobody; the test puts its own there.
HOME = pathlib.Path("/tmp/edm-released")
SIZE = 512 * 1024
# The test makes the same bytes, to serve the rest and compare the whole.
DATA = bytes((i // 1024) % 251 for i in range(SIZE))
FIXTURES = ROOT / "crates/edm-shell/tests/fixtures/released"
PASSPHRASE = (FIXTURES / "passphrase.txt").read_text(encoding="utf-8").strip()
LOGIN = "made-up"


class Server(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def do_HEAD(self):
        self.do_GET()

    def do_GET(self):
        size = SIZE if "half" in self.path else 1024
        first, last = 0, size - 1
        asked = self.headers.get("Range")
        if asked:
            a, b = asked.removeprefix("bytes=").split("-")
            first, last = int(a), min(int(b or last), last)
        self.send_response(206 if asked else 200)
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("ETag", '"made-up"')
        self.send_header("Content-Length", str(last - first + 1))
        if asked:
            self.send_header("Content-Range", f"bytes {first}-{last}/{size}")
        self.end_headers()
        if self.command == "HEAD":
            return
        try:
            for at in range(first, last + 1, 4096):
                self.wfile.write(DATA[at:min(at + 4096, last + 1)])
                if "half" in self.path:
                    time.sleep(0.1)
        except OSError:
            self.close_connection = True


def until(what, seconds, ready):
    end = time.time() + seconds
    while time.time() < end:
        found = ready()
        if found:
            return found
        time.sleep(0.1)
    sys.exit(f"gave up after {seconds} s waiting for {what}")


def main():
    version, program = sys.argv[1], sys.argv[2]
    out = FIXTURES / version
    if HOME.exists():
        sys.exit(f"{HOME} is there already: look at it, then move it away")
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Server)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    site = f"http://127.0.0.1:{server.server_port}"
    (HOME / "downloads").mkdir(parents=True)
    (HOME / "settings.json").write_text(json.dumps({
        "download_dir": str(HOME / "downloads"), "theme": "dark", "popups_version": 3, "connections": 3,
        "show_complete": False, "site_rules": [{"host": "slow.example.com", "speed": 64}]}), encoding="utf-8")
    edm = subprocess.Popen([program, "--control", "0"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           env=dict(os.environ, EDM_HOME=str(HOME), EDM_NO_SECRET_STORE="1"))
    try:
        port = HOME / "control.port"
        until("EDM's port", 120, lambda: port.exists() and port.read_text().strip())
        line = socket.create_connection(("127.0.0.1", int(port.read_text())), timeout=60)
        replies = line.makefile("r", encoding="utf-8")

        def call(method, **params):
            line.sendall((json.dumps({"id": 1, "method": method, "params": params}) + "\n").encode())
            reply = json.loads(replies.readline())
            if "error" in reply:
                sys.exit(f"{method}: {reply}")
            return reply.get("result")

        def row(name):
            return next((r for r in call("queue.list") if name in r["url"]), None)

        def state(name, kind):
            return until(f"{name} to be {kind}", 60, lambda: (row(name) or {}).get("state", {}).get("kind") == kind)

        call("auth", token=(HOME / "control.token").read_text().strip())
        # Over 500 rows, so that a change to one goes to queue.journal: a shorter list is
        # written whole each time (`PRETTY_UP_TO`).
        call("downloads.add", urls=[f"{site}/whole-{n:03}.bin" for n in range(500)])
        call("downloads.add", urls=[f"http://{LOGIN}:{LOGIN}@127.0.0.1:{server.server_port}/signed.bin"])
        until("the small files", 200, lambda: all(r["state"]["kind"] == "completed" for r in call("queue.list")))
        call("downloads.add", urls=[f"{site}/half.bin"])
        until("half of half.bin", 60, lambda: ((row("half.bin") or {}).get("progress") or {}).get("downloaded", 0) > SIZE // 3)
        call("downloads.pause", ids=[row("half.bin")["id"]])
        state("half.bin", "paused")
        # EDM writes settings.json itself once one is changed.
        call("command.run", id="downloads.speed.low")

        call("ui.window", to="shown")
        time.sleep(1)
        backup = HOME / "EDM.dmbackup"
        call("ui.choose", path=str(backup))
        call("command.run", id="program.back_up")
        until("the backup dialog", 20, lambda: "Passphrase again" in str(call("ui.texts")))
        time.sleep(1)
        call("ui.type", text=PASSPHRASE)
        time.sleep(0.5)
        call("ui.key", key="Tab")
        call("ui.type", text=PASSPHRASE)
        time.sleep(0.5)
        call("ui.click", text="Back up")
        until("the backup", 60, lambda: backup.exists() and backup.stat().st_size)
        time.sleep(2)
    finally:
        # Killed, not asked to quit: a journal is folded into queue.json by a quit.
        edm.kill()
        edm.wait()
    shutil.rmtree(out, ignore_errors=True)
    shutil.copytree(HOME, out, ignore=shutil.ignore_patterns("control*", "*.log", "*.bin", "inbox", "instance.lock"))
    shutil.rmtree(HOME)
    (out / "site.txt").write_text(site + "\n", encoding="utf-8")
    for path in sorted(out.rglob("*")):
        if path.is_file():
            print(f"{path.stat().st_size:>8} {path.relative_to(out)}")


main()
