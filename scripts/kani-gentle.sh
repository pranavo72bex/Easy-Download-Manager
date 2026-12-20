#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Run ONE Kani harness gently so a laptop stays usable:
#   sh scripts/kani-gentle.sh verify_plan
#   sh scripts/kani-gentle.sh verify_pieces
#
# Safeguards: one harness at a time (sequential, no parallel solver threads),
# a lower CPU priority (`nice`), a bounded unwind, and a per-harness timeout.
# Run time and peak memory are printed afterwards. Never runs the whole
# workspace by default.
set -euo pipefail

if [ $# -lt 1 ]; then
  echo "usage: sh scripts/kani-gentle.sh <harness> [more cargo kani args]" >&2
  exit 2
fi

if ! command -v cargo-kani >/dev/null 2>&1; then
  echo "cargo kani is not installed; install it first" >&2
  exit 2
fi

harness="$1"
shift

# `-j 1` is implicit without --jobs, but state it so a KANI_FLAGS cannot make it parallel.
exec nice -n 10 /usr/bin/time -l cargo kani -p edm-core \
  -Z function-contracts \
  -Z unstable-options \
  --harness "$harness" \
  --harness-timeout 120s \
  --unwind 3 \
  -j 1 \
  "$@"
