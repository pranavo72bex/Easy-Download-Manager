#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# A release's page, from the files in a folder: which file to take, how to open it, and what is
# new (CHANGELOG.md's "### New …" list for that version). The files say which release it is: the
# computer app's, the Android app's or the extension's.
# Usage: release-table.sh <folder> <tag> <owner/repo>  (markdown on stdout)
# GitHub shows a line break inside a paragraph as one, so each paragraph is one line here.
# The backquotes are markdown's, the curly quotes are the page's, and $1 is a pattern.
# shellcheck disable=SC2016,SC1112,SC2086
set -eu
dir=$1 tag=$2 repo=$3
version=${tag##*v}
home="https://github.com/$repo"
base="$home/releases/download/$tag"
changelog="$(dirname "$0")/../CHANGELOG.md"
edge=https://microsoftedge.microsoft.com/addons/detail/ooafpfjpliofcdlnbdkjhonaoebcpnej
firefox=https://addons.mozilla.org/en-US/firefox/addon/dm-download-manager/

row() { # what the reader has, the link's words, the file's pattern
  for path in "$dir"/$3; do
    [ -f "$path" ] && printf '| %s | [**%s**](%s/%s) |\n' "$1" "$2" "$base" "${path##*/}"
  done
  return 0
}
table() { printf '| %s | Download |\n|---|---|\n' "$1"; }
fold() { printf '\n<details>\n<summary><strong>%s</strong></summary>\n\n' "$1"; }
unfold() { printf '\n</details>\n'; }

news() { # the changelog's name for this app, its list's title
  list=$(awk -v name="$1 $version" -v title="### $2" '
    /^## / { in_release = index($0 ",", name ",") > 0; next }
    /^### / { in_list = in_release && $0 == title; next }
    in_list && NF' "$changelog")
  [ -z "$list" ] || printf '\n## What’s new\n\n%s\n' "$list"
  printf '\n[Every change](%s/blob/%s/CHANGELOG.md)\n' "$home" "$tag"
}

chrome_steps() {
  printf '1. Make a new folder that can stay, such as `Documents/edm-extension`, and unzip the file into it.\n'
  printf '2. Open `chrome://extensions` in the browser and turn on **Developer mode**.\n'
  printf '3. Click **Load unpacked** and choose that folder. Keep the folder: the browser loads EDM from it.\n'
}

has() { ls "$dir"/$1 >/dev/null 2>&1; }

if has '*.apk'; then
  printf '## Download EDM %s for Android\n\n' "$version"
  if has '*-unsigned.apk'; then
    printf '> [!WARNING]\n> These files are not signed with EDM’s key. Android will not install them.\n\n'
  fi
  printf 'For Android 10 and newer. **Not sure? Take the first one.**\n\n'
  table 'Your phone'
  row 'Almost every phone' 'Download for Android' '*-arm64-v8a*.apk'
  row 'The first one does not install' 'Works on every phone (larger)' '*-universal*.apk'
  row 'Old phone, 32-bit' '32-bit' '*-armeabi-v7a*.apk'
  row 'Chromebook or emulator' 'x86-64' '*-x86_64*.apk'
  printf '\n## Install it\n\n'
  printf '1. Open the downloaded file on your phone.\n'
  printf '2. If Android asks, allow installs from your browser or Files app.\n'
  printf '3. Tap **Install**. A newer version installs over the old one and keeps your list.\n'
  news 'Android app' 'New on Android'
  fold 'Check your download'
  printf 'Each file has a `.sha256` file beside it: `sha256sum -c <file>.sha256`.\n'
  [ -z "${EDM_CERT_SHA256:-}" ] ||
    printf '\n`apksigner verify --print-certs <file>` must show this certificate SHA-256 digest: `%s`\n' "$EDM_CERT_SHA256"
  unfold
elif has '*-setup.exe' || has '*.dmg' || has '*.AppImage'; then
  printf '## Download EDM %s\n\n' "$version"
  table 'Your computer'
  row '🪟 Windows 10 or 11' 'Download for Windows' '*_x64-setup.exe'
  row '🍎 Mac with an Apple chip (M1 or newer)' 'Download for Mac (Apple chip)' '*_aarch64.dmg'
  row '🍎 Mac with an Intel chip' 'Download for Mac (Intel)' '*_x64.dmg'
  row '🐧 Ubuntu, Debian, Linux Mint' 'Download .deb' '*_amd64.deb'
  row '🐧 Fedora, openSUSE' 'Download .rpm' '*.x86_64.rpm'
  row '🐧 Any other Linux' 'Download AppImage' '*_x86_64.AppImage'
  printf '| 🤖 Android phone | [**See the Android releases**](%s/releases?q=android-v&expanded=true) |\n' "$home"
  printf '\nWhich Mac do you have? Apple menu › **About This Mac**: “Chip” is Apple, “Processor” is Intel.\n'
  fold 'ARM computers, portable Windows and Arch Linux'
  table 'Your computer'
  row '🪟 Windows on ARM (Snapdragon)' 'Installer' '*_arm64-setup.exe'
  row '🪟 Windows, nothing to install' 'Portable zip' '*_x64-portable.zip'
  row '🪟 Windows on ARM, nothing to install' 'Portable zip' '*_arm64-portable.zip'
  row '🐧 Ubuntu, Debian on ARM' '.deb' '*_arm64.deb'
  row '🐧 Fedora, openSUSE on ARM' '.rpm' '*.aarch64.rpm'
  row '🐧 Any other Linux on ARM' 'AppImage' '*_aarch64.AppImage'
  row '🐧 Arch Linux' 'pacman package' '*.pkg.tar.zst'
  unfold
  printf '\n## Open it the first time\n\n'
  printf 'EDM has no paid certificate yet, so your computer warns you once.\n\n'
  printf -- '- **Windows:** at “Windows protected your PC”, click **More info**, then **Run anyway**.\n'
  printf -- '- **Mac:** drag EDM into **Applications** and open it there. At the warning, click **Done**, then open **System Settings › Privacy & Security** and click **Open Anyway**.\n'
  printf -- '- **Linux AppImage:** right-click the file, open **Properties › Permissions** and allow it to run as a program.\n'
  printf '\n## Add EDM to your browser\n\n'
  table 'Your browser'
  printf '| Microsoft Edge | [**Get it from Edge Add-ons**](%s) |\n' "$edge"
  printf '| Firefox | [**Get it from Firefox Add-ons**](%s) |\n' "$firefox"
  row 'Chrome, Brave, Vivaldi, Opera' 'Download the extension' 'edm-chrome-*.zip'
  fold 'How to add it to Chrome, Brave, Vivaldi or Opera'
  chrome_steps
  unfold
  news 'App' 'New in the app'
  fold 'Check your download'
  printf 'With `SHA256SUMS` in the same folder: `sha256sum --ignore-missing -c SHA256SUMS`. On a Mac: `shasum -a 256 --ignore-missing -c SHA256SUMS`.\n'
  unfold
  printf '\n[Step-by-step install help](%s#quick-start) · [Code signing policy](%s#code-signing-policy)\n' "$home" "$home"
elif has 'edm-chrome-*.zip'; then
  printf '## EDM browser extension %s\n\n' "$version"
  printf 'It hands your browser’s downloads to EDM. Install the [EDM app](%s/releases/latest) first.\n\n' "$home"
  table 'Your browser'
  printf '| Microsoft Edge | [**Get it from Edge Add-ons**](%s) |\n' "$edge"
  printf '| Firefox | [**Get it from Firefox Add-ons**](%s) |\n' "$firefox"
  row 'Chrome, Brave, Vivaldi, Opera' 'Download the extension' 'edm-chrome-*.zip'
  row 'Firefox, if the store still has the older version' 'Install the signed file' 'edm-firefox-*.xpi'
  printf '\nThe stores review each version, so a new one can take a few days to appear there.\n'
  printf '\n## Add it to Chrome, Brave, Vivaldi or Opera\n\n'
  chrome_steps
  news 'extension' 'New in the extension'
else
  echo "release-table.sh: no installer, APK or extension zip in $dir" >&2
  exit 1
fi
