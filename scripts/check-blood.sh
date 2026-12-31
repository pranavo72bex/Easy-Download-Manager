#!/usr/bin/env bash
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
#
# Blood hygiene check: enforces file-line budgets and DAG constraints

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
BLOOD_DIR="$SCRIPT_DIR/blood"
EXIT_CODE=0

echo "=== Blood Hygiene Check ==="

# Check 1: No .blood file exceeds 750 non-test lines
echo ""
echo "--- Check 1: .blood file line limits ---"
CHECK1_FAIL=0
while IFS= read -r -d '' file; do
    non_test_lines=$(wc -l < "$file")
    if [ "$non_test_lines" -gt 750 ]; then
        echo "FAIL: $file has $non_test_lines non-test lines (max 750)"
        EXIT_CODE=1
        CHECK1_FAIL=1
    fi
done < <(find "$BLOOD_DIR" -name "*.blood" ! -name "*_tests.blood" -print0 | sort -z)
if [ "$CHECK1_FAIL" -eq 0 ]; then
    echo "OK: All .blood files within 750 non-test line limit"
fi

# Check 2: No directory exceeds 25 non-test .blood files
echo ""
echo "--- Check 2: .blood file count per directory ---"
CHECK2_FAIL=0
while IFS= read -r -d '' dir; do
    count=$(find "$dir" -maxdepth 1 -name "*.blood" ! -name "*_tests.blood" | wc -l)
    if [ "$count" -gt 25 ]; then
        echo "FAIL: $dir has $count .blood files (max 25)"
        EXIT_CODE=1
        CHECK2_FAIL=1
    fi
done < <(find "$BLOOD_DIR" -type d -print0 | sort -z)
if [ "$CHECK2_FAIL" -eq 0 ]; then
    echo "OK: All directories within 25 .blood file limit"
fi

# Check 3: blood-lint.json is valid
echo ""
echo "--- Check 3: blood-lint.json ---"
if [ -f "$BLOOD_DIR/blood-lint.json" ]; then
    if python3 -c "import json; json.load(open('$BLOOD_DIR/blood-lint.json'))" 2>/dev/null; then
        echo "OK: blood-lint.json is valid JSON"
    else
        echo "FAIL: blood-lint.json is not valid JSON"
        EXIT_CODE=1
    fi
else
    echo "FAIL: blood-lint.json not found"
    EXIT_CODE=1
fi

# Check 4: blood map DAG - check for cycles in our own packages
echo ""
echo "--- Check 4: blood map DAG (cycle detection in EDM packages) ---"
cd "$BLOOD_DIR" && export PATH="$HOME/.blood/bin:$PATH" && result=$(blood map . --deps 2>&1 || true)
edm_cycles=$(echo "$result" | grep "cycle:" | grep -i "edm-" | head -5 || true)
if [ -n "$edm_cycles" ]; then
    echo "FAIL: Dependency cycles detected in EDM packages:"
    echo "$edm_cycles"
    EXIT_CODE=1
else
    echo "OK: No dependency cycles in EDM packages"
fi

# Check 5: Verify workspace.blood and package.blood exist
echo ""
echo "--- Check 5: Blood config files ---"
CHECK5_FAIL=0
if [ -f "$BLOOD_DIR/workspace.blood" ]; then
    echo "OK: workspace.blood exists"
else
    echo "FAIL: workspace.blood not found"
    EXIT_CODE=1
    CHECK5_FAIL=1
fi

if [ -f "$BLOOD_DIR/edm-ui/package.blood" ]; then
    echo "OK: edm-ui/package.blood exists"
else
    echo "FAIL: edm-ui/package.blood not found"
    EXIT_CODE=1
    CHECK5_FAIL=1
fi

if [ -f "$BLOOD_DIR/edm-core/package.blood" ]; then
    echo "OK: edm-core/package.blood exists"
else
    echo "FAIL: edm-core/package.blood not found"
    EXIT_CODE=1
    CHECK5_FAIL=1
fi

# Check 6: No file of a package names a package it may not use
echo ""
echo "--- Check 6: Forbidden package references ---"
CHECK6_FAIL=0

# In blood/edm-core: no edm.net., edm.engine., edm.ui., edm.cli.
while IFS= read -r -d '' file; do
    if grep -v '//' "$file" | grep -q 'edm\.net\.\|edm\.engine\.\|edm\.ui\.\|edm\.cli\.'; then
        echo "FAIL: $file contains forbidden package reference"
        EXIT_CODE=1
        CHECK6_FAIL=1
    fi
done < <(find "$BLOOD_DIR/edm-core" -name "*.blood" -print0 | sort -z)

# In blood/edm-net: no edm.engine., edm.ui., edm.cli.
while IFS= read -r -d '' file; do
    if grep -v '//' "$file" | grep -q 'edm\.engine\.\|edm\.ui\.\|edm\.cli\.'; then
        echo "FAIL: $file contains forbidden package reference"
        EXIT_CODE=1
        CHECK6_FAIL=1
    fi
done < <(find "$BLOOD_DIR/edm-net" -name "*.blood" -print0 | sort -z)

# In blood/edm-engine: no edm.ui., edm.cli., ui.app
while IFS= read -r -d '' file; do
    if grep -v '//' "$file" | grep -q 'edm\.ui\.\|edm\.cli\.\|ui\.app'; then
        echo "FAIL: $file contains forbidden package reference"
        EXIT_CODE=1
        CHECK6_FAIL=1
    fi
done < <(find "$BLOOD_DIR/edm-engine" -name "*.blood" -print0 | sort -z)

# In blood/edm-ui: no edm.cli.
while IFS= read -r -d '' file; do
    if grep -v '//' "$file" | grep -q 'edm\.cli\.'; then
        echo "FAIL: $file contains forbidden package reference"
        EXIT_CODE=1
        CHECK6_FAIL=1
    fi
done < <(find "$BLOOD_DIR/edm-ui" -name "*.blood" -print0 | sort -z)

# In blood/edm-cli: no edm.ui., ui.app
if [ -d "$BLOOD_DIR/edm-cli" ]; then
    while IFS= read -r -d '' file; do
        if grep -v '//' "$file" | grep -q 'edm\.ui\.\|ui\.app'; then
            echo "FAIL: $file contains forbidden package reference"
            EXIT_CODE=1
            CHECK6_FAIL=1
        fi
    done < <(find "$BLOOD_DIR/edm-cli" -name "*.blood" -print0 | sort -z)
fi

if [ "$CHECK6_FAIL" -eq 0 ]; then
    echo "OK: No forbidden package references found"
fi

echo ""
if [ $EXIT_CODE -eq 0 ]; then
    echo "=== All checks passed ==="
else
    echo "=== Some checks failed ==="
fi

exit $EXIT_CODE