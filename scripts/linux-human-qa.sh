#!/bin/sh
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# The whole of human-qa.py on Linux, in a Debian 12 container on an X display,
# from any machine with Docker:
#
#   EDM_RELEASE=desktop-v0.9.0 sh scripts/linux-human-qa.sh   # a release as people get it
#   EDM_DEB=edm_0.9.0_arm64.deb sh scripts/linux-human-qa.sh   # a .deb at hand
#   EDM_RELEASE=desktop-v0.10.4 EDM_PACKAGE=appimage sh scripts/linux-human-qa.sh
#                                                            # the release's AppImage instead
#   EDM_APPIMAGE=edm_0.10.4_aarch64.AppImage sh scripts/linux-human-qa.sh   # one at hand
#   sh scripts/linux-human-qa.sh                             # a build of the checkout
#   EDM_LINUX_PROFILE=release sh scripts/linux-human-qa.sh    # its release build, as packaged
#     (Docker needs more than 8 GB for its link; CARGO_PROFILE_RELEASE_LTO=false is less)
#   sh scripts/linux-human-qa.sh --save-baseline             # the window's Linux pictures
#
# A build of the checkout is the GPUI window (edm-gpui), checked against its
# pictures in docs/behaviour-baseline/gpui/linux. A .deb is checked with the
# window it installs.
# EDM_RELEASE downloads that release's .deb for Docker's own architecture and
# its Chrome extension zip with `gh` (a draft too, for whoever may see it),
# into a folder of their own, and checks each against the release's
# latest.json before anything is installed. EDM_DEB takes a .deb from disk,
# and EDM_EXTENSION_ZIP an extension zip (else dist/chrome, from
# `sh scripts/package.sh`). With neither, EDM is built in the Debian image
# linux-check.sh uses, into its edm-linux-target volume.
#
# The .deb is installed by apt, so its dependencies are what a person gets. An AppImage
# (EDM_PACKAGE=appimage with EDM_RELEASE, or EDM_APPIMAGE) is made executable and run as
# the one file it is, nothing installed beside it, as a person runs one.
# Chromium stands in for Edge, which is published for x86_64 alone
# (linux/human-distro.sh runs Edge under emulation). Nobody watches the X
# display: the screen is pictured every ten seconds, and the pictures and
# human-qa.py's words come back into EDM_SHOTS (./human-shots/linux-qa).
# The window's pictures are compared with docs/behaviour-baseline/gpui/linux,
# which --save-baseline writes from this image; look at them before keeping
# them. Streamed in, not mounted, for the reason linux-check.sh gives.
set -e
cd "$(dirname "$0")/.."
SHOTS="${EDM_SHOTS:-$PWD/human-shots/linux-qa}"
# A build of the checkout: debug, or the release profile the packages are built with.
profile="${EDM_LINUX_PROFILE:-debug}"
case "$profile" in debug) build_flag="" ;; release) build_flag="--release" ;;
  *) echo "EDM_LINUX_PROFILE is debug or release"; exit 1 ;; esac
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/work" "$stage/in"
arch=$(docker version --format '{{.Server.Arch}}')
# shellcheck source=scripts/linux/window.sh
. scripts/linux/window.sh

package="${EDM_PACKAGE:-deb}"
case "$package" in deb|appimage) ;; *) echo "EDM_PACKAGE is deb or appimage"; exit 1 ;; esac
# An AppImage is named for the machine (x86_64, aarch64), a .deb for Debian (amd64, arm64).
case "$arch" in amd64) machine=x86_64 ;; arm64) machine=aarch64 ;; *) machine="$arch" ;; esac
if [ -n "$EDM_RELEASE" ]; then
  echo "== $EDM_RELEASE's $package ($arch) and Chrome extension, from GitHub"
  got="$stage/download"
  mkdir -p "$got"
  if [ "$package" = appimage ]; then wanted="edm_*_${machine}.AppImage"; else wanted="edm_*_${arch}.deb"; fi
  gh release download "$EDM_RELEASE" -D "$got" -p "$wanted" -p 'edm-chrome-*.zip' -p latest.json
  python3 -I - "$got" <<'EOF'
import hashlib, json, pathlib, sys
got = pathlib.Path(sys.argv[1])
digests = json.loads((got / "latest.json").read_text())["sha256"]
for f in sorted(got.iterdir()):
    if f.name == "latest.json":
        continue
    if hashlib.sha256(f.read_bytes()).hexdigest() != digests.get(f.name):
        sys.exit(f"{f.name} is not the file latest.json names")
    print(f"  {f.name}: as latest.json names it")
EOF
  if [ "$package" = appimage ]; then
    EDM_APPIMAGE=$(ls "$got"/edm_*_"$machine".AppImage)
  else
    EDM_DEB=$(ls "$got"/edm_*_"$arch".deb)
  fi
  EDM_EXTENSION_ZIP=$(ls "$got"/edm-chrome-*.zip)
fi

if [ -n "$EDM_APPIMAGE" ]; then
  cp "$EDM_APPIMAGE" "$stage/in/EDM.AppImage"
elif [ -n "$EDM_DEB" ]; then
  cp "$EDM_DEB" "$stage/in/EDM.deb"
else
  echo "== EDM, built in the Debian image"
  docker build -q -t edm-linux-check scripts/linux >/dev/null
  { git ls-files -z --cached --others --exclude-standard; } | tar --null -T - -cf - \
    | docker run --rm -i -e CARGO_PROFILE_RELEASE_LTO -e CARGO_PROFILE_RELEASE_CODEGEN_UNITS \
      -v edm-linux-target:/target -v "$HOME/.cargo/registry":/usr/local/cargo/registry \
      edm-linux-check sh -c 'set -e; mkdir -p /work && cd /work && tar -xf - && cargo build -q $2 -p "$1"' build "$binary" "$build_flag"
fi
if [ -n "$EDM_EXTENSION_ZIP" ]; then
  mkdir -p "$stage/in/chrome"
  (cd "$stage/in/chrome" && unzip -q "$EDM_EXTENSION_ZIP")
elif [ ! -f dist/chrome/manifest.json ]; then
  echo "no extension: sh scripts/package.sh, or EDM_EXTENSION_ZIP / EDM_RELEASE"; exit 1
fi
{ git ls-files -z --cached --others --exclude-standard; find dist/chrome -type f -print0 2>/dev/null; } \
  | tar --null -T - -cf - | tar -xf - -C "$stage/work"

echo "== human-qa.py on Debian 12 ($arch), Chromium in Edge's place"
docker build -q -t edm-human-qa -f scripts/linux/Dockerfile.human-qa scripts/linux >/dev/null
volume=edm-human-shots-qa
docker volume rm "$volume" >/dev/null 2>&1 || true
status=0
tar -C "$stage" -cf - work in | docker run --rm -i -e EDM_LINUX_BINARY="$binary" -e EDM_LINUX_PROFILE="$profile" \
  -v edm-linux-target:/target:ro -v "$volume":/shots edm-human-qa \
  sh -c 'set -e; tar -xf - -C / && cd /work && sh scripts/linux/human-qa-session.sh "$@"' qa "$@" || status=$?
rm -rf "$SHOTS" && mkdir -p "$SHOTS"
docker run --rm -v "$volume":/shots edm-human-qa tar -C /shots -cf - . | tar -xf - -C "$SHOTS"
# The window checked, as the session found it (a .deb's own).
[ -f "$SHOTS/binary" ] && binary=$(cat "$SHOTS/binary")
pictures=docs/behaviour-baseline/gpui/linux
case " $* " in *" --save-baseline "*)
  mkdir -p "$pictures"
  cp "$SHOTS"/baseline/*.png "$pictures"/
  echo "baseline pictures: $pictures (look at them before keeping them)" ;;
esac
echo "screenshots and human-qa.py's words: $SHOTS"
exit $status
