#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Per-bot success rate scorecard (recommendation #7).
# Records per-model pass/refuse/regression rates from .bot/check.log outputs,
# so models with low scores get used less or more restrictive prompts.
#
# Usage: scripts/ai-scorecard.py record PROVIDER RESULT [TASK]
#   PROVIDER: kilo (or other provider name)
#   RESULT: pass, forbidden, removes-a-test, breaks-a-rule, second-opinion,
#           breaks-behavior, breaks-canary, breaks-lesson, no-test-added, fail
#   TASK: ci, bug, feature, improve, revise (optional)
#
# Writes docs/ai-harness/bot-scorecard.md with per-model stats.

import json
import os
import sys
from datetime import datetime, timezone


SCORECARD = "docs/ai-harness/bot-scorecard.md"


def load_scorecard():
    if not os.path.exists(SCORECARD):
        return {}
    # Simple markdown table parser: | model | passes | refuses | total | last |
    data = {}
    try:
        with open(SCORECARD, encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if not line.startswith("|") or "model" in line.lower() or "---" in line:
                    continue
                cells = [c.strip() for c in line.strip("|").split("|")]
                if len(cells) >= 5:
                    model = cells[0]
                    try:
                        passes = int(cells[1])
                        refuses = int(cells[2])
                        total = int(cells[3])
                    except ValueError:
                        continue
                    data[model] = {"passes": passes, "refuses": refuses, "total": total, "last": cells[4] if len(cells) > 4 else ""}
    except OSError:
        pass
    return data


def save_scorecard(data):
    os.makedirs(os.path.dirname(SCORECARD), exist_ok=True)
    lines = [
        "# AI Bot Scorecard",
        "",
        "Per-model pass/refuse rates from `.bot/check.log` outputs. Models with low",
        "pass rates get used less or receive more restrictive prompts.",
        "",
        "| model | passes | refuses | total | pass rate | last result | last run |",
        "|-------|--------|---------|-------|-----------|-------------|----------|",
    ]
    for model, stats in sorted(data.items(), key=lambda x: -x[1]["total"]):
        rate = f"{stats['passes'] / stats['total'] * 100:.0f}%" if stats["total"] > 0 else "n/a"
        lines.append(
            f"| {model} | {stats['passes']} | {stats['refuses']} | {stats['total']} | {rate} | {stats.get('last','')} | {stats.get('last_run','')} |"
        )
    lines.append("")
    with open(SCORECARD, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))


def record(provider, result, task=None):
    data = load_scorecard()
    now = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    if provider not in data:
        data[provider] = {"passes": 0, "refuses": 0, "total": 0, "last": "", "last_run": ""}
    stats = data[provider]
    stats["total"] += 1
    stats["last"] = result
    stats["last_run"] = now
    if result == "pass":
        stats["passes"] += 1
    else:
        stats["refuses"] += 1
    save_scorecard(data)
    print(f"scorecard: {provider} {result} (total={stats['total']}, pass={stats['passes']}, refuse={stats['refuses']})")


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        sys.exit(1)
    record(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)


if __name__ == "__main__":
    main()