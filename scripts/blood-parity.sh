#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# Builds the Blood core's C library and checks its answers against edm-core's (macOS, Linux).
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.blood/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/cargo-target}"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
(cd blood/edm-core && blood build edm.core.abi --emit cdylib --emit-header "$out/edm_abi.h" -o "$out/libedm_core")
EDM_BLOOD_ABI="$out/libedm_core" cargo test --quiet -p edm-core --lib blood_answers_as_rust_does -- --ignored
