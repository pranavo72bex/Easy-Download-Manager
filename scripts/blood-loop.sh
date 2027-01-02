#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Works through docs/gaps.md: a fresh agent each round, then the checks, until no card is left.
#   scripts/blood-loop.sh [claude options, such as --model sonnet]
#   scripts/blood-loop.sh --check     only the checks
# End it with Ctrl-C. The log is .git/blood-loop.log.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
export PATH="$HOME/.blood/bin:$PATH"
BRANCH=Blood-migration-check

# Prints what is wrong; nothing when all is good. One blood command at a time.
checks() {
  local p line
  for p in core net engine ui cli; do
    [ -d "blood/edm-$p" ] || continue
    line=$(cd "blood/edm-$p" && blood check 2>&1 | tail -n 1)
    [ "$line" = "ok: check" ] || echo "edm-$p: blood check: $line"
    line=$(cd "blood/edm-$p" && blood test -k "edm.$p" 2>&1 | tail -n 1)
    case "$line" in
      *"failed=0 "*"refused=0"*) ;;
      *"picked=0 "*"failed=0 "*) [ "$p" = cli ] || echo "edm-$p: no tests ran: $line" ;;
      *) echo "edm-$p: blood test: $line" ;;
    esac
  done
  (cd blood && blood map . --deps) | grep 'cycle: edm'
  bash scripts/check-blood.sh 2>&1 | grep FAIL
  python3 -I scripts/gaps-check.py >/dev/null 2>&1 || echo "scripts/gaps-check.py fails"
}

say() { echo "$(date '+%F %T') $*" | tee -a .git/blood-loop.log; }

# In a function, so bash has read it all before an agent's git commands can change this file.
main() {
  if [ "${1:-}" = --check ]; then
    red=$(checks); [ -z "$red" ] && echo "all good" && exit 0
    echo "$red"; exit 1
  fi

  claude=${CLAUDE_BIN:-$(command -v claude)}
  # The editor's extension brings its own copy, outside PATH.
  [ -n "$claude" ] || claude=$(ls -t "$HOME"/.{rscode,vscode}/extensions/anthropic.claude-code-*/resources/native-binary/claude 2>/dev/null | head -n 1)
  [ -x "$claude" ] || { echo "Claude Code not found; set CLAUDE_BIN"; exit 1; }
  [ "$(git branch --show-current)" = "$BRANCH" ] || { echo "switch to $BRANCH first"; exit 1; }
  [ -z "$(git status --porcelain)" ] || { echo "commit or stash your own changes first: the loop would"; exit 1; }
  task=$(sed -n '/^### Paste this to start any model/,/^## /p' docs/gaps.md | sed -n '/^```text/,/^```$/p' | sed '1d;$d')
  [ -n "$task" ] || { echo "no prompt in docs/gaps.md"; exit 1; }
  mkdir .git/blood-loop.lock 2>/dev/null || { echo "already running; if not: rmdir .git/blood-loop.lock"; exit 1; }
  out=$(mktemp)
  trap 'rm -f "$out"; rmdir .git/blood-loop.lock' EXIT
  trap 'exit 130' INT TERM
  caffeinate -i -w $$ 2>/dev/null &

  idle=0
  red=$(checks)
  while :; do
    before=$(git rev-parse HEAD)
    prompt=$task
    [ -z "$red" ] || prompt="$task

The checks are red now. Repair this first, without weakening a test, then go on:
$red"
    say "round starts at $(git rev-parse --short HEAD), checks: ${red:-good}"
    timeout --foreground 3h "$claude" -p "$prompt" --permission-mode auto "$@" </dev/null >"$out" 2>&1
    rc=$?
    tee -a .git/blood-loop.log <"$out"
    red=$(checks)
    say "round ended with $rc, $(git rev-list --count "$before..HEAD") new commits"

    if [ "$(tail -n 1 "$out")" = "LOOP: EMPTY" ] && [ -z "$red" ]; then say "no card is left"; exit 0; fi
    if [ "$before" != "$(git rev-parse HEAD)" ]; then idle=0; continue; fi
    # A usage limit or no network: costs nothing, so wait for as long as it takes.
    if [ "$rc" -ne 0 ]; then say "waiting 10 minutes"; sleep "${LOOP_WAIT:-600}"; continue; fi
    idle=$((idle + 1))
    if [ "$idle" -ge 5 ]; then say "5 rounds without a commit: a person must look"; exit 1; fi
  done
}
main "$@"
