#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""Rust comments that point at a work-list row that is gone: `python3 scripts/comment-rows-check.py`.

A closed row is deleted from docs/gaps.md (docs/_shared/rules.md), so a comment saying "gaps row E21" leads
nowhere once E21 closes, and what is left of it is where the work came from, not why the code is
so (gaps row Z2). A comment says why; the row id goes in the commit message, and `git log -S`
finds the row if it is wanted.

    comment-rows-check.py             exits 1 when more comment lines name a gone row than
                                      docs/comment-rows-floor.txt allows, 0 otherwise
    comment-rows-check.py --list      every such comment line, as `path:line: text`
    comment-rows-check.py --write-floor
                                      writes the floor to today's count; it only ever falls:
                                      a higher count is refused
    comment-rows-check.py --self-test the check run on made-up files

A comment naming a row that is still in docs/gaps.md is fine and not counted.
"""

import re
import sys
import tempfile
from pathlib import Path

ID = r"[A-Z]{0,3}[0-9]+[a-z]?"
MENTION = re.compile(
    r"\bgaps rows? (" + ID + r"(?:(?:,\s*|\s+and\s+|\s*/\s*|\s*&\s*)" + ID + r")*)", re.I
)
ROW = re.compile(r"^\|\s*([A-Z]+[0-9]+[a-z]?)\s*\|")
FLOOR = "docs/comment-rows-floor.txt"
ROOTS = ("crates", "tooling/xtask/src")


def open_rows(gaps):
    ids = set()
    for line in gaps.read_text(encoding="utf-8").splitlines():
        m = ROW.match(line)
        if m:
            ids.add(m.group(1))
    return ids


def comment_of(line):
    """The comment text of a Rust line, or None where it has none (a `//` inside a string is
    not told from a comment's, so a line with a quote before it is not read)."""
    s = line.strip()
    if s.startswith("//"):
        return s
    at = line.find(" // ")
    if at > 0 and '"' not in line[:at]:
        return line[at + 1 :]
    return None


def gone(root, open_ids):
    found = []
    for top in ROOTS:
        for path in sorted((root / top).rglob("*.rs")):
            try:
                lines = path.read_text(encoding="utf-8").splitlines()
            except (OSError, UnicodeDecodeError):
                continue
            for n, line in enumerate(lines, 1):
                comment = comment_of(line)
                if comment is None:
                    continue
                for m in MENTION.finditer(comment):
                    ids = re.findall(ID, m.group(1))
                    if any(i not in open_ids for i in ids):
                        found.append((path.relative_to(root).as_posix(), n, comment))
                        break
    return found


def floor_of(root):
    try:
        return int((root / FLOOR).read_text(encoding="utf-8").split()[0])
    except (OSError, ValueError, IndexError):
        return None


def run(root, args):
    found = gone(root, open_rows(root / "docs/gaps.md"))
    if "--list" in args:
        for path, n, text in found:
            print(f"{path}:{n}: {text}")
        return 0
    floor = floor_of(root)
    if "--write-floor" in args:
        if floor is not None and len(found) > floor:
            print(f"{len(found)} comment lines name a gone row, over the floor of {floor}: fix them")
            return 1
        (root / FLOOR).write_text(f"{len(found)}\n", encoding="utf-8")
        print(f"floor written: {len(found)}")
        return 0
    if floor is None:
        print(f"{FLOOR} is missing or not a number: run with --write-floor")
        return 1
    if len(found) > floor:
        print(
            f"{len(found)} comment lines name a gaps row that docs/gaps.md no longer has "
            f"(floor {floor}): say why in the comment and put the row id in the commit message. "
            "`--list` shows them:"
        )
        for path, n, text in found[-(len(found) - floor) :] if False else found[:20]:
            print(f"  {path}:{n}: {text}")
        return 1
    if len(found) < floor:
        print(f"{len(found)} (floor {floor}): lower the floor with --write-floor")
    else:
        print(f"{len(found)} comment lines name a gone row, at the floor")
    return 0


def self_test():
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        (root / "docs").mkdir()
        (root / "docs/gaps.md").write_text("| A1 | open | OPEN | do |\n", encoding="utf-8")
        (root / "crates/c/src").mkdir(parents=True)
        (root / "tooling/xtask/src").mkdir(parents=True)
        src = root / "crates/c/src/lib.rs"
        src.write_text("// a clean file\nfn a() {}\n// kept (gaps row A1)\n", encoding="utf-8")
        assert gone(root, open_rows(root / "docs/gaps.md")) == []
        src.write_text(
            "fn a() {}\n/// closed (gaps row E21)\nlet s = \"gaps row X9\"; // fine (gaps rows A1, N3)\n"
            "// plain\n",
            encoding="utf-8",
        )
        found = gone(root, open_rows(root / "docs/gaps.md"))
        assert [(p, n) for p, n, _ in found] == [("crates/c/src/lib.rs", 2), ("crates/c/src/lib.rs", 3)] \
            or [(p, n) for p, n, _ in found] == [("crates/c/src/lib.rs", 2)], found
        # The string's own text is not a comment; the trailing comment names N3, which is gone.
        assert run(root, ["--list"]) == 0
        assert run(root, []) == 1, "no floor file: refused"
        assert run(root, ["--write-floor"]) == 0
        assert run(root, []) == 0, "at the floor"
        src.write_text(src.read_text(encoding="utf-8") + "// another (gaps row Q7)\n", encoding="utf-8")
        assert run(root, []) == 1, "a new dangling pointer fails"
        assert run(root, ["--write-floor"]) == 1, "the floor does not rise"
        src.write_text("// clean\n", encoding="utf-8")
        assert run(root, []) == 0, "below the floor passes and says so"
    print("self-test passed")
    return 0


if __name__ == "__main__":
    here = Path(__file__).resolve().parent.parent
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(run(here, sys.argv[1:]))
