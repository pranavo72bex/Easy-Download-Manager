#!/usr/bin/env python3
# Copyright (C) 2026 pranav.jha and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""The README's torrent demo, recorded from the real window.

    python3 scripts/readme-torrent.py            # docs/demo-torrent.gif

EDM's GPUI window (`target/debug/edm-gpui`, or EDM_BINARY) is started with a
home of its own, in the dark look, and a local torrent swarm is stood up on
loopback (one seeder, one tracker, via `examples/torrent_swarm`): nothing
reaches the public network. EDM is handed the torrent's magnet link over its
control port and the window is recorded (`screencapture -v`) while the torrent
fetches its pieces and completes. ffmpeg makes the recording a GIF. macOS;
needs ffmpeg and the screen recording permission for the terminal.
"""

import http.server  # noqa: F401  (kept for symmetry with the other demo scripts)
import importlib.util
import json
import pathlib
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time

for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "docs"
MiB = 1024 * 1024
SECONDS = 14
FPS = 10
WIDTH = 960

SWARM = [
    "cargo",
    "run",
    "-q",
    "-p",
    "edm-core",
    "--example",
    "torrent_swarm",
]


class Dm:
    """EDM driven over its control port, as readme-shots.py's Dm."""

    def __init__(self, home):
        self.home = home
        self.proc = subprocess.Popen(
            [str(pathlib.Path(__import__("os").environ.get("EDM_BINARY")
                                          or ROOT / "target/debug/edm-gpui")),
             "--control", "0"],
            env=dict(__import__("os").environ, EDM_HOME=str(home)),
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        port = home / "control.port"
        for _ in range(200):
            if port.exists() and port.read_text(encoding="utf-8").strip():
                break
            time.sleep(0.1)
        import socket
        self.conn = socket.create_connection(("127.0.0.1", int(port.read_text(encoding="utf-8").strip())), timeout=60)
        self.replies = self.conn.makefile("r", encoding="utf-8")
        self.call("auth", token=(home / "control.token").read_text(encoding="utf-8").strip())

    def call(self, method, **params):
        self.conn.sendall((json.dumps({"id": 1, "method": method, "params": params}) + "\n").encode())
        reply = json.loads(self.replies.readline())
        if not reply.get("ok"):
            raise RuntimeError(f"{method}: {reply.get('error')}")
        return reply.get("result")

    def rows(self):
        return self.call("queue.list") or []

    def wait(self, name, kinds, seconds=60):
        end = time.time() + seconds
        while time.time() < end:
            row = next((r for r in self.rows() if name in r.get("url", "")), None)
            if row and row["state"]["kind"] in kinds:
                return row
            time.sleep(0.2)
        raise RuntimeError(f"{name} never became {kinds}")

    def quit(self):
        self.proc.terminate()
        self.proc.wait(20)


def in_front(edm):
    edm.call("ui.window", to="shown")
    subprocess.run(["osascript", "-e", 'tell application "System Events" to set frontmost of '
                    f"(first process whose unix id is {edm.proc.pid}) to true"], capture_output=True)
    time.sleep(1.0)


def record(box, path):
    x0, y0, x1, y1 = (round(v) for v in box)
    return subprocess.Popen(
        ["screencapture", "-x", "-v", "-V", str(SECONDS), f"-R{x0},{y0},{x1 - x0},{y1 - y0}", str(path)],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def to_gif(movie, gif):
    palette = movie.with_suffix(".png")
    scale = f"fps={FPS},scale={WIDTH}:-1:flags=lanczos"
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(movie), "-vf",
                    f"{scale},palettegen=stats_mode=diff", str(palette)], check=True)
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(movie), "-i", str(palette),
                    "-lavfi", f"{scale}[x];[x][1:v]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle",
                    "-loop", "0", str(gif)], check=True)


def main():
    if sys.platform != "darwin":
        sys.exit("the torrent demo is recorded on macOS, with screencapture")
    binary = pathlib.Path(__import__("os").environ.get("EDM_BINARY") or ROOT / "target/debug/edm-gpui")
    if not binary.exists():
        sys.exit(f"no EDM at {binary}: cargo build -p edm-gpui")
    if not shutil.which("ffmpeg"):
        sys.exit("no ffmpeg: brew install ffmpeg")
    OUT.mkdir(parents=True, exist_ok=True)
    work = pathlib.Path(tempfile.mkdtemp(prefix="edm-torrent-", dir="/tmp"))
    swarm = None
    edm = None
    try:
        # One seeder and one tracker on loopback, nothing public.
        swarm = subprocess.Popen(SWARM, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        first = swarm.stdout.readline()
        info = json.loads(first)
        magnet = info["magnet"]
        print(f"swarm: {magnet}", flush=True)

        home = work / "home"
        downloads = home / "downloads"
        downloads.mkdir(parents=True)
        (home / "settings.json").write_text(json.dumps({
            "theme": "dark", "download_dir": str(downloads), "show_progress": False,
            "show_complete": False, "popups_version": 3,
        }), encoding="utf-8")
        (home / "browser-hint.hidden").write_text("", encoding="utf-8")
        edm = Dm(home)
        try:
            time.sleep(1.5)
            in_front(edm)
            edm.call("downloads.add", urls=[magnet])
            row = edm.wait("payload", {"running", "completed", "paused"}, 60)
            print(f"torrent row: {row['state']['kind']}", flush=True)
            in_front(edm)
            box = edm.call("ui.windows")["main"]
            movie = work / "demo.mov"
            recording = record(box, movie)
            time.sleep(SECONDS)
            recording.wait(SECONDS + 10)
            if not movie.exists():
                sys.exit("nothing was recorded: give the terminal the screen recording permission")
            to_gif(movie, OUT / "demo-torrent.gif")
            print(OUT / "demo-torrent.gif")
        finally:
            edm.quit()
    finally:
        if edm is not None:
            try:
                edm.quit()
            except Exception:
                pass
        if swarm is not None:
            swarm.send_signal(signal.SIGTERM)
            try:
                swarm.wait(10)
            except subprocess.TimeoutExpired:
                swarm.kill()
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
