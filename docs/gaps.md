# Gaps

The work list: what is known to be missing from a production-ready download
manager and is both wanted and possible for free. A row says what is missing
and how it closes; when it closes, its row is deleted (what was done is in
`CHANGELOG.md`, `docs/current.md` and git history).

| Status       | Meaning                                                      |
|--------------|--------------------------------------------------------------|
| OPEN         | Nothing done, or done but never run                          |
| PARTIAL      | Works and is tested, but not everywhere it must              |
| BLOCKED      | Needs something this project cannot get for free, or a person |

## How to read this file (people and the free-model bots)

**A row** is `| ID | the gap | its state | how it closes |`: four cells (a `|` inside `code` is
not a cell's edge). The ID is a letter and a number (`K3`); the gap is what is missing, in
a sentence; the state starts with OPEN, PARTIAL or BLOCKED (or "Coded, waits for step 8":
written, not yet run on Windows); the last cell is what is done ("Done:") and what is left
("Left:"). Rows are in the maintainer's order: the sections nearer the top first.

**Markers** in the state cell:

| Marker | Means |
|---|---|
| `· bot` | an agent may take it unattended |
| `· person` | needs a person: the maintainer's word, a device or a bench, a workflow, vendored code, `unsafe`, or security-critical code |
| `· split` | broken into steps, the rows under it; take a step, not this row |
| `· after K3a` | waits until row K3a is gone (a done row is deleted) |
| `S`, `M`, `L` | small, medium, large |

**A step** (`K3a`: its row's ID and a letter) is one small change in one place, and says:
"Do:" what to change; "Where:" the files (and the functions in them); "Test:" the test to
add, its name and file, and what it shows; "Done when:" the test passes and so does
`cargo xtask test --profile ci`.

**To take one:** take the top open step; its "Do:", "Where:" and "Test:" say what to do.

**To close one:** delete its row (git keeps it); if it was the last step of a `· split`
row, bring that row up to date or delete it too. A step that is only partly done is left,
with what is done added to it. Add a `CHANGELOG.md` line in a user's words when a user would
notice. `python3 scripts/gaps-check.py` says whether the file keeps this shape (CI runs it).

**Not a row** (the maintainer, 2026-11-27): a native speaker's reading of a translation. Those
come from people's reports, as issues, not from this file.

**To add one:** write it as a step is written (small, one place, its files, its test, its
"Done when"), mark it `· bot` or `· person`, and a bot can take it the same day.


## Open rows

The list was cleared on 2026-12-15 (the maintainer: it was old and no longer matched the
system); git history keeps the old rows. Add a row only for a defect found by running something.

| #   | Gap | Status | How it closes |
|-----|-----|--------|---------------|
| G3 | The toolbar's More menu is now held for the control port on Windows and Linux (it was on macOS only); the port's side passes (`cargo test --workspace`, the Linux GUI check 99 of 99), a person's click is unseen | OPEN · person · S | Left: the More menu clicked by hand on Linux and Windows, to see the system's menu still opens for a person. Done when it does. |
| G4 | Baseline window pictures (empty-window, add-url, download-details) don't exist for this screen and dialog screenshots aren't taken under Wayland/Xwayland | PARTIAL · bot · S | Left: create baseline pictures for empty-window, add-url and download-details at this screen size; make dialog screenshots work under Wayland/Xwayland. Done when B25 passes. |
| G5 | Download details for a .zip has no Contents line and no Take out button | OPEN · bot · S | Left: add the Contents line and Take out button to .zip Download details. Done when B44 passes. |
| G6 | Each row in the list has file-kind icons but they could not be told apart by shape (screenshot not taken) | PARTIAL · bot · S | Left: verify file-kind icons differ by shape and fix if they don't. Done when B45 passes. |
| G7 | Copy details puts URLs on the clipboard instead of the host, status and setup block with no path or query | OPEN · bot · S | Left: make Copy details put the host, status and setup on the clipboard with no path or query. Done when B55 passes. |
| G8 | Options › Advanced › Network doesn't list the computer's networks with Only through / Any network | OPEN · bot · M | Left: show the network list with Only through / Any network in Advanced › Network. Done when B77 passes. |
| G9 | Options › Advanced shows "Also trust this certificate" but not its note | PARTIAL · bot · S | Left: show "Also trust this certificate" with its note in Advanced. Done when B93 passes. |
| G10 | The browser extension's YouTube list has no Part line, so B36 ("every browser check passes") fails | OPEN · bot · S | Left: add the Part line to the YouTube video list in the browser extension. Done when B59 and B36 pass. |
| G11 | Phone bottom nav's Options tab never lights: `lit[3]` is hardcoded `false`, so a person can't tell Options is the screen shown from the bar | OPEN · person · S | Left: decide whether Options should light in the list view's bottom nav, then set `lit[3]` from `place`. Done when the Options tab lights when Options is shown. |
| G12 | `plan` and `pieces` contracts in `crates/edm-core/src/plan.rs` are still too heavy for a laptop: `verify_plan` hit 9.18 GB peak RAM and timed out at 600 s; the first gentle proof, `verify_slices_for` (contract on `slices_for`), is `VERIFICATION:- SUCCESSFUL` in `sh scripts/kani-gentle.sh verify_slices_for` (10.96 s real, 1.10 GB peak including compilation) | PARTIAL · person · M | Done: `slices_for` has a `kani::ensures` contract and a `#[kani::proof_for_contract]` harness with `kani::cover!` for both branches; `scripts/kani-gentle.sh` runs one harness sequentially with `nice -n 10`, `--unwind 3`, and a 120 s timeout. Left: rewrite the `plan`/`pieces` harnesses with small fixed-size buffers (no symbolic `Vec` allocation), bounded symbolic sizes and `#[kani::stub]` where needed, without weakening their `ensures`; then run each under `kani-gentle.sh` and check `python3 scripts/memory-check.py` shows no RAM regression. Done when both harnesses print `VERIFICATION:- SUCCESSFUL` and stay well under laptop memory limits, or a smaller split row is added. |

## Kani implementation checklist (G12)

When Kani is a deterministic verification gate for an AI agent, keep the symbolic
state space small and keep side effects out. Follow these rules for every harness.

1. **Cargo and compiler setup**
   - Silence `unexpected_cfgs` warnings by registering `cfg(kani)` in the root
     `Cargo.toml`: `[workspace.lints.rust] unexpected_cfgs = { level = "warn", check-cfg = ['cfg(kani)'] }` (already present).
   - Gate every `kani::any()`, `kani::assume()` and proof function behind
     `#[cfg(kani)]`, so `cargo build` and `cargo test` do not link Kani's verifier library.
   - Pin the toolchain in CI: Kani hooks into rustc's MIR through `rustc_private`,
     so each Kani release targets a specific nightly version.
2. **Loops and state explosion**
   - Done example: `slices_for` in `crates/edm-core/src/plan.rs` is the first verified target (no loops, no allocation; `verify_slices_for` passes in about 11 s).
   - Bound every symbolic loop with `#[kani::unwind(N)]`, where `N` is at least
     `max_iterations + 1`, so the exit condition can be checked without an
     unwinding assertion failure.
   - Prefer small fixed-size buffers over dynamic `Vec`s: unbounded heap allocation
     and dynamic strings cause SAT/SMT solver timeouts. For slice or chunking logic,
     fill a small stack array (for example `[u8; 8]`) with `kani::any()` and pass
     `kani::slice::any_slice_of_array(&arr)` to cover every sub-slice length.
   - Use `#[kani::stub]` for heavy dependencies (hashing, cryptography, complex
     parsers) whose internals are not the target of the proof; return a constrained
     `kani::any()` value instead.
3. **Async, I/O and concurrency**
   - Extract pure state machines from async runtimes. Kani supports `async`/`await`
     syntax, but not multi-threaded executors such as Tokio or OS-level network and
     disk syscalls. Verify synchronous functions (byte-range math, retry counters,
     segment merging) directly.
   - Stub out FFI and system calls: wrap external calls behind a trait or module
     boundary and model their possible results (`Ok(...)` and `Err(...)`).
4. **False positives and vacuous proofs**
   - Guard against contradictory `kani::assume(...)` conditions: a proof with no
     reachable path trivially passes. Add `kani::cover!(...)` to show that non-trivial
     states are actually exercised.
   - Pair Kani with Miri for `unsafe` code: Kani catches overflows, invalid pointers,
     integer overflows and panics, but does not model Stacked Borrows or Tree Borrows
     aliasing rules. Run `cargo miri test` beside `cargo kani` where pointers are used.
5. **Turning failures into feedback**
   - Use concrete playback to debug a failure: run
     `-Z concrete-playback --concrete-playback=print` to get a standard `#[test]`
     with the exact input values that broke the invariant, then run it with
     `cargo test`.
6. **Reference pattern**

```rust
#[kani::requires(len > 0 && idx < len)]
#[kani::ensures(|result: &usize| *result < len)]
pub fn compute_offset(idx: usize, len: usize) -> usize {
    idx
}

#[cfg(kani)]
#[kani::proof_for_contract(compute_offset)]
fn verify_compute_offset() {
    let idx: usize = kani::any();
    let len: usize = kani::any();
    compute_offset(idx, len);
}
```
