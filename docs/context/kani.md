# Kani context

Scope: Kani proofs in `crates/edm-core/src/plan.rs` (`slices_for`, `plan`, `pieces`).
Keep the symbolic state space small and keep side effects out.

## Cargo and compiler setup
- Gate every `kani::any()`, `kani::assume()`, `kani::cover!()` and proof function behind `#[cfg(kani)]`, so `cargo build` and `cargo test` do not link Kani's verifier library.
- Root `Cargo.toml` registers `cfg(kani)` in `[workspace.lints.rust] unexpected_cfgs` (done). Keep it so builds have no warnings.
- CI pins Kani 0.68.0 and `nightly-2026-08-21` (`.github/workflows/kani.yml`). Function contracts need `-Z function-contracts`; `scripts/kani-gentle.sh` adds it.
- Pass `--output-format terse` after the harness name.

## Rules
- Existing harnesses: `verify_slices_for`, `verify_plan`, `verify_pieces` in `crates/edm-core/src/plan.rs`.
- Run one harness at a time: `sh scripts/kani-gentle.sh <harness>`. The script runs sequentially, with `nice -n 10`, `--unwind 3`, and a 120 s timeout.
- Full gate: `./scripts/verify.sh --kani` (uses `CARGO_TARGET_DIR_KANI`, default `~/.cache/cargo-target-kani`).
- Replace concrete inputs with `kani::any::<T>()`; constrain inputs with `kani::assume(...)`.
- Add `#[kani::unwind(N)]` on every harness with loops or recursion, with `N >= max_iterations + 1`.
- Keep harnesses small and pure. Verify bounds, state transitions and invariants. Isolate async/Tokio and I/O; Kani cannot run Tokio or OS syscalls.
- Prefer fixed stack buffers (for example `[u8; 8]` with `kani::slice::any_slice_of_array(&arr)`) over dynamic `Vec`s and strings.
- Use `#[kani::stub]` for heavy hashing, crypto or parser dependencies; return a constrained `kani::any()` value.
- Guard against vacuous proofs: never leave contradictory `kani::assume(...)`; add `kani::cover!(...)` for reachable non-trivial states.
- Pair Kani with `cargo miri test` where `unsafe` pointers are used.
- Under `#[cfg(kani)]`, `ranges` grows from an empty `Vec` instead of `with_capacity(count)`; keep this workaround. Kani's solver turns a symbolic allocation capacity into a multi-gigabyte formula.
- Any change to `plan.rs` cutting math must keep all three harnesses passing.
- Reference examples: `slices_for` (no loop, no allocation) and `plan`/`pieces` (bounded sizes, constant-capacity allocations, `kani::cover!` guards). They pass in about 7-13 s and under 1.3 GB peak RAM.

## Failure feedback
- On failure, run with `-Z concrete-playback --concrete-playback=print` to get the exact input values, then run that test with `cargo test`.

## Templates

State-transition proof:
```rust
#[cfg(kani)]
#[kani::proof]
fn verify_state_transition() {
    let mut s = kani::any();
    kani::assume(s.is_valid());
    s.step(kani::any());
    assert!(s.is_valid());
}
```

Bounded-loop proof:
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

Contract proof (`#[kani::proof_for_contract]`):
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
