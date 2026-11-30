#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# Inside Dockerfile.human-qa's image (see linux-human-qa.sh), in /work: EDM
# installed from /in/EDM.deb as a person installs it (its window: edm-gpui, or
# edm-desktop in a .deb from before the GPUI window), or the checkout's build
# (/target/<debug or release>/$EDM_LINUX_BINARY) put where the .deb puts it; a release's extension
# (/in/chrome) in place of dist/chrome; then an X display, a window manager
# and a session bus with an unlocked keyring, as a desktop has, and
# human-qa.py with its arguments. The screen is pictured every ten seconds
# into /shots, beside human-qa.py's own words, since nobody watches it.
set -e
binary="${EDM_LINUX_BINARY:-edm-gpui}"
program=""
if [ -f /in/EDM.AppImage ]; then
  # As a person runs one: the one file, made executable and started as it is, nothing
  # installed. A container has no FUSE to mount it, so its own runtime unpacks it and runs
  # what is inside (APPIMAGE_EXTRACT_AND_RUN): the same program and libraries.
  install -m 755 /in/EDM.AppImage /opt/EDM.AppImage
  export APPIMAGE_EXTRACT_AND_RUN=1
  program=/opt/EDM.AppImage
  binary=edm-gpui
  echo "an AppImage: $(/opt/EDM.AppImage --version 2>&1 | head -1)"
elif [ -f /in/EDM.deb ]; then
  apt-get update -qq >/dev/null
  apt-get install -y -qq /in/EDM.deb >/dev/null 2>&1
  # The package's own name: the .deb is still `dm`, so it upgrades an earlier dm in place
  # (crates/edm-gpui/Cargo.toml, packager.deb).
  dpkg -s "$(dpkg-deb -f /in/EDM.deb Package)" | grep -E '^(Package|Version|Architecture)'
  binary=edm-desktop
  [ -x /usr/bin/edm-gpui ] && binary=edm-gpui
  echo "its window: $binary"
else
  install -m 755 "/target/${EDM_LINUX_PROFILE:-debug}/$binary" "/usr/bin/$binary"
  echo "a build of the checkout: $binary (${EDM_LINUX_PROFILE:-debug})"
fi
if [ -d /in/chrome ]; then rm -rf dist/chrome && mkdir -p dist && cp -r /in/chrome dist/chrome; fi
python3 -c "import json; print('extension', json.load(open('dist/chrome/manifest.json'))['version'])"
export DISPLAY=:99
# The .deb's libvulkan1 brings Mesa's software Vulkan (lavapipe), and on Xvfb
# it presents nothing: EDM's window, and vkcube's, stayed black for the whole
# run (2026-11-14, desktop-v0.10.0 arm64). No Vulkan driver is named, so the
# window draws as it does for a build of the checkout, where none is installed.
export VK_ICD_FILENAMES=/nonexistent.json
Xvfb :99 -screen 0 1920x1080x24 >/dev/null 2>&1 &
sleep 2
openbox >/dev/null 2>&1 &
( n=0; while sleep 10; do n=$((n + 1))
    import -window root "/shots/$(printf %04d "$n")-screen.png" >/dev/null 2>&1 || true
  done ) &
status=0
# The keyring's words are for the inner shell to read, so they are quoted from this one.
# shellcheck disable=SC2016
EDM_BINARY="${program:-/usr/bin/$binary}" EDM_QA_EDGE=/usr/bin/chromium \
  dbus-run-session -- sh -c 'eval "$(printf "\n" | gnome-keyring-daemon --unlock --components=secrets 2>/dev/null)"
    python3 -u scripts/human-qa.py "$@"; s=$?
    # xclip stays on to serve what a check put on the clipboard, holding
    # this output open: tee then waited for ever (gaps row Q2).
    pkill -x xclip || true; exit $s' qa "$@" 2>&1 | tee /shots/human-qa.txt || true
# human-qa.py's full record (each browser check's own words, EDM's stderr)
# comes back with the screenshots: a check that stops part-way says why there.
mkdir -p /shots/record && cp /tmp/edm-human-qa/*.txt /shots/record/ 2>/dev/null || true
# The window's pictures this run took, to set beside the baseline when B25 fails.
cp -r /tmp/edm-human-qa/pictures /shots/record/ 2>/dev/null || true
grep -q "rows hold$" /shots/human-qa.txt && ! grep -q "failing or not checked" /shots/human-qa.txt || status=1
# --save-baseline: the pictures come back with the screenshots, and which
# window's they are.
echo "$binary" > /shots/binary
pictures=docs/behaviour-baseline/gpui/linux
if [ -d "$pictures" ]; then
  mkdir -p /shots/baseline && cp "$pictures"/*.png /shots/baseline/ 2>/dev/null || true
fi
exit $status
