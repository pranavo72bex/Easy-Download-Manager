#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Canary regression suite (recommendation #2): a small set of tests that guard
# previously fixed bugs. Runs in ai_guard() on every change. If any canary
# test fails, the change is refused — so a fix an earlier run made cannot be
# silently removed by a later run.

import subprocess
import sys


def read_canary_tests():
    """Read test names from docs/ai-harness/canary-tests.txt, skipping comments."""
    tests = []
    try:
        with open("docs/ai-harness/canary-tests.txt", encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line or line.startswith("#"):
                    continue
                tests.append(line)
    except OSError:
        pass
    return tests


def main():
    tests = read_canary_tests()
    if not tests:
        print("canary: no canary tests configured (skipping)", file=sys.stderr)
        return 0

    # Build a nextest filter: test(~name1) | test(~name2) | ...
    filter = " | ".join(f"test(~{t})" for t in tests)
    r = subprocess.run(
        ["cargo", "nextest", "run", "--workspace", "--no-fail-fast", "-E", filter],
        capture_output=True, text=True,
    )
    if r.returncode == 0:
        return 0

    # Find which canary tests failed.
    failed = []
    for line in (r.stdout + r.stderr).splitlines():
        if "FAILED" in line or "panicked" in line.lower():
            for t in tests:
                if t in line and t not in failed:
                    failed.append(t)

    print("canary: a regression test failed — a previously fixed bug may have returned:", file=sys.stderr)
    for t in failed:
        print(f"  FAILED: {t}", file=sys.stderr)
    print(
        "Refusing: restore the canary test's behavior, or update docs/ai-harness/canary-tests.txt "
        "and docs/BUGLOG.md in the same commit with the maintainer's approval.",
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())