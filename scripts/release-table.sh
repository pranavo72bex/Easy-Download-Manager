#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# The release page's download table, from the files in a folder.
# Usage: release-table.sh <folder> <tag> <owner/repo>  (markdown on stdout)
set -eu
dir=$1 tag=$2 repo=$3
base="https://github.com/$repo/releases/download/$tag"

row() { # platform, kind, machine, file
  [ -f "$dir/$4" ] && printf '| %s | %s | %s | [⬇ %s](%s/%s) |\n' "$1" "$2" "$3" "$4" "$base" "$4"
  return 0
}

printf '## ⬇ Download EDM %s\n\n' "${tag#*-v}"
ls "$dir"/*.apk >/dev/null 2>&1 || printf 'Not sure which one? Windows: **Installer · x64**. Mac: the **.dmg** for your chip (Apple menu › About This Mac). Linux: **AppImage** runs anywhere.\n\n'
printf '| Platform | Package | Your computer | Download |\n|---|---|---|---|\n'
for path in "$dir"/*; do
  f=${path##*/}
  case $f in
    *_x64-setup.exe)      row '🪟 Windows' 'Installer' 'Most PCs (x64)' "$f" ;;
    *_arm64-setup.exe)    row '🪟 Windows' 'Installer' 'ARM (Snapdragon)' "$f" ;;
    *_x64-portable.zip)   row '🪟 Windows' 'Portable, no install' 'Most PCs (x64)' "$f" ;;
    *_arm64-portable.zip) row '🪟 Windows' 'Portable, no install' 'ARM (Snapdragon)' "$f" ;;
    *_aarch64.dmg)        row '🍎 macOS' 'Disk image' 'Apple silicon (M1 and later)' "$f" ;;
    *_x64.dmg)            row '🍎 macOS' 'Disk image' 'Intel Mac' "$f" ;;
    *_x86_64.AppImage)    row '🐧 Linux' 'AppImage, any distro' 'x86-64' "$f" ;;
    *_aarch64.AppImage)   row '🐧 Linux' 'AppImage, any distro' 'ARM64' "$f" ;;
    *_amd64.deb)          row '🐧 Linux' 'Debian, Ubuntu (.deb)' 'x86-64' "$f" ;;
    *_arm64.deb)          row '🐧 Linux' 'Debian, Ubuntu (.deb)' 'ARM64' "$f" ;;
    *.x86_64.rpm)         row '🐧 Linux' 'Fedora, openSUSE (.rpm)' 'x86-64' "$f" ;;
    *.aarch64.rpm)        row '🐧 Linux' 'Fedora, openSUSE (.rpm)' 'ARM64' "$f" ;;
    *.pkg.tar.zst)        row '🐧 Linux' 'Arch (pacman)' 'x86-64' "$f" ;;
    *.apk)                row '🤖 Android' 'APK (Android 10+)' 'Any phone' "$f" ;;
  esac
done | sort
# shellcheck disable=SC2016
[ -f "$dir/SHA256SUMS" ] && printf '\nCheck a download: `sha256sum -c SHA256SUMS` · [Code signing policy](https://github.com/%s#code-signing-policy)\n' "$repo"
exit 0
