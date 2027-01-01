// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! EDM.app changed for a newer one where it is, on macOS (`update::silent`).

use std::path::Path;

#[cfg(target_os = "macos")]
fn c_path(path: &Path) -> std::io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt as _;
    Ok(std::ffi::CString::new(path.as_os_str().as_bytes())?)
}

/// Whether this account may put another app in `app`'s place: not in /Applications for one
/// that is no administrator.
#[cfg(target_os = "macos")]
pub(crate) fn replaceable(app: &Path) -> bool {
    let writable = |path: &Path| {
        c_path(path).is_ok_and(|path| {
            // SAFETY: a NUL-terminated string, alive for the call, which only reads it.
            unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
        })
    };
    writable(app) && app.parent().is_some_and(writable)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn replaceable(_app: &Path) -> bool {
    false
}

/// `one` and `other`, on one disk, each in the other's place in a single step: there is an
/// EDM.app at every moment, a crash's too.
#[cfg(target_os = "macos")]
pub(crate) fn swap(one: &Path, other: &Path) -> std::io::Result<()> {
    let (one, other) = (c_path(one)?, c_path(other)?);
    // SAFETY: two NUL-terminated strings, alive for the call, which only reads them.
    if unsafe { libc::renamex_np(one.as_ptr(), other.as_ptr(), libc::RENAME_SWAP) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn swap(_one: &Path, _other: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}
