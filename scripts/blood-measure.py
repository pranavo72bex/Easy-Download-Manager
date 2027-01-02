#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

import os
import subprocess
import tempfile
import time
import hashlib
import shutil
import sys

BLOOD = os.path.expanduser("~/.blood/bin/blood")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BLOOD_DIR = os.path.join(ROOT, "blood")
UI_DIR = os.path.join(BLOOD_DIR, "edm-ui")
CLI_DIR = os.path.join(BLOOD_DIR, "edm-cli")

LIMITS = {
    "window_program": 5_500_000,
    "cli_program": 4_000_000,
}

def build(program_dir, entry, output):
    # Chosen by D6: --opt z, the fastest build under 5.5 MB (docs/gaps.md).
    subprocess.run(
        [BLOOD, "build", entry, "--release", "--opt", "z", "-o", output],
        cwd=program_dir,
        check=True,
        capture_output=True,
    )

def main():
    tmp = tempfile.mkdtemp(prefix="edm-measure-")
    try:
        window_bin = os.path.join(tmp, "edm-ui")
        cli_bin = os.path.join(tmp, "edm-cli")
        build(UI_DIR, "edm.ui.main", window_bin)
        build(CLI_DIR, "edm.cli.main", cli_bin)

        window_size = os.path.getsize(window_bin)
        cli_size = os.path.getsize(cli_bin)

        print(f"size of the window program: {window_size} bytes (limit {LIMITS['window_program']})")
        print(f"size of edm-cli: {cli_size} bytes (limit {LIMITS['cli_program']})")

        # Memory and time to first picture need a screen; leave them out.
        print("memory of the window and time to first picture: need a screen, not measured here")

        # edm-cli catalog, middle of 10 starts
        times = []
        for _ in range(10):
            t0 = time.perf_counter()
            subprocess.run([cli_bin, "catalog"], capture_output=True, env={**os.environ, "EDM_HOME": tmp})
            times.append((time.perf_counter() - t0) * 1000)
        times.sort()
        median = times[5]
        print(f"edm-cli catalog, middle of 10 starts: {median:.1f} ms (limit 100 ms)")

        # 50 MB through edm-cli
        site_dir = os.path.join(tmp, "site")
        os.makedirs(site_dir, exist_ok=True)
        big_file = os.path.join(site_dir, "big.zip")
        with open(big_file, "wb") as f:
            f.write(os.urandom(50 * 1024 * 1024))
        # Compute checksum
        sha = hashlib.sha256()
        with open(big_file, "rb") as f:
            for chunk in iter(lambda: f.read(65536), b""):
                sha.update(chunk)
        expected = sha.hexdigest()

        home_dir = os.path.join(tmp, "home")
        os.makedirs(home_dir, exist_ok=True)
        # Start HTTP server
        server = subprocess.Popen(
            [sys.executable, "-m", "http.server", "18768", "--bind", "127.0.0.1", "--directory", site_dir],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        time.sleep(1)
        t0 = time.perf_counter()
        result = subprocess.run(
            [cli_bin, "http://127.0.0.1:18768/big.zip"],
            capture_output=True,
            env={**os.environ, "EDM_HOME": home_dir},
        )
        elapsed = time.perf_counter() - t0
        server.terminate()
        server.wait()

        downloaded = os.path.join(home_dir, "Downloads", "Archives", "big.zip")
        if os.path.exists(downloaded):
            sha2 = hashlib.sha256()
            with open(downloaded, "rb") as f:
                for chunk in iter(lambda: f.read(65536), b""):
                    sha2.update(chunk)
            actual = sha2.hexdigest()
            mb_per_sec = (50 * 1024 * 1024 / (1024 * 1024)) / elapsed if elapsed > 0 else 0
            print(f"50 MB through edm-cli: {mb_per_sec:.1f} MB/s, checksum {actual} (expected {expected})")
            if actual != expected:
                print("CHECKSUM MISMATCH")
                return 1
        else:
            print("Download failed")
            return 1

        # Check limits
        if window_size > LIMITS["window_program"]:
            print(f"FAIL: window program too large ({window_size} > {LIMITS['window_program']})")
            return 1
        if cli_size > LIMITS["cli_program"]:
            print(f"FAIL: cli program too large ({cli_size} > {LIMITS['cli_program']})")
            return 1

        return 0
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
