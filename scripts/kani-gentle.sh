#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Runs the Kani proofs of edm-core and edm-connector gently, so a laptop stays usable:
#   bash scripts/kani-gentle.sh                  every proof (CI, `verify.sh --kani`)
#   bash scripts/kani-gentle.sh verify_backoff   one
#
# One at a time, at a lower CPU priority, with a timeout each. No list of
# proofs is kept: a new `#[kani::proof]` is run without being named anywhere.
# What is proved and what is not: docs/context/kani.md.
set -euo pipefail

if ! command -v cargo-kani >/dev/null 2>&1; then
  echo "cargo kani is not installed; install it first" >&2
  exit 2
fi

args=(-p edm-core -p edm-connector -Z function-contracts -Z stubbing -Z unstable-options
  --harness-timeout 300s --default-unwind 3 --output-format terse -j 1)
if [ $# -gt 0 ]; then
  args+=(--harness "$1")
  shift
fi

log=$(mktemp)
trap 'rm -f "$log"' EXIT
nice -n 10 cargo kani "${args[@]}" "$@" 2>&1 | tee "$log"

# Kani passes a proof whose `cover!` was never reached; one that proves nothing must fail.
if ! awk '/cover properties satisfied/ { if ($2 != $4) bad = 1 } END { exit bad }' "$log"; then
  echo "a cover! was not reached: that proof is vacuous" >&2
  exit 1
fi
