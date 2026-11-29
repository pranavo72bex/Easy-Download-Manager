#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# The main window's one top bar on Linux (gaps row E52), in the Linux container:
#
#   sh scripts/linux-titlebar-check.sh
#
# Builds edm-gpui and pictures the whole screen in three desktops, to
# /shots in the edm-titlebar-shots volume (copied to target/linux-titlebar/):
#   wayland.png      sway (Wayland), the window floating: EDM draws the frame,
#                    its buttons on the search's line, no border round it;
#   x11-composited.png  Xvfb, openbox and picom: the same on X11;
#   x11-plain.png    Xvfb and openbox, no compositor: the desktop's own title
#                    bar stays and EDM's bar is the row under it.
# Each run's log beside its picture. Looked at by a person; not a pass or fail.
set -e
cd "$(dirname "$0")/.."
# shellcheck source=scripts/linux/window.sh
. scripts/linux/window.sh
docker build -q -t edm-linux-check scripts/linux >/dev/null
docker volume create edm-titlebar-shots >/dev/null
git ls-files -z --cached --others --exclude-standard \
  | tar --null -T - -cf - \
  | docker run --rm -i \
      -e EDM_BINARY="/target/debug/$binary" \
      -v edm-linux-target:/target \
      -v edm-titlebar-shots:/shots \
      -v "$HOME/.cargo/registry":/usr/local/cargo/registry \
      edm-linux-check sh -c '
        set -e
        mkdir -p /work && cd /work && tar -xf -
        apt-get update >/dev/null
        apt-get install -y --no-install-recommends sway grim openbox picom mesa-vulkan-drivers imagemagick \
          dbus-daemon dbus-x11 >/dev/null
        cargo build -q -p "$(basename "$EDM_BINARY")"
        useradd -m tester && chmod 777 /shots && rm -f /shots/*.png /shots/*.log
        chmod -R a+rX /work
        su tester -w EDM_BINARY -c "dbus-run-session -- sh /work/scripts/linux/titlebar_session.sh"
      '
mkdir -p target/linux-titlebar
docker run --rm -v edm-titlebar-shots:/shots -v "$PWD/target/linux-titlebar":/out \
  edm-linux-check sh -c 'cp /shots/* /out/'
ls target/linux-titlebar
