#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Blood verify: runs the Blood simulations for edm.net, edm.engine and edm-core models.
# It builds no release program; the chosen release flags (D6) are `--release --opt z`.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
BLOOD_DIR="$SCRIPT_DIR/blood"
export PATH="$HOME/.blood/bin:$PATH"
EXIT_CODE=0

echo "=== Blood Verify ==="

# Run edm.net tests
echo ""
echo "--- edm.net ---"
output=$(cd "$BLOOD_DIR/edm-net" && blood test 2>&1 || true)
echo "$output" | tail -n 1
if ! echo "$output" | grep -q "failed=0" || ! echo "$output" | grep -q "refused=0"; then
    echo "FAIL: edm.net tests did not pass"
    EXIT_CODE=1
fi

# Run edm.engine tests
echo ""
echo "--- edm.engine ---"
output=$(cd "$BLOOD_DIR/edm-engine" && blood test 2>&1 || true)
echo "$output" | tail -n 1
if ! echo "$output" | grep -q "failed=0" || ! echo "$output" | grep -q "refused=0"; then
    echo "FAIL: edm.engine tests did not pass"
    EXIT_CODE=1
fi

# Run edm-core model tests
echo ""
echo "--- edm.core model tests ---"
cd "$BLOOD_DIR/edm-core"
# Get model test namespaces from inside the files, not from paths
model_namespaces=$(find . -name "*_model_tests.blood" -exec grep "^namespace" {} \; | sed 's|.*namespace ||' | sed 's| ||' | sort -u)
for ns in $model_namespaces; do
    output=$(blood test -k "$ns" 2>&1 || true)
    echo "$output" | tail -n 1
    if ! echo "$output" | grep -q "failed=0" || ! echo "$output" | grep -q "refused=0"; then
        echo "FAIL: edm.core model test $ns did not pass"
        EXIT_CODE=1
    fi
done

echo ""
if [ $EXIT_CODE -eq 0 ]; then
    echo "=== All Blood simulations passed ==="
else
    echo "=== Some Blood simulations failed ==="
fi

exit $EXIT_CODE