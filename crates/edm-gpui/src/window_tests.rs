// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The window's tests, driven as a person or a script drives it (`harness.rs`).

mod around;
mod asks;
mod bars;
mod choices;
mod closing;
mod commands;
mod control;
mod dialogs;
mod downloads;
mod find;
// The gallery's window is a computer's; the phone's layout is held by the goldens.
mod fuzz;
#[cfg(not(feature = "phone-layout"))]
mod gallery;
mod golden;
mod grabber;
mod keyboard;
mod keyboard_dialogs;
mod layout;
mod lists;
mod lock;
mod more_dialogs;
mod narrow;
mod options;
mod options_tabs;
mod playlist;
mod port;
mod properties;
mod reach;
mod second_network;
mod server_place;
mod sidebar;
mod speed_schedule;
mod statistics;
mod status;
mod this_done;
mod undo;
mod windows;
mod zip;
