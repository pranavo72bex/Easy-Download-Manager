#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""The one next step of docs/gaps.md, with all that is needed to do it.

    python3 -I scripts/gaps-next.py          the next step
    python3 -I scripts/gaps-next.py J1       the next step of card J1, whatever it needs
    python3 -I scripts/gaps-next.py --check  the script's own test

The work list is too long to read whole. Prints `LOOP: EMPTY` when no step is left to do.
"""

import os
import re
import sys

# Where the files are that a step of card C3 names in short, such as `window/menus.rs`.
GPUI = "crates/edm-gpui/src/"


def expand(words):
    """`A1 to A3, B2` -> A1 A2 A3 B2."""
    out = []
    for a, x, b, y in re.findall(r"\b([A-Z])(\d+)(?: to ([A-Z])(\d+))?", words):
        out += [f"{a}{n}" for n in range(int(x), int(y) + 1)] if b else [f"{a}{x}"]
    return out


class Work:
    def __init__(self, text):
        self.text = text
        self.cards, self.answered = {}, set()
        queue = text.split("\n### The queue\n", 1)[1].split("\n### ", 1)[0]
        for line in queue.splitlines():
            c = [x.strip() for x in line.split("|")[1:-1]]
            if len(c) != 4 or not re.match(r"[A-Z]\d", c[0]):
                continue
            if re.match(r"Q\d", c[0]):
                if c[3] not in ("", "none yet"):
                    self.answered.add(c[0])
                continue
            for card in expand(c[0]):
                if card in self.cards:
                    sys.exit(f"docs/gaps.md: card {card} is in the queue twice: repair that first")
                self.cards[card] = (c[1], c[2], c[3])
        self.steps = {}
        for m in re.finditer(r"^ *- \[(.)\] \*\*(([A-Z]\d+)\.[\w.]+)\*\*.*$", text, re.M):
            self.steps.setdefault(m[3], []).append((m[1], m[2], m[0].strip()))

    def done(self, name):
        if name[0] == "Q":
            return name in self.answered
        steps = self.steps.get(name)
        return self.cards.get(name, ("", "", ""))[2] == "done" or bool(steps) and all(s[0] == "x" for s in steps)

    def step(self, card):
        """The first step to do; '' when only waiting or blocked ones are left; None when all are done."""
        steps = self.steps.get(card, [])
        for mark, _, line in steps:
            needs = re.search(r"\*\*Needs ([^*]+?)\.?\*\*", line)
            if mark == " " and all(map(self.done, expand(needs[1]) if needs else [])):
                return line
        return None if all(s[0] == "x" for s in steps) else ""

    def next(self):
        for card, (_, needs, state) in self.cards.items():
            if state == "open" and all(map(self.done, expand(needs))):
                step = self.step(card)
                # A card of a row such as "E1 to E5" is done by its ticks; its row may stay open.
                if step or step is None and not (self.steps.get(card) and self.in_group(card)):
                    return card, step
        return None, None

    def in_group(self, card):
        return sum(v is self.cards[card] or v == self.cards[card] for v in self.cards.values()) > 1

    def about(self, card):
        m = re.search(rf"^### {card}\. .*?(?=^#{{2,4}} )", self.text, re.M | re.S) or re.search(
            rf"^\*\*{card}\. .*?(?=^#{{2,4}} |^\*\*[A-Z]\d+\. )", self.text, re.M | re.S)
        if not m:
            return "The step says it all."
        # C3's table has one line for each thing missing: the step says which, and `missing` shows it.
        return re.sub(r"^\|.*\n", "", m[0], flags=re.M).strip() if card == "C3" else m[0].strip()

    def missing(self, step):
        """For a step of C3: the files of its line in the table, the boxes it names, and what earlier parts wrote."""
        title = re.match(r"- \[.\] \*\*C3\.\w+\*\* \*\*(.+?)\*\*", step)
        row = title and re.search(rf"^\| {re.escape(title[1])} \|(.*?)\|(.*?)\|", self.text, re.M)
        if not row:
            return [], []
        files = re.findall(r"`([\w/-]+\.rs)`", row[1])
        notes = []
        for n in re.findall(r"\d+(?:\.\d+)?", row[2]):
            box = re.search(rf"^( *)- \[.\] (?:\*\*)?{re.escape(n)}[. ].*\n(?:\1 +.*\n|\n(?=\1 +))*", self.text, re.M)
            if box:
                notes.append(box[0].rstrip())
        for part in re.finditer(rf"^- \[x\] \*\*C3\.\w+\*\* \*\*{re.escape(title[1])}\*\*.*\n((?: +.*\n)+)", self.text, re.M):
            notes.append("Written by the part before yours:\n" + part[1].rstrip())
        return files, notes

    def cited(self, step):
        """The "How to ..." parts a step names."""
        out = []
        titles = re.findall(r'"((?:How to|A tool for) [^"]+)"', step)
        if re.search(r"`crates/[^`]+` lines .*→", step):
            titles.append("How to move one Rust file")
        for title in dict.fromkeys(titles):
            m = re.search(rf"^#{{3,4}} {re.escape(title)}\n.*?(?=^#{{2,4}} )", self.text, re.M | re.S)
            if m:
                out.append(m[0].strip())
        return out

    def section(self, title):
        return self.text.split(f"\n### {title}\n", 1)[1].split("\n### ", 1)[0].strip()


def to_read(step):
    """Commands that show just the lines a step names."""
    out = []
    for path, a, b in re.findall(r"`(crates/[\w./-]+)` lines (\d+)-(\d+)", step):
        out.append(f"sed -n '{a},{b}p' {path}")
    for name, path in re.findall(r"`(\w+)` in `(crates/[\w./-]+)`", step):
        out.append(f"grep -n -A40 'fn {name}\\b' {path}")
    return list(dict.fromkeys(out))


def check():
    w = Work("\n### The queue\n| A1 | a | nothing | done |\n| B1 | b | A1 | open |\n"
             "| E1 to E2 | e | nothing | open |\n| F1 | f | E1 to E2 | open |\n| Q1 | q | w | yes |\n| Q2 | q | w | none yet |\n"
             "\n### The small steps\n- [x] **B1.01** x\n- [ ] **B1.02** **Needs Q2.** y\n- [!] **B1.03** z\n"
             "- [x] **E1.01** x\n- [ ] **E2.01** **Needs Q1.** y\n- [ ] **F1.01** z\n")
    assert w.next() == ("E2", "- [ ] **E2.01** **Needs Q1.** y"), w.next()
    assert w.step("B1") == "" and w.step("E1") is None
    assert w.done("E1") and not w.done("E2") and not w.done("B1")
    assert expand("A1 to A3, B2") == ["A1", "A2", "A3", "B2"] and expand("nothing") == []
    w.text += ("| A b | `window/a.rs`, `b.rs` | 2.7 | open |\n- [x] **C3.01** **A b** (1)\n  a note\n"
               "- [ ] **2.7 Words.** one\n  two\n- [ ] **2.8** no\n")
    assert w.missing("- [ ] **C3.02** **A b** (2)") == (
        ["window/a.rs", "b.rs"], ["- [ ] **2.7 Words.** one\n  two", "Written by the part before yours:\n  a note"])
    print("gaps-next: ok")


def main(args):
    if args == ["--check"]:
        return check()
    with open("docs/gaps.md", encoding="utf-8") as f:
        w = Work(f.read())
    if args:
        card = args[0]
        if card not in w.cards:
            sys.exit(f"no card {card} in the queue")
        step = w.step(card)
    else:
        card, step = w.next()
    if card is None:
        print("LOOP: EMPTY")
        return
    print(f"CARD {card}: {w.cards[card][0]}\n")
    if step is None:
        print(f"Every step of {card} is done. Check its \"Done when\" below. True? Write `done` as the state of its row in")
        print("\"The queue\" in docs/gaps.md, commit, push, and run this script again.\n")
    elif not step:
        print("No step of this card can be done now: each is blocked or waits.\n")
    else:
        print(f"YOUR STEP (do only this one):\n{step}\n")
        files, notes = w.missing(step)
        read = to_read(step) + [f"cat {GPUI}{f}" for f in files if os.path.exists(GPUI + f)]
        if read:
            print("READ FIRST (the Rust to copy from, and its tests):\n" + "\n".join("  " + r for r in read) + "\n")
        if notes:
            print("MORE ABOUT IT (older text: where it says BRIDGE, cargo or Rust, write Blood instead):\n" + "\n".join(notes) + "\n")
    print(f"WHY (the card; its numbered list is the plan, your step above is the work):\n{w.about(card)}\n")
    for part in w.cited(step or ""):
        print(part + "\n")
    print(f"HOW:\n{w.section('One step, from start to end')}")


if __name__ == "__main__":
    main(sys.argv[1:])
