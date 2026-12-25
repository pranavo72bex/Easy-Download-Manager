// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The part of the desktop app that is not the window.
//!
//! Everything a download manager is judged on lives in edm-core, which has no
//! idea a screen exists. This crate is what sits between it and whatever
//! draws the window: the settings file, the browser's native host, the lock
//! that keeps EDM to one copy, startup, and the inbox a browser hands
//! downloads through. It knows nothing about any window toolkit, so the
//! window can be replaced without any of this being written twice.

// Never crash on what comes from outside: no unwrap, expect or panic in
// shipped code (tests may), checked by clippy in CI.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]
pub mod app;
pub mod backup;
pub mod clicknload;
pub mod connectors;
mod error;
pub mod firewall;
pub mod from_phone;
pub mod host;
pub mod instance;
pub mod lists;
mod platform;
pub mod register;
pub mod registry;
pub mod settings;
pub mod shell;
/// The tests' logins and secrets, never written in the code.
#[cfg(test)]
pub(crate) use edm_test_support::secrets as test_secrets;

pub use error::Error;
pub use settings::{home, Settings};
