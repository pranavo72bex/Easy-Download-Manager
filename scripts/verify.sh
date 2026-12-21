#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# 3-tier verification gate:
#   ./scripts/verify.sh          Tier 1 (fast Rust checks)
#   ./scripts/verify.sh --kani   Tier 1 + Tier 2 (Kani proofs)
#   ./scripts/verify.sh --qa     Tier 1 + Tier 2 + Tier 3 (Human-QA + reminder)
#   ./scripts/verify.sh --all    Same as --qa
set -euo pipefail

cd "$(dirname "$0")/.."

# One target cache shared by the checkout and all worktrees.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/cargo-target}"

mode="tier1"
case "${1:-}" in
  "")       mode="tier1" ;;
  --kani)   mode="kani" ;;
  --qa|--all) mode="qa" ;;
  *)
    echo "usage: ./scripts/verify.sh [--kani|--qa|--all]" >&2
    exit 2
    ;;
esac

run_tier1() {
  echo "== Tier 1: Fast Rust checks =="
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --locked --message-format=short -- -D warnings
  cargo test --workspace

  (
    cd crates/edm-catcher
    cargo fmt --check
    cargo clippy --all-targets --locked --message-format=short -- -D warnings
    cargo test
  )
}

run_tier2() {
  echo "== Tier 2: Kani formal proofs =="
  if ! command -v cargo-kani >/dev/null 2>&1; then
    echo "cargo-kani is not installed. Install Kani 0.68.0, then run: cargo kani setup" >&2
    exit 1
  fi
  # Kani gets its own target directory so it never invalidates the shared build cache.
  local kani_target="${CARGO_TARGET_DIR_KANI:-$HOME/.cache/cargo-target-kani}"
  if [ -f scripts/kani-gentle.sh ]; then
    for harness in verify_slices_for verify_plan verify_pieces verify_segment_span verify_backoff verify_segment_cursor verify_segment_finished verify_quick_nap verify_meter_spent; do
      echo "-- $harness"
      CARGO_TARGET_DIR="$kani_target" sh scripts/kani-gentle.sh "$harness" --output-format terse
    done
  else
    CARGO_TARGET_DIR="$kani_target" cargo kani --output-format terse
  fi
}

run_tier3() {
  echo "== Tier 3: Human-QA =="
  if [ -f scripts/human-qa.py ]; then
    export EDM_BINARY="${EDM_BINARY:-$CARGO_TARGET_DIR/debug/edm-gpui}"
    python3 scripts/human-qa.py
  else
    echo "No scripts/human-qa.py found; run the manual QA steps."
  fi
  echo
  echo "Reminder: complete the sign-off in docs/context/human-qa.md before opening the PR."
}

run_tier1
case "$mode" in
  tier1) ;;
  kani)
    run_tier2
    ;;
  qa)
    run_tier2
    run_tier3
    ;;
esac
