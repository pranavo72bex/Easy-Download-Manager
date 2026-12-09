#!/bin/bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Second-opinion review: before a change is published, a second free model reads
# the diff against BUGLOG.md and docs/ai-notes.md and answers whether it removes
# or weakens any previously fixed behavior. If yes, the change is refused.
#
# This catches regressions the first model (and Priority 1's memory injection)
# missed. Called from ai_check() after every check passes, before the change is
# marked pass — so the model gets a second try if the second opinion refuses it.
#
# Uses scripts/ai-ask.py (single Q&A to a free model) with --not KILO_MODEL so
# the second opinion comes from a different model than the first (like
# ai-merge.sh's two reviews). Kilo's routers are never used as second opinion.

# ai_second_opinion: echoes "pass" or a refusal reason.
# Requires: AI_KILO_CONFIG (from ai_setup), KILO_MODEL, KILO_API_KEY (optional).
ai_second_opinion() {
    local diff buglog notes prompt answer
    diff=$(git diff --stat HEAD -- 'crates/*/src/*.rs' 'crates/*/tests/*.rs' 2>/dev/null || true)
    if [ -z "$diff" ]; then
        echo pass
        return
    fi
    buglog=$(head -c 8000 BUGLOG.md 2>/dev/null || echo "(not found)")
    notes=$(head -c 8000 docs/ai-notes.md 2>/dev/null || echo "(not found)")
    prompt=$(cat <<EOF
You are a second reviewer for EDM (a Rust download manager). A first model made a change
and it passed all checks (fmt, clippy, tests, rules). Your only job: decide whether this
change removes or weakens any behavior that an earlier run already fixed.

Read the diff below, then BUGLOG.md (past bugs, root causes, fixes, regression tests)
and docs/ai-notes.md (lessons earlier runs learned). Answer YES or NO only:

- YES: the change removes, weakens, or undoes a fix from BUGLOG or a lesson from
  docs/ai-notes.md (e.g. removes a #[test] that guards a past bug, changes code a
  regression test covers, drops a guard against a known failure mode).
- NO: the change does not touch any previously fixed behavior.

Diff (stat only):
$diff

BUGLOG.md (first 8000 chars):
$buglog

docs/ai-notes.md (first 8000 chars):
$notes

Answer with exactly one word: YES or NO.
EOF
)
    # Ask a different model than the first (--not KILO_MODEL skips the first model;
    # routers are never a second opinion).
    answer=$(python3 -I scripts/ai-ask.py ask --not "$KILO_MODEL" <<<"$prompt" 2>/dev/null) || {
        echo "Second opinion: no free model answered to review the change — refusing without a second opinion." >>.bot/check.log
        echo second-opinion
        return
    }
    answer=$(printf '%s' "$answer" | tr -d '\r\n ' | tr '[:lower:]' '[:upper:]')
    case "$answer" in
        YES)
            echo "The second model says this change weakens a previously fixed behavior." >>.bot/check.log
            echo second-opinion
            return
            ;;
        *)
            echo pass
            return
            ;;
    esac
}