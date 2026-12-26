// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What a connector is to EDM, as pure code: whether its ID, its folder and its settings may be
//! used, which connector a link goes to, what its process may be asked, and what a row does when
//! its connector is not there.
//!
//! Nothing here opens a file or a socket, reads the clock or starts a process: `edm-core` does
//! that. So Kani can prove the parts that must not be wrong (`docs/context/kani.md`), and a
//! connector's own program can share them.

/// Its `manifest.json`: what it is, what it starts, which links it takes.
pub mod manifest;
/// What a row does when its connector is off, gone or broken.
pub mod queue_item;
/// What a reader of video pages says of one.
pub mod reading;
/// Which connector a link goes to.
pub mod router;
/// What EDM and a running connector say to each other, one line a message.
pub mod rpc;
/// What a running connector may be asked, and when.
pub mod session;
/// What a setting may be, and what of it a log may show.
pub mod settings;
/// Protocol Buffers' wire format, which a reading's framed stream is written in.
pub mod wire;
