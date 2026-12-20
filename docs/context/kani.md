# Kani context

Scope: Kani proofs in `crates/edm-core/src/plan.rs` (`slices_for`, `plan`, `pieces`).

## Rules
- Gate all proof modules behind `#[cfg(kani)]` and mark entrypoints with `#[kani::proof]` (or `#[kani::proof_for_contract]`).
- Replace concrete inputs with `kani::any::<T>()` and constrain inputs via `kani::assume(...)`.
- Add `#[kani::unwind(N)]` on every harness with loops or recursion to prevent infinite symbolic unwinding.
- Keep harnesses small and pure (verify state transitions, bounds, and invariants; isolate I/O).
- Iterate on single harnesses using `cargo kani --harness <name> --output-format terse`.

## Project specifics
- Existing harnesses: `verify_slices_for`, `verify_plan`, `verify_pieces` in `crates/edm-core/src/plan.rs`.
- Run one harness at a time through `sh scripts/kani-gentle.sh <harness>`: sequential, `nice -n 10`, `--unwind 3`, 120 s timeout.
- Full gate: `./scripts/verify.sh --kani`. CI pins Kani 0.68.0 and `nightly-2026-08-21` (`.github/workflows/kani.yml`).
- Function contracts need `-Z function-contracts`; `kani-gentle.sh` adds it. Pass `--output-format terse` after the harness name.
- Keep symbolic sizes small with `kani::assume` bounds and `kani::cover!` guards so the solver stays fast.
- Under `#[cfg(kani)]`, `ranges` grows from an empty `Vec` instead of `with_capacity(count)`; keep this workaround.
- Any change to `plan.rs` cutting math must keep all three harnesses passing.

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
