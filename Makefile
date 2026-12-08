# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

# EDM — clone it and install it, or work on it as with the flutter tool.
#
#     make install          build it and put it where your system looks
#     make run              build it and start it, with its window
#     make build            installers for every platform this computer can build
#     make help             everything else
#
# What this can and cannot do, said plainly, because the difference matters:
#
#   The desktop client is a program. `make install` builds it and puts it
#   where your system looks for programs. That part is genuinely one command.
#
#   The browser extension is not installable from a command line. Chrome and
#   Firefox both refuse to load an extension a program put somewhere — that
#   is a deliberate security boundary, and developer mode does not lift it.
#   It exists so that no installer, however well meant, can add an extension
#   that reads every page you visit. So `make install` stages the extension,
#   opens the page you load it from, and tells you the two clicks. It does
#   not pretend the clicks did not happen.
#
#   Between them is the native messaging host, which lets the extension hand
#   downloads to the client: `make register`, which runs the installed
#   client's own `--register`. The unpacked extension's id is fixed by the key
#   in its manifest, so no id has to be read off a page; a store build's is
#   named with EXT_ID=….

SHELL := /bin/sh
.DEFAULT_GOAL := help
.DELETE_ON_ERROR:

# rustup puts cargo here and adds it to the *shell profile*, which make does
# not read. Someone who has just installed Rust and not opened a new terminal
# would otherwise be told they have no cargo.
export PATH := $(HOME)/.cargo/bin:$(PATH)

UNAME := $(shell uname -s)
# EDM's window, on every system: GPUI (crates/edm-gpui).
WINDOW := edm-gpui
VERSION := $(shell sed -n 's/.*"version": "\([^"]*\)".*/\1/p' extension/manifest.json | head -1)

# Where the client goes. Override for a system-wide install:
#     sudo make install PREFIX=/usr/local
PREFIX ?= $(HOME)/.local
BINDIR := $(PREFIX)/bin

# On macOS the app bundle is the thing people expect; the bare binary works
# but has no icon and no place in the Applications folder.
APPDIR ?= /Applications

BINARY := target/release/$(WINDOW)
# The building computer's paths taken out of release builds (scripts/release-flags.sh).
RELEASE_FLAGS := $(shell sh scripts/release-flags.sh)
# The version the client says it is, for the installers' names.
APP_VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' crates/$(WINDOW)/Cargo.toml | head -1)
# Where `make build` puts what it made, one folder a platform.
BUILD := build
# Arguments for the client: make run ARGS="--hidden"
ARGS ?=
# The Linux packages' architecture: this machine's by default; amd64 or
# arm64 builds the other under Docker's emulation (slower, and no AppImage).
LINUX_ARCH ?=
HAVE_DOCKER := $(shell docker info >/dev/null 2>&1 && echo yes)
# The extension, built: dist/chrome and dist/firefox, loadable as they are,
# and the store zips beside them.
STAGED := dist

# Where each browser family keeps native messaging manifests, so `doctor` can
# say whether the bridge is in place. Missing directories are fine — `find`
# is told to be quiet about them.
ifeq ($(UNAME),Darwin)
HOST_DIRS := $(HOME)/Library/Application\ Support/Mozilla/NativeMessagingHosts \
             $(HOME)/Library/Application\ Support/Google/Chrome/NativeMessagingHosts \
             $(HOME)/Library/Application\ Support/BraveSoftware/Brave-Browser/NativeMessagingHosts
else
HOST_DIRS := $(HOME)/.mozilla/native-messaging-hosts \
             $(HOME)/.config/google-chrome/NativeMessagingHosts \
             $(HOME)/.config/chromium/NativeMessagingHosts
endif

# How to open a page and how to put text on the clipboard, if this machine
# can. Both are best-effort: a headless box has neither, and `make install`
# must not fail over a convenience.
ifeq ($(UNAME),Darwin)
OPEN := open -a "Google Chrome"
COPY := sh -c 'printf "%s" "$$1" | pbcopy' _
else
OPEN := xdg-open
COPY := sh -c 'printf "%s" "$$1" | { command -v wl-copy >/dev/null && wl-copy || command -v xclip >/dev/null && xclip -selection clipboard; }' _
endif

# Colours, but only when something is there to read them.
BOLD := $(shell test -t 1 && tput bold 2>/dev/null)
DIM  := $(shell test -t 1 && tput dim 2>/dev/null)
OFF  := $(shell test -t 1 && tput sgr0 2>/dev/null)

.PHONY: help install client extension register unregister uninstall test coverage doctor app clean \
        run run-release build build-macos build-safari build-linux build-windows build-extension \
        devices analyze format verify-ai qa qa-docker

help:
	@echo "$(BOLD)EDM$(OFF) — a download manager"
	@echo
	@echo "$(BOLD)Working on it$(OFF)"
	@echo "  $(BOLD)make run$(OFF)             build and start EDM with its window (ARGS=\"…\" for EDM)"
	@echo "  make run-release     the same, optimised"
	@echo "  $(BOLD)make build$(OFF)           installers for every platform this computer can build"
	@echo "  make build-macos     EDM.app and the .dmg                   (on a Mac)"
	@echo "  make build-safari    the Safari extension into that EDM.app and .dmg (on a Mac)"
	@echo "  make build-linux     .deb, AppImage and .rpm               (on Linux, or with Docker)"
	@echo "  make build-windows   how the installer and .zip are built  (on Windows)"
	@echo "  make build-extension the browser extension's zips"
	@echo "  make devices         which of those this computer can build"
	@echo "  make test            every test"
	@echo "  make coverage        the extension-app contract held to its floor"
	@echo "  make analyze         clippy, formatting and the privacy check"
	@echo "  make verify-ai       tiered fast-fail checks for AI agents (fmt, check, clippy, tests)"
	@echo "  make format          format the code"
	@echo "  make qa              the behaviour contract, whole, in sight"
	@echo "  make qa-docker       the Docker QA stack"
	@echo "  make clean           remove build output"
	@echo
	@echo "$(BOLD)Using it$(OFF)"
	@echo "  $(BOLD)make install$(OFF)         build and install the client, stage the extension"
	@echo "  $(BOLD)make register$(OFF)        let the extension hand downloads to it"
	@echo "  make client          just the desktop client"
	@echo "  make extension       just build the extension (Rust to WebAssembly)"
	@echo "  make app             EDM.app into $(APPDIR) (on a Mac)"
	@echo "  make doctor          what is installed and what is missing"
	@echo "  make uninstall       remove all of it"
	@echo
	@echo "$(DIM)  PREFIX=$(PREFIX)   (override to install elsewhere)$(OFF)"

# --------------------------------------------------------------- checking

# Named tools, checked once and reported together, because being told about
# one missing thing at a time is how a five-minute install takes an hour.
doctor:
	@echo "$(BOLD)what EDM needs$(OFF)"
	@missing=0; \
	for tool in cargo rustc rustup; do \
	  if command -v $$tool >/dev/null 2>&1; then \
	    printf '  %-8s %s\n' "$$tool" "$$(command -v $$tool)"; \
	  else \
	    printf '  %-8s $(BOLD)missing$(OFF)\n' "$$tool"; missing=1; \
	  fi; \
	done; \
	if [ "$(UNAME)" = "Linux" ]; then \
	  for lib in xkbcommon-x11 fontconfig freetype2 xcb wayland-client vulkan; do \
	    if pkg-config --exists $$lib 2>/dev/null; then \
	      printf '  %-8s %s\n' $$lib "$$(pkg-config --modversion $$lib)"; \
	    else \
	      printf '  %-8s $(BOLD)missing$(OFF) — the window (GPUI) builds against it\n' $$lib; \
	      missing=1; \
	    fi; \
	  done; \
	fi; \
	echo; \
	echo "$(BOLD)what is installed$(OFF)"; \
	if [ -x "$(BINDIR)/EDM" ]; then printf '  client   %s\n' "$(BINDIR)/EDM"; \
	elif [ -d "$(APPDIR)/EDM.app" ]; then printf '  client   %s\n' "$(APPDIR)/EDM.app"; \
	else printf '  client   not installed\n'; fi; \
	if [ -f "$(STAGED)/chrome/manifest.json" ]; then printf '  extension built at %s\n' "$(STAGED)/chrome, $(STAGED)/firefox"; \
	else printf '  extension not built (make extension)\n'; fi; \
	if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then \
	  printf '  %-8s present\n' wasm32; \
	else printf '  %-8s not yet — make extension adds it\n' wasm32; fi; \
	if command -v wasm-bindgen >/dev/null 2>&1; then \
	  printf '  %-8s %s\n' wasm-bindgen "$$(wasm-bindgen --version)"; \
	else printf '  %-8s not yet — make extension installs the version it needs\n' wasm-bindgen; fi; \
	if [ -n "$$(find $(HOST_DIRS) -name com.edm.engine.json 2>/dev/null)" ]; then \
	  find $(HOST_DIRS) -name com.edm.engine.json 2>/dev/null \
	    | sed 's|^|  host     |'; \
	else printf '  host     not registered with any browser\n'; fi; \
	if [ $$missing -ne 0 ]; then \
	  echo; \
	  echo "Install what is missing above, then run make install again."; \
	  if [ "$(UNAME)" = "Linux" ]; then \
	    echo "  Arch:   sudo pacman -S rustup fontconfig freetype2 libxkbcommon-x11 libxcb wayland vulkan-icd-loader"; \
	    echo "  Debian: sudo apt install libfontconfig-dev libfreetype-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libx11-xcb-dev libvulkan-dev"; \
	    echo "          and rustup from https://rustup.rs"; \
	  else \
	    echo "  rustup: https://rustup.rs"; \
	  fi; \
	  exit 1; \
	fi

# ----------------------------------------------------------------- client

$(BINARY):
	@echo "$(BOLD)building the client$(OFF) — a few minutes the first time"
	@CARGO_BUILD_RUSTFLAGS="$(RELEASE_FLAGS)" cargo build --release -p $(WINDOW)

client: doctor $(BINARY)
	@install -d "$(BINDIR)"
	@install -m 755 "$(BINARY)" "$(BINDIR)/EDM"
	@echo "installed $(BINDIR)/EDM"
ifeq ($(UNAME),Linux)
	@install -d "$(PREFIX)/share/applications" "$(PREFIX)/share/icons/hicolor/128x128/apps"
	@sed 's|^Exec=.*|Exec=$(BINDIR)/EDM %u|' packaging/EDM.desktop \
	  > "$(PREFIX)/share/applications/EDM.desktop"
	@install -m 644 assets/app-icons/128x128.png \
	  "$(PREFIX)/share/icons/hicolor/128x128/apps/EDM.png"
	@echo "installed a menu entry and an icon"
endif
	@case ":$$PATH:" in *":$(BINDIR):"*) ;; \
	  *) echo; echo "$(BOLD)note$(OFF) $(BINDIR) is not on your PATH."; \
	     echo "     add it, or run EDM as $(BINDIR)/EDM";; esac

# The macOS bundle, which is what people expect to drag to Applications.
# Kept separate because it needs a tool that takes a while to install.
# CI=true skips the Finder AppleScript that lays out the .dmg window, which
# fails from a shell that may not script Finder.
app:
	@command -v cargo-packager >/dev/null 2>&1 || { \
	  echo "needs cargo-packager:  cargo install cargo-packager --locked"; exit 1; }
	@cd crates/$(WINDOW) && CI=true CARGO_BUILD_RUSTFLAGS="$(RELEASE_FLAGS)" cargo packager --release -p $(WINDOW)
	@echo
	@echo "built target/release/bundle/"
ifeq ($(UNAME),Darwin)
	@rm -rf "$(APPDIR)/EDM.app"
	@cp -R target/release/bundle/EDM.app "$(APPDIR)/EDM.app"
	@echo "installed $(APPDIR)/EDM.app"
	@echo "$(DIM)unsigned, so the first launch is right-click → Open$(OFF)"
endif

# -------------------------------------------------------------- extension

# Built rather than copied: the extension is Rust compiled to WebAssembly
# (crates/edm-catcher/), with a loader and two manifests (extension/). package.sh adds
# the wasm32 target and the matching wasm-bindgen CLI if they are missing.
#
# Loading it is two clicks no Makefile can make: Chrome and Firefox refuse an
# extension a program put somewhere, deliberately. So the page it is loaded
# from is opened and the folder put on the clipboard. Chrome used to accept
# --load-extension for this and dropped it in 137. One click is possible only
# for an extension on the Web Store, whose id an installer can name in a
# policy; EDM's is not there yet.
extension:
	@sh scripts/package.sh
	@$(COPY) "$(CURDIR)/$(STAGED)/chrome" && echo "the folder is on your clipboard" || true
	@$(OPEN) "chrome://extensions" 2>/dev/null \
	  && echo "opened chrome://extensions — turn on Developer mode, Load unpacked, paste" \
	  || true

# ---------------------------------------------------- the bridge between

# The client registers itself: the installed copy if there is one, since a
# browser must be allowed to run the path it is given and macOS will not let
# one run anything under ~/Downloads, ~/Desktop or ~/Documents (the client
# refuses such a path rather than write a manifest that cannot work).
# EXT_ID adds a store build's id; the unpacked Chrome build and Firefox's
# need none.
REGISTRAR = $(firstword $(wildcard $(BINDIR)/EDM $(APPDIR)/EDM.app/Contents/MacOS/$(WINDOW)) $(BINARY))

register:
	@test -x "$(REGISTRAR)" || { \
	  echo "no client to register — make client (or make app) first"; exit 1; }
	@"$(REGISTRAR)" --register $(EXT_ID)

unregister:
	@if [ -x "$(REGISTRAR)" ]; then "$(REGISTRAR)" --unregister; \
	else find $(HOST_DIRS) -name com.edm.engine.json -exec rm -v {} + 2>/dev/null || true; fi

# -------------------------------------------------------------- everything

install: client extension
	@echo
	@echo "$(BOLD)the client is installed.$(OFF)"
	@echo
	@echo "$(BOLD)the extension is two clicks$(OFF), because a browser will not let a"
	@echo "program install one — that boundary is why an installer cannot add"
	@echo "something that reads every page you visit."
	@echo
	@echo "  $(BOLD)Chrome, Edge, Brave, Vivaldi$(OFF)"
	@echo "    1. on chrome://extensions (opened for you) turn on Developer mode"
	@echo "    2. Load unpacked → paste the folder (it is on your clipboard):"
	@echo "       $(CURDIR)/$(STAGED)/chrome"
	@echo
	@echo "  $(BOLD)Firefox$(OFF)"
	@echo "    1. open about:debugging#/runtime/this-firefox"
	@echo "    2. Load Temporary Add-on → $(CURDIR)/$(STAGED)/firefox/manifest.json"
	@echo "    $(DIM)temporary is Firefox's rule for unsigned add-ons; it goes on close$(OFF)"
	@echo
	@"$(REGISTRAR)" --register $(EXT_ID) || { \
	  echo; echo "the browsers could not be told where EDM is (above); fix that and run make register"; }

uninstall: unregister
	@rm -f "$(BINDIR)/EDM"
	@rm -f "$(PREFIX)/share/applications/EDM.desktop"
	@rm -f "$(PREFIX)/share/icons/hicolor/128x128/apps/EDM.png"
	@rm -rf "$(APPDIR)/EDM.app"
	@rm -rf "$(STAGED)" extension/pkg
	@echo "removed the client, the built extension and the host registration"
	@echo "$(DIM)settings and the queue are left in place; delete them yourself if"
	@echo "you mean it:$(OFF)"
ifeq ($(UNAME),Darwin)
	@echo "  rm -rf ~/Library/Application\\ Support/edm-engine"
else
	@echo "  rm -rf ~/.local/share/edm-engine"
endif

# ------------------------------------------------------- working on it

# Like `flutter run`: build what changed and start the real program, its
# window and all, from this checkout. Quit it as usual; ARGS go to EDM.
run:
	@cargo run -p $(WINDOW) -- $(ARGS)

run-release:
	@CARGO_BUILD_RUSTFLAGS="$(RELEASE_FLAGS)" cargo run --release -p $(WINDOW) -- $(ARGS)

# Like `flutter build` with no platform named: everything this computer can
# build, each into build/<platform>/, and a list of what was made. A platform
# it cannot build is named with the reason, not failed.
build: build-extension
ifeq ($(UNAME),Darwin)
	@$(MAKE) --no-print-directory build-macos
endif
ifeq ($(UNAME),Linux)
	@$(MAKE) --no-print-directory build-linux
else ifeq ($(HAVE_DOCKER),yes)
	@$(MAKE) --no-print-directory build-linux
else
	@echo "$(DIM)Linux skipped: needs Linux or a running Docker$(OFF)"
endif
	@echo "$(DIM)Windows skipped: built on Windows (make build-windows says how)$(OFF)"
	@echo
	@echo "$(BOLD)built$(OFF)"
	@find $(BUILD) -maxdepth 2 -type f -o -maxdepth 2 -name '*.app' | sort | sed 's|^|  |'

build-macos:
ifneq ($(UNAME),Darwin)
	@echo "the macOS app is built on a Mac (or by CI)"; exit 1
endif
	@command -v cargo-packager >/dev/null 2>&1 || { \
	  echo "needs cargo-packager:  cargo install cargo-packager --version 0.11.8 --locked"; exit 1; }
	@echo "$(BOLD)macOS$(OFF): EDM.app and the .dmg"
	@cargo xtask package --out-dir "$(CURDIR)/target/release/bundle"
	@rm -rf $(BUILD)/macos && mkdir -p $(BUILD)/macos
	@cp -R target/release/bundle/EDM.app $(BUILD)/macos/
	@cp target/release/bundle/*.dmg $(BUILD)/macos/
	@ls $(BUILD)/macos | sed 's|^|  $(BUILD)/macos/|'

# EDM's Safari extension, put into the EDM.app build-macos made and into its .dmg
# (scripts/safari-extension.sh, gaps row R4).
build-safari:
ifneq ($(UNAME),Darwin)
	@echo "Safari's extension is built on a Mac"; exit 1
endif
	@test -d $(BUILD)/macos/EDM.app || { echo "make build-macos first"; exit 1; }
	@sh scripts/safari-extension.sh $(BUILD)/macos/EDM.app --dmg $(firstword $(wildcard $(BUILD)/macos/*.dmg))

build-linux:
	@rm -rf $(BUILD)/linux && mkdir -p $(BUILD)/linux
ifeq ($(UNAME),Linux)
	@command -v cargo-packager >/dev/null 2>&1 || { \
	  echo "needs cargo-packager:  cargo install cargo-packager --version 0.11.8 --locked"; exit 1; }
	@echo "$(BOLD)Linux$(OFF): .deb, AppImage and .rpm"
	@cargo xtask package --out-dir "$(CURDIR)/target/release/bundle"
	@for f in target/release/bundle/*.deb target/release/bundle/*.AppImage \
	          target/release/bundle/*.rpm; do \
	  [ -e "$$f" ] || continue; n=$$(basename "$$f"); \
	  case "$$n" in $(WINDOW)_*) n="edm_$${n#$(WINDOW)_}" ;; edm-desktop_*) continue ;; esac; cp "$$f" "$(BUILD)/linux/$$n"; done
else
	@test "$(HAVE_DOCKER)" = yes || { echo "Linux packages are built on Linux, or here with Docker running"; exit 1; }
	@echo "$(BOLD)Linux$(OFF) ($(if $(LINUX_ARCH),$(LINUX_ARCH),this machine's architecture)), in Docker: .deb, $(if $(LINUX_ARCH),,AppImage and ).rpm"
	@EDM_OUT="$(CURDIR)/$(BUILD)/linux" $(if $(LINUX_ARCH),EDM_PLATFORM=linux/$(LINUX_ARCH) EDM_FORMATS=deb) \
	  sh scripts/linux-package.sh
endif
	@ls $(BUILD)/linux | sed 's|^|  $(BUILD)/linux/|'

# The window's release build compiles its Direct3D shaders with the Windows
# SDK's fxc.exe, which only a build on Windows has (docs/decisions.md,
# 2026-11-11), so no other computer makes it, in Docker or not.
build-windows:
	@echo "the Windows installer and portable .zip are built on Windows: CI's desktop"
	@echo "workflow, or on a Windows computer with cargo-packager, from the checkout's root:"
	@echo "  cargo xtask package     (cargo xtask build, test and qa work there too)"
	@exit 1

build-extension:
	@echo "$(BOLD)the browser extension$(OFF): Chrome, Edge, Brave and Firefox zips"
	@sh scripts/package.sh
	@rm -rf $(BUILD)/extension && mkdir -p $(BUILD)/extension
	@cp $(STAGED)/*.zip $(BUILD)/extension/
	@ls $(BUILD)/extension | sed 's|^|  $(BUILD)/extension/|'

# Like `flutter devices`: what this computer can build, and why not.
devices:
	@echo "$(BOLD)platforms this computer can build$(OFF)"
	@if [ "$(UNAME)" = Darwin ]; then printf '  %-10s yes  make build-macos\n' macOS; \
	 else printf '  %-10s no   on a Mac, or CI\n' macOS; fi
	@if [ "$(UNAME)" = Linux ]; then printf '  %-10s yes  make build-linux\n' Linux; \
	 elif [ "$(HAVE_DOCKER)" = yes ]; then printf '  %-10s yes  make build-linux (in Docker)\n' Linux; \
	 else printf '  %-10s no   start Docker\n' Linux; fi
	@printf '  %-10s no   on Windows, or CI\n' Windows
	@printf '  %-10s yes  make build-extension\n' extension

# Like `flutter analyze`: what CI refuses, before CI refuses it.
analyze:
	@cargo clippy --workspace --all-targets --locked -- -D warnings
	@cargo fmt --all --check
	@cargo xtask privacy
	@cargo xtask layers
	@cd crates/edm-catcher && cargo clippy --all-targets -- -D warnings
	@cd crates/edm-catcher && cargo fmt --check
	@echo "no warnings, formatted, nothing phones home"

# Tiered fast-fail verification for AI agents: fmt -> check -> clippy -> tests,
# each tier's diagnostics piped through tail -n 35 so a weak model gets compact
# file:line:col lines fast and self-corrects before touching another file.
# Pass a crate name to check only that crate: make verify-ai CRATE=edm-core.
verify-ai:
	@sh scripts/ai-verify.sh "${CRATE}"

format:
	@cargo fmt --all
	@cd crates/edm-catcher && cargo fmt

# The behaviour contract, every row, in sight (docs/behaviour-contract.md): the debug build,
# the extension where dist/ has none, then python3 scripts/human-qa.py, as on every system.
qa:
	@cargo xtask qa

qa-docker:
	@sh qa/run.sh

# Every test of the workspace, the extension's crate among them, as CI runs them.
test:
	@cargo xtask test

# What the extension and the app say to each other, each file held to
# docs/contract-coverage-floor.txt (needs cargo-llvm-cov).
coverage:
	@python3 scripts/contract-coverage.py

clean:
	@cargo clean
	@rm -rf dist extension/pkg $(BUILD)
	@echo "removed build output"
