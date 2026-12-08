#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Tiered fast-fail verification for AI agents: small models burn context on
# full ASCII diagnostics and slow workspace-wide builds, so checks run in
# strict speed order, each piping diagnostics through tail -n 35 so a weak
# model gets compact file:line:col lines in under 3 seconds and self-corrects
# before touching another file. Exits nonzero on the first failing tier.
#
# Usage: scripts/ai-verify.sh [crate]

set -eu

PATH="$HOME/.cargo/bin:$PATH"
CARGO_INCREMENTAL=0
export PATH CARGO_INCREMENTAL

CRATE="${1:-}"

tier() {
    echo "==> $1"
    shift
    if ! "$@" 2>&1 | tail -n 35; then
        echo "TIER FAILED: $1"
        exit 1
    fi
}

# Tier 1: formatting — fastest, catches the most common slip first.
tier fmt cargo fmt --all -- --check

# Tier 2: check — compile errors only, no codegen, short message format.
if [ -n "$CRATE" ]; then
    tier check "cargo check -p $CRATE --message-format=short"
else
    tier check "cargo check --workspace --message-format=short"
fi

# Tier 3: clippy — lints as hard errors.
if [ -n "$CRATE" ]; then
    tier clippy "cargo clippy -p $CRATE --all-targets --locked -- -D warnings"
else
    tier clippy "cargo clippy --workspace --all-targets --locked -- -D warnings"
fi

# Tier 4: targeted tests — only the crate's own tests, fast and bounded.
if [ -n "$CRATE" ]; then
    tier test "cargo nextest run -p $CRATE"
else
    tier test "cargo nextest run --workspace"
fi

echo "verify-ai: all tiers passed"
