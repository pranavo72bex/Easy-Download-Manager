#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Behavioral baselines beyond window layout goldens (Priority 5).
#
# docs/behaviour-baseline/behavior/manifest.json maps each behaviour-contract.md
# row to the test file(s) that verify it. This script checks that no such test
# file has been changed in a way that weakens an assertion (removed assert!,
# changed == to !=, dropped a check). Called from ai_guard().

import json
import re
import subprocess
import sys


def git(*args):
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else ""


def load_manifest():
    try:
        with open("docs/behaviour-baseline/behavior/manifest.json", encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def removed_assertions(path):
    """Lines removed from path that look like assertions (assert!, assert_eq!, etc.)."""
    out = subprocess.run(
        ["git", "diff", "-U0", "HEAD", "--", path],
        capture_output=True, text=True,
    )
    if out.returncode != 0:
        return []
    removed = []
    for line in out.stdout.splitlines():
        if line.startswith("-") and not line.startswith("---"):
            body = line[1:].strip()
            if re.search(r"\bassert(!?|_eq!|_ne!|_lt!|_gt!|_le!|_ge!|_matches!)\b", body):
                removed.append(body)
    return removed


def main():
    manifest = load_manifest()
    if not manifest:
        print("behavior-check: no manifest (skipping)", file=sys.stderr)
        return 0

    rows = manifest.get("behaviour-baseline", {}).get("rows", {})
    if not rows:
        return 0

    # Test files referenced by behavior baselines.
    watched = set()
    row_tests = {}
    for rid, info in rows.items():
        tests = info.get("tests", [])
        row_tests[rid] = tests
        for t in tests:
            watched.add(t)

    # Which watched test files are in the diff?
    diff_names = git("diff", "--name-only", "HEAD").split()
    changed_watched = [n for n in diff_names if n in watched]
    if not changed_watched:
        return 0

    # For each changed watched test file, check removed assertions.
    problems = []
    for path in changed_watched:
        removed = removed_assertions(path)
        if removed:
            # Find which row(s) this test guards.
            guarding = [rid for rid, tests in row_tests.items() if path in tests]
            problems.append((path, guarding, removed))

    if problems:
        print("behavior-check: a behavior baseline's test lost assertions:", file=sys.stderr)
        for path, guarding, removed in problems:
            print(f"  {path} (guards: {', '.join(guarding)})", file=sys.stderr)
            for r in removed[:5]:
                print(f"    removed: {r[:120]}", file=sys.stderr)
        print(
            "Refusing: weakening a behavior baseline's test removes protection for a "
            "contract row. Restore the assertion, or update docs/behaviour-contract.md "
            "and the baseline in the same commit with the maintainer's approval.",
            file=sys.stderr,
        )
        return 1

    return 0


if __name__ == "__main__":
    sys.exit(main())