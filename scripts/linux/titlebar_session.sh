#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# For scripts/linux-titlebar-check.sh, as an ordinary user: EDM's window in
# sway (Wayland), then on X11 with a compositor and without, each pictured.
# Each desktop runs in a subshell of its own, its DISPLAY or WAYLAND_DISPLAY its own.
# shellcheck disable=SC2030,SC2031
# Mesa's software Vulkan (lavapipe), as a desktop with no GPU draws.
export LIBGL_ALWAYS_SOFTWARE=1
XDG_RUNTIME_DIR="/tmp/xdg-$(id -u)"
export XDG_RUNTIME_DIR
mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"

# Runs EDM on a home of its own for 12 seconds, pictured by `$2` into /shots/$1.png.
run_edm() {
  home="/tmp/home-$1"
  rm -rf "$home" && mkdir -p "$home/downloads"
  printf '{"download_dir": "%s/downloads", "popups_version": 2}\n' "$home" > "$home/settings.json"
  EDM_HOME="$home" "$EDM_BINARY" >"/shots/$1.log" 2>&1 &
  pid=$!
  sleep 12
  sh -c "$2" >>"/shots/$1.log" 2>&1 || echo "picture failed" >>"/shots/$1.log"
  kill "$pid" 2>/dev/null || true
  sleep 1
  kill -9 "$pid" 2>/dev/null || true
}

# Wayland: sway, headless, every window floating (a tiled one has no edge,
# as a tiled window on GNOME has none).
(
  export WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman
  cat > "$XDG_RUNTIME_DIR/sway.conf" <<'EOF'
output HEADLESS-1 resolution 1280x800 bg #5a6b7c solid_color
seat seat0 fallback true
for_window [title=".*"] floating enable
for_window [app_id=".*"] floating enable
EOF
  sway -c "$XDG_RUNTIME_DIR/sway.conf" >/shots/sway.log 2>&1 &
  sway_pid=$!
  socket=""
  for _ in $(seq 1 50); do
    for candidate in "$XDG_RUNTIME_DIR"/wayland-*; do
      case "$candidate" in *.lock|*'*') ;; *) socket="$candidate" ;; esac
    done
    [ -n "$socket" ] && break
    sleep 0.2
  done
  export WAYLAND_DISPLAY
  WAYLAND_DISPLAY=$(basename "$socket")
  unset DISPLAY
  run_edm wayland "grim /shots/wayland.png"
  kill "$sway_pid" 2>/dev/null || true
)

# X11 with a compositor: EDM draws the frame there too.
(
  export DISPLAY=:91
  unset WAYLAND_DISPLAY
  Xvfb :91 -screen 0 1280x800x24 >/dev/null 2>&1 &
  sleep 2
  xsetroot -solid '#5a6b7c' 2>/dev/null || true
  openbox >/dev/null 2>&1 &
  picom --backend xrender >/dev/null 2>&1 &
  sleep 1
  run_edm x11-composited "import -window root /shots/x11-composited.png"
  pkill -u "$(id -u)" picom; pkill -u "$(id -u)" openbox; pkill -u "$(id -u)" Xvfb
)

# X11 with no compositor: the desktop's own title bar.
(
  export DISPLAY=:92
  unset WAYLAND_DISPLAY
  Xvfb :92 -screen 0 1280x800x24 >/dev/null 2>&1 &
  sleep 2
  openbox >/dev/null 2>&1 &
  sleep 1
  run_edm x11-plain "import -window root /shots/x11-plain.png"
  pkill -u "$(id -u)" openbox; pkill -u "$(id -u)" Xvfb
)
true
