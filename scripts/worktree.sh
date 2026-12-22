#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Create an isolated worktree for one branch:
#   ./scripts/worktree.sh <branch-name>
#
# Remove it and any leftover target/ folder inside it:
#   ./scripts/worktree.sh clean <branch-name>
set -euo pipefail

# Reject a branch name that could escape ../wt-<branch>.
safe_branch() {
  case "$1" in
    ""|-*|/*|*..*|*[[:space:]]*)
      echo "refusing unsafe branch name: $1" >&2
      exit 1
      ;;
  esac
}

# Refuse a worktree path that does not resolve strictly inside $BASE/wt-*.
safe_dest() {
  local base wt
  base="$(cd .. && pwd -P)"
  wt="$base/${1#../}"
  case "$wt" in
    "$base"/wt-*) ;;
    *)
      echo "refusing unsafe path: $wt" >&2
      exit 1
      ;;
  esac
}

if [ "${1:-}" = "clean" ]; then
  if [ $# -ne 2 ] || [ -z "$2" ]; then
    echo "usage: ./scripts/worktree.sh clean <branch-name>" >&2
    exit 2
  fi
  branch="$2"
  safe_branch "$branch"
  dest="../wt-$branch"
  safe_dest "$dest"
  if [ -d "$dest/target" ]; then
    rm -rf "$dest/target"
  fi
  if [ -d "$dest" ]; then
    git worktree remove "$dest"
  else
    echo "Worktree not found: $dest" >&2
    exit 1
  fi
  echo "Worktree removed: $dest (branch: $branch)"
  exit 0
fi

if [ $# -ne 1 ] || [ -z "$1" ]; then
  echo "usage: ./scripts/worktree.sh <branch-name>" >&2
  echo "       ./scripts/worktree.sh clean <branch-name>" >&2
  exit 2
fi

branch="$1"
safe_branch "$branch"
dest="../wt-$branch"
safe_dest "$dest"

if [ -e "$dest" ]; then
  echo "worktree path already exists: $dest" >&2
  exit 1
fi

git worktree add "$dest" -b "$branch"
echo "Worktree ready: $dest (branch: $branch)"
echo "Use the shared target cache before building:"
echo "  export CARGO_TARGET_DIR=\"${CARGO_TARGET_DIR:-$HOME/.cache/cargo-target}\""
