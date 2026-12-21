# Kani context

Scope: Kani proofs in `crates/edm-core/src/plan.rs` (`slices_for`, `plan`, `pieces`, `Segment::span`).
Keep the symbolic state space small and keep side effects out.

## Contract-first rules
- Contract-First: write `#[kani::requires(...)]` and `#[kani::ensures(...)]` on pure `edm-core` functions before writing or changing implementation code. Verify them with `#[kani::proof_for_contract(fn_name)]`.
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
- Function contracts need `-Z function-contracts`; `scripts/kani-gentle.sh` adds it. Pass `--output-format terse` after the harness name.

## Harnesses and commands
- Existing harnesses: `crates/edm-core/src/plan.rs` (`verify_slices_for`, `verify_plan`, `verify_pieces`, `verify_segment_span`, `verify_segment_cursor`, `verify_segment_finished`), `crates/edm-core/src/retry.rs` (`verify_backoff`, `verify_quick_nap`), and `crates/edm-core/src/quota.rs` (`verify_meter_spent`). All use `#[kani::proof_for_contract]` except `verify_plan` and `verify_pieces`, which are standalone proofs that assert the same `ensures` predicate; converting them to `proof_for_contract` hit the 120 s timeout.
- Run one harness gently: `sh scripts/kani-gentle.sh <harness>` (sequential, `nice -n 10`, `--unwind 3`, 120 s timeout).
- Full gate: `./scripts/verify.sh --kani` (uses `CARGO_TARGET_DIR_KANI`, default `~/.cache/cargo-target-kani`).
- Under `#[cfg(kani)]`, `ranges` grows from an empty `Vec` instead of `with_capacity(count)`; keep this workaround.
- Any change to `plan.rs` cutting math must keep all harnesses passing.
- Reference examples: `slices_for` (no loop, no allocation) and `plan`/`pieces` (bounded sizes, `kani::cover!` guards). They pass in about 7-13 s and under 1.3 GB peak RAM.

## Failure feedback
- On failure, run with `-Z concrete-playback --concrete-playback=print` for exact inputs, then `cargo test`.

## Templates

Bounded loop:
```rust
#[cfg(kani)]
#[kani::proof]
#[kani::unwind(5)]
fn verify_bounded_loop() {
    let input = kani::any();
    kani::assume(/* bound */);
    // call loop function & assert invariant
}
```

Contract-first (`#[kani::proof_for_contract]`):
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
