// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! How much of the program's stack is left. A stack that runs out stops all of EDM, and no
//! `Result` says it is about to, so whatever goes one level deeper for each level of a program,
//! a pattern or a value asks here first.

use std::cell::Cell;

thread_local! {
    /// The address below which the stack counts as low; 0, never, on a thread not measured.
    static FLOOR: Cell<usize> = const { Cell::new(0) };
}

/// Called at the start of a thread with a stack of `size` bytes. Half is kept back, for what
/// goes as deep as the program was read without asking (letting go of its tree).
pub(crate) fn measure(size: usize) {
    FLOOR.set(here().saturating_sub(size / 2));
}

/// Whether to go no deeper.
pub(crate) fn low() -> bool {
    here() < FLOOR.get()
}

fn here() -> usize {
    let mark = 0u8;
    std::ptr::from_ref(std::hint::black_box(&mark)).addr()
}
