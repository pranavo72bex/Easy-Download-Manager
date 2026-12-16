# Commands

How to build, run and check EDM, from the repository's root.

The Makefile is the short way, as with the flutter tool (`make help` lists
them all):

```sh
make run [ARGS="…"]     # build what changed and start EDM with its window
make build              # installers for every platform this machine can build, into build/
make build-macos | build-linux | build-windows | build-extension   # one of them
make devices            # which platforms this machine can build, and why not
make test | analyze | format | qa | qa-docker   # tests; what CI refuses; the contract, whole
cargo xtask build | test | package | qa         # the same four on any system, Windows too
```

All of it that needs no window, in one command (formatting, lints, licences and the tests of
the app and the extension; each step runs, and the failures are listed at the end):

```sh
cargo xtask check
```

Underneath:

```sh
cd crates/edm-catcher && cargo test                   # the extension's decisions, on the host
cd crates/edm-catcher && cargo clippy --target wasm32-unknown-unknown -- -D warnings
sh scripts/package.sh                      # the WebAssembly, dist/chrome, dist/firefox, zips
cargo test --workspace       # Rust unit + integration (real HTTP server)
python3 scripts/contract-coverage.py       # extension-app contract, each file >= 95% of lines
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
python3 scripts/app-check.py               # drives the built binary (EDM_BINARY= for a packaged one)
python3 scripts/readme-shots.py           # the README's pictures, of the GPUI window (macOS)
./target/debug/edm-gpui --control 0         # drive the running window, the one shipped: see edm-desktop-base control.rs
./target/debug/edm-gpui --headless --control 0   # no window, for scripts and agents
./target/debug/edm-gpui list | status N | pause N | resume N | cancel N   # the command line, against a running EDM
cargo test -p edm-gpui window_tests   # the window, driven through the control port's methods
cargo xtask layers | privacy   # the crates' layers, nothing phones home
cargo test -p edm-core --test zoo -- --nocapture   # the server zoo; EDM_RAISE_FLOOR=1 after a fix
PROPTEST_CASES=200000 cargo test --release -p edm-core --test fuzz   # a deep fuzz hunt
sh scripts/linux-package.sh                # .deb and AppImage built, the .deb installed and driven
sh scripts/linux-check.sh                  # app-check.py against the Linux binary, in a Debian container
sh scripts/linux-gui-check.sh              # real mouse and keys on the window and tray, in a container
sh scripts/linux-kde-close-check.sh        # closing the window under KDE's compositor (KWin), in a container
python3 scripts/chrome-check.py            # Chrome for Testing, handing off to a real EDM
python3 scripts/firefox-check.py native    # a real Firefox, when one is installed
node bench/bench.mjs && node bench/compare.mjs   # EDM against reference A's frozen floor, every parameter (bench/README.md)
```

`cargo` lives in `~/.cargo/bin`, which a fresh shell may not have on `PATH`.
There is no npm or JavaScript test suite; do not add one. The benchmark
(`bench/`) is plain Node with no packages, because its server is part of
the frozen standard that reference A was measured against.

### On Windows (learnt the hard way, 2026-11-04)

- Build outside `C:`: `CARGO_TARGET_DIR=D:/edm-target` for the workspace.
- `python3` can be the Microsoft Store's placeholder, which only prints how to
  install Python: `scripts/package.sh` finds a Python that runs; elsewhere call
  `python`.
- `cargo test --workspace` stops at the first test program that fails, so the
  crates after it never run: add `--no-fail-fast` to see every failure. A
  test that fails in a full run and passes alone is most often waiting on
  something a loaded machine makes slow (a dialog laid out again when an
  answer comes, a peer still there): re-run it by name, then find what it
  waits on rather than lengthening its wait blindly (closed
  2026-11-07 on Windows).
- The order a change is checked in, cheapest first: `cargo fmt --check`, both
  clippies, the crates' tests, `scripts/chrome-check.py`, then
  `scripts/human-qa.py` whole.
- A browser check's first hand-over can be slow: Windows' virus scanner reads
  each fresh copy of `edm-gpui.exe` the first time it runs. chrome-check
  asks the host for a hello before its first click, and a failed check prints
  what the extension said since the check before.
- `%RANDOM%` in a `.bat` is the same in every `cmd.exe` started in the same
  second: a name built from it is not unique between two hosts. chrome-check's
  host shim makes a folder for each start's stderr, which only one can win,
  inside a parent made beforehand (two `mkdir`s also making the parent at once
  can both succeed).
- An EDM started from a Git Bash subshell with `&` ends with the subshell; start
  one to look at with PowerShell's `Start-Process`.
- Reference A's Edge extension is a Manifest V2 one, which Edge disables in a
  new or test profile: its panel can be watched only in a profile where it was
  already on (the maintainer's own Edge). The side-by-side harness lives
  outside the repository, since it names reference A.
- Windows Firewall asks about EDM (or a test program) when a torrent listens
  for peers; Cancel is enough for a test, which only downloads.
