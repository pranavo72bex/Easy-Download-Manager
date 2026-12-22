#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# release-table.sh links every file a person can take, and says what is new, for each kind of
# release. The changelog's newest versions are the ones asked for.
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
heading=$(sed -n '/^## App /{p;q;}' CHANGELOG.md)
app=$(echo "$heading" | sed 's/^## App \([0-9.]*\).*/\1/')
phone=$(echo "$heading" | sed -n 's/.*Android app \([0-9.]*\).*/\1/p')
extension=$(echo "$heading" | sed -n 's/.*extension \([0-9.]*\).*/\1/p')

check() { # the tag, then every file its page must link
  tag=$1; shift
  rm -rf "$work/files"; mkdir "$work/files"
  for f in "$@"; do : > "$work/files/$f"; done
  sh scripts/release-table.sh "$work/files" "$tag" o/r > "$work/page"
  for f in "$@"; do
    grep -qF "/download/$tag/$f)" "$work/page" || { echo "$tag: no link to $f" >&2; exit 1; }
  done
  grep -q '^## What.*new$' "$work/page" || { echo "$tag: CHANGELOG.md has no \"### New …\" list for it" >&2; exit 1; }
  echo "ok $tag"
}

check "desktop-v$app" "edm_${app}_x64-setup.exe" "edm_${app}_arm64-setup.exe" \
  "edm_${app}_x64-portable.zip" "edm_${app}_arm64-portable.zip" "edm_${app}_aarch64.dmg" \
  "edm_${app}_x64.dmg" "edm_${app}_amd64.deb" "edm_${app}_arm64.deb" "edm-$app-1.x86_64.rpm" \
  "edm-$app-1.aarch64.rpm" "edm_${app}_x86_64.AppImage" "edm_${app}_aarch64.AppImage" \
  "edm-$app-1-x86_64.pkg.tar.zst" "edm-chrome-1.0.0.zip"
[ -z "$phone" ] || check "android-v$phone" "edm-$phone-arm64-v8a.apk" "edm-$phone-universal.apk" \
  "edm-$phone-armeabi-v7a.apk" "edm-$phone-x86_64.apk"
[ -z "$extension" ] || check "v$extension" "edm-chrome-$extension.zip" "edm-firefox-$extension.xpi"
