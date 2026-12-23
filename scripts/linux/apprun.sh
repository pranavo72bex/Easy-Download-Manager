#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.
# Runs inside the container: builds the Linux packages the release would,
# installs the .deb the way a person would, and drives what it installed.
# Puts the AppImage's launcher (AppRun) where cargo-packager looks before it downloads one,
# executable by everyone. Its own copy is not, and appimagetool refuses such an AppImage since
# November 2026.
set -eu
arch=$(uname -m)
tools="${XDG_CACHE_HOME:-$HOME/.cache}/.cargo-packager/AppImage"
mkdir -p "$tools"
curl -fsSL --retry 3 -o "$tools/AppRun-$arch" \
  "https://github.com/tauri-apps/binary-releases/releases/download/apprun-old/AppRun-$arch"
chmod 755 "$tools/AppRun-$arch"
