// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Connectors: programs beside EDM that find a link's file, or fetch it, for it. What one is
//! and says is `edm-connector`'s, pure and proved; here are the files and processes round it.

pub use edm_connector::{manifest, queue_item, router, rpc, session, settings};

mod command;
mod fetch;
mod found;
mod install;
mod linked;
mod once;
mod process;
mod registry;
mod resolved;
mod row;
mod template;

pub use command::{command_for, Program};
pub(crate) use fetch::{resolved, runs, telling};
pub use found::{found, Found};
pub use install::{install, uninstall};
pub(crate) use linked::ask;
pub use linked::{set_linked, set_linked_engine, Linked, LinkedEngine};
pub use once::ask_once;
pub use process::{Process, Trouble};
pub use registry::{Chosen, Connectors, Tried};
pub(crate) use resolved::READS_PAGES;
pub(crate) use resolved::RUNS_TORRENTS;
pub use row::Row;
pub use template::begin;

/// Where the connector `id` keeps what it wants to, and is started; EDM's `home` holds it.
fn data_folder(home: &std::path::Path, id: &str) -> std::path::PathBuf {
    home.join("connector-data").join(id)
}
