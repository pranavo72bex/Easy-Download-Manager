# Kani context

Scope: Kani proofs in `crates/edm-core/src/`: `plan.rs`, `retry.rs`, `quota.rs`,
`download/ranged/helping.rs` and `youtube/framed/{ump,wire}.rs`; and in `crates/edm-connector/src/`.
Keep the symbolic state space small and keep side effects out.

## Contract-first rules
- Contract-First: write `#[kani::requires(...)]` and `#[kani::ensures(...)]` on pure `edm-core` and `edm-connector` functions before writing or changing implementation code. Verify them with `#[kani::proof_for_contract(fn_name)]`.
- No vacuous proofs: every harness must include `kani::cover!(...)` to show non-trivial inputs are reachable.
- Pointer/Aliasing: any `unsafe` code must be checked with `cargo miri test` in addition to Kani. The `unsafe` in this workspace is in `crates/edm-core/src/memory.rs` (global allocator), `download/space.rs`, `sandbox.rs`, `edm-net/src/wipe.rs` and the OS/UI code; Kani proves none of it.
- Keep `#[kani::unwind(N)]` with `N >= max_iterations + 1`, and keep fixed stack arrays (`[u8; 8]` with `kani::slice::any_slice_of_array(&arr)`) over dynamic `Vec`s and strings.
- Use `kani::any::<T>()` for inputs and `kani::assume(...)` for preconditions.
- Use `#[kani::stub]` for heavy hashing, crypto or parser dependencies; return a constrained `kani::any()` value.
- Keep harnesses pure: isolate async/Tokio and I/O. Kani cannot run Tokio or OS syscalls.

## Cargo and setup
- Gate every `kani::any()`, `kani::assume()`, `kani::cover!()` and proof function behind `#[cfg(kani)]`.
- Root `Cargo.toml` registers `cfg(kani)` in `[workspace.lints.rust] unexpected_cfgs` (done).
- CI pins Kani 0.68.0 and `nightly-2026-08-21` (`.github/workflows/kani.yml`).
- Function contracts need `-Z function-contracts`, `stub_verified` also `-Z stubbing`; `scripts/kani-gentle.sh` adds both.

## Harnesses and commands
- `bash scripts/kani-gentle.sh` runs every proof (about 3 minutes on a laptop); add a harness name for one. CI and `./scripts/verify.sh --kani` run the same script. No list of proofs is kept, so a new one cannot be forgotten.
- A `kani::cover!` that is never reached fails the script: such a proof is vacuous.
- A contract's `requires` states everything the harness assumes. Do not narrow inputs with `kani::assume` in the harness alone: callers are not held to it.
- A contract nobody proves is a comment. Give every `ensures` a harness.
- Standard library calls can recurse (`SystemTime::duration_since`); without an unwind bound the solver never returns.
- Prove a caller against a proved contract, not the code under it: `#[kani::stub_verified(varint)]` took `wire::field` from no answer in 2 minutes to 2 seconds.
- Writing a number as text (`format!`) is what the solver chokes on: `#[kani::stub(std::fmt::format, no_words)]` took `ump::part` from no answer in 5 minutes to 2 seconds. Stub only words no proof is about.
- After writing a proof, plant the bug it should catch and see it fail.
- On failure, run with `-Z concrete-playback --concrete-playback=print` for exact inputs, then `cargo test`.

## What is proved
| Code | For which inputs |
|---|---|
| `Segment::{span, cursor, finished}`, `slices_for` | every value |
| `retry::backoff`, `retry::quick_nap` | every attempt, lane and `Retry-After` |
| `quota::Meter::{roll, add, spent}` | any meter state; clocks and periods in whole seconds, `u32` |
| `range_end` (one step of `ranges`) | every `u64` its `requires` allows |
| `ranges` (the whole loop) | every `u64` size, at 1 to 4 ranges and at 8 |
| `ranged::helping::still_to_come` | every range (a whole `u64` one is a byte out) |
| `ump::varint`, `wire::varint` (numbers from YouTube) | any bytes; each number written reads back the same |
| `edm-connector`: `router::pick` | every match, switch and priority, of 4 connectors |
| `edm-connector`: `manifest::{is_inside, is_id}` | any bytes, to 8 of them |
| `edm-connector`: `settings::{check, redact_for_log}`, `queue_item::plan_item_action` | every value |
| `edm-connector`: `ConnectorSession::step` | every state that `holds` and every event |
| `ump::part`, `wire::field` | any bytes, to 12 and 24 of them; `field` by `varint`'s contract |
| `plan::covers_once` (a plan file is read only where its ranges cover the file once) | any three ranges, any size; `plan`'s own up to 2 ranges pass it |
| `plan`, `pieces` end to end | any connections, sizes under 3 MiB (at most 2 ranges) |

Not proved by Kani: the whole loop at 5 to 7 and 9 to 128 ranges. `verify_range_end` proves each step and `verify_equal_shares_fit` that `count` shares fit the file, for all counts to 128; that the steps add up to `count * each` is argued by hand, since 64-bit multiplication is past the solvers.

## Template (a real bounded loop: `plan.rs`, `mod verification`)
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
