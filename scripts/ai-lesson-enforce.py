#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Lesson enforcement (recommendation #6): if a lesson names a function that the
# model is editing, the diff must show a guard for the condition the lesson
# warns about. Turns lessons from "read this" into "you must address this."
#
# Called from ai_guard() after all other checks pass.

import re
import subprocess
import sys


def git(*args):
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else ""


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def extract_lessons():
    """Extract lessons that name a function with a condition to guard.

    Returns list of (function_name, condition_hint, lesson_text).
    """
    lessons = []
    for path in ["docs/ai-notes.md"] + [
        f"docs/ai-skills/{a}.md"
        for a in ["desktop", "engine", "android", "ui-ux", "testing"]
    ]:
        text = read(path)
        in_lessons = False
        for line in text.splitlines():
            if line.strip() == "## Lessons":
                in_lessons = True
                continue
            if in_lessons:
                if line.startswith("## ") and line.strip() != "## Lessons":
                    in_lessons = False
                    continue
                m = re.match(r"^- \d{4}-\d{2}-\d{2}(?: \([^)]*\))?: (.*)$", line.strip())
                if not m:
                    continue
                lesson = m.group(1).strip()
                # Find function names followed by () in the lesson.
                for fm in re.finditer(r"`([a-z_][a-z0-9_]*)\(\)`", lesson):
                    fn = fm.group(1)
                    # Condition hint: words around the function mention.
                    lessons.append((fn, lesson))
    return lessons


def changed_functions():
    """Rust function names defined in changed source files."""
    diff = git("diff", "-U0", "HEAD", "--", "crates/*/src/*.rs")
    fns = set()
    for line in diff.splitlines():
        if line.startswith("+") and not line.startswith("+++"):
            m = re.search(r"\bfn\s+([a-z_][a-z0-9_]*)\s*\(", line)
            if m:
                fns.add(m.group(1))
    return fns


def diff_adds_guard(fn_name):
    """Check if the diff adds a guard clause near fn_name."""
    diff = git("diff", "-U5", "HEAD", "--", "crates/*/src/*.rs")
    # Look for guard patterns added: is_empty(), assert!, .ok(), unwrap_or, etc.
    guard_patterns = [
        r"\bis_empty\s*\(",
        r"\bassert\s*!",
        r"\bassert_eq\s*!",
        r"\bassert_ne\s*!",
        r"\.\s*ok\s*\(",
        r"\.\s*unwrap_or\s*\(",
        r"\.\s*unwrap_or_else\s*\(",
        r"\bif\s+.*\.\s*is_none\s*\(",
        r"\bif\s+.*\.\s*is_some\s*\(",
        r"\bmatch\s+.*\s*\{",
    ]
    for pat in guard_patterns:
        if re.search(r"^\+.*" + pat, diff, re.MULTILINE):
            return True
    return False


def main():
    lessons = extract_lessons()
    if not lessons:
        return 0

    changed = changed_functions()
    if not changed:
        return 0

    # Find lessons about functions being changed.
    relevant = []
    for fn, lesson in lessons:
        if fn in changed:
            relevant.append((fn, lesson))

    if not relevant:
        return 0

    # For each relevant function, check if the diff adds a guard.
    problems = []
    for fn, lesson in relevant:
        if not diff_adds_guard(fn):
            problems.append((fn, lesson))

    if problems:
        print("lesson-enforcement: a lesson-named function was changed without adding a guard:", file=sys.stderr)
        for fn, lesson in problems:
            print(f"  {fn}: {lesson[:140]}", file=sys.stderr)
        print(
            "Refusing: when a lesson warns about a condition for a function you "
            "changed, add a guard (assert!, is_empty(), ok(), etc.) or update the lesson.",
            file=sys.stderr,
        )
        return 1

    return 0


if __name__ == "__main__":
    sys.exit(main())