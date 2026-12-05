// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Work that reads hostile input, held to the files it was handed (gaps row H9).
//!
//! On Linux the kernel's Landlock confines one thread: it may read the folders it is told to
//! read, write the ones it is told to write, and open no TCP connection, whatever the code on it
//! does, and the confinement cannot be lifted from inside. An archive reader on such a thread
//! that a crafted archive takes over can still write the folder the files were to be
//! extracted into, and nothing else of the person's.
//!
//! Where the kernel has no Landlock (before 5.13, or switched off) or another system is
//! running, the work runs as before and says so: `confined` is false. A thread, not a process:
//! memory is shared with the rest of EDM, so this keeps a hostile reader from the files and the
//! network, not from the process's memory.

use std::path::Path;

/// What confined work may touch; everything else is refused.
#[derive(Debug, Clone, Copy, Default)]
pub struct Allowed<'a> {
    /// Folders (or files) it may read.
    pub read: &'a [&'a Path],
    /// Folders it may read, write, make files and folders in, and remove from.
    pub write: &'a [&'a Path],
}

/// Runs `work` on a thread of its own held to `allowed`, and gives what it returned and whether
/// the thread was in fact confined. The calling thread is not touched. A panic in `work` goes
/// on to the caller as if it ran there.
pub fn run_confined<T: Send>(allowed: &Allowed<'_>, work: impl FnOnce() -> T + Send) -> (T, bool) {
    std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            let confined = imp::confine(allowed);
            (work(), confined)
        });
        match handle.join() {
            Ok(answer) => answer,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}

/// The Landlock version the kernel speaks, for the tests that need a newer one.
#[cfg(test)]
fn imp_abi_for_tests() -> i64 {
    imp::abi_of_kernel()
}

#[cfg(target_os = "linux")]
mod imp {
    use super::Allowed;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    // The same numbers on every architecture Linux has (the table that came after the
    // architectures' own).
    const SYS_CREATE_RULESET: libc::c_long = 444;
    const SYS_ADD_RULE: libc::c_long = 445;
    const SYS_RESTRICT_SELF: libc::c_long = 446;

    const CREATE_RULESET_VERSION: u32 = 1;
    const RULE_PATH_BENEATH: libc::c_int = 1;

    const EXECUTE: u64 = 1 << 0;
    const WRITE_FILE: u64 = 1 << 1;
    const READ_FILE: u64 = 1 << 2;
    const READ_DIR: u64 = 1 << 3;
    const REMOVE_DIR: u64 = 1 << 4;
    const REMOVE_FILE: u64 = 1 << 5;
    const MAKE_DIR: u64 = 1 << 7;
    const MAKE_REG: u64 = 1 << 8;
    const TRUNCATE: u64 = 1 << 14;
    const IOCTL_DEV: u64 = 1 << 15;
    /// What a file (not a folder) takes as a right.
    const FILE_RIGHTS: u64 = EXECUTE | WRITE_FILE | READ_FILE | TRUNCATE | IOCTL_DEV;

    const NET_BIND_TCP: u64 = 1 << 0;
    const NET_CONNECT_TCP: u64 = 1 << 1;

    /// `struct landlock_ruleset_attr` as far as ABI 4 knows it.
    #[repr(C)]
    struct RulesetAttr {
        handled_access_fs: u64,
        handled_access_net: u64,
    }

    /// `struct landlock_path_beneath_attr`, packed as the kernel has it.
    #[repr(C, packed)]
    struct PathBeneath {
        allowed_access: u64,
        parent_fd: i32,
    }

    /// The newest Landlock the kernel speaks, 0 for none.
    fn abi() -> i64 {
        // SAFETY: a version query takes a null attribute, size 0 and one flag; it reads no memory.
        let v = unsafe {
            libc::syscall(
                SYS_CREATE_RULESET,
                std::ptr::null::<RulesetAttr>(),
                0usize,
                CREATE_RULESET_VERSION,
            )
        };
        // A `c_long` is 32 bits on the 32-bit systems, so the widening is not always a no-op.
        #[allow(clippy::unnecessary_cast, clippy::useless_conversion)]
        let v = v as i64;
        v.max(0)
    }

    #[cfg(test)]
    pub(super) fn abi_of_kernel() -> i64 {
        abi()
    }

    fn add(ruleset: &OwnedFd, path: &Path, rights: u64, handled: u64) -> bool {
        let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        // SAFETY: `c` is a NUL-ended path; the descriptor it gives is owned and closed below.
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if fd < 0 {
            return false;
        }
        // SAFETY: `fd` was just opened, is valid and is owned here alone.
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        let is_dir = path.is_dir();
        let mut rights = rights & handled;
        if !is_dir {
            rights &= FILE_RIGHTS;
        }
        let rule = PathBeneath {
            allowed_access: rights,
            parent_fd: fd.as_raw_fd(),
        };
        // SAFETY: `rule` is the layout the kernel reads for this rule type and outlives the call.
        let done = unsafe {
            libc::syscall(
                SYS_ADD_RULE,
                ruleset.as_raw_fd(),
                RULE_PATH_BENEATH,
                &raw const rule,
                0u32,
            )
        };
        done == 0
    }

    /// Holds the calling thread to `allowed`; false, and nothing changed, where the kernel will
    /// not.
    pub(super) fn confine(allowed: &Allowed<'_>) -> bool {
        let version = abi();
        if version < 1 {
            return false;
        }
        // The rights each version knows: ABI 2 adds refer (13), 3 truncate (14), 5 ioctl (15).
        // Every right of ABI 1 (execute to make-symlink, bits 0 to 12) is handled, so what a
        // rule does not grant is refused: running a program, making a device, a socket or a link.
        let mut handled: u64 = (1 << 13) - 1;
        if version >= 2 {
            handled |= 1 << 13;
        }
        if version >= 3 {
            handled |= TRUNCATE;
        }
        if version >= 5 {
            handled |= IOCTL_DEV;
        }
        let net = if version >= 4 {
            NET_BIND_TCP | NET_CONNECT_TCP
        } else {
            0
        };
        let attr = RulesetAttr {
            handled_access_fs: handled,
            handled_access_net: net,
        };
        let size = if version >= 4 {
            std::mem::size_of::<RulesetAttr>()
        } else {
            std::mem::size_of::<u64>()
        };
        // SAFETY: `attr` has the layout the kernel reads, of at least `size` bytes.
        let fd = unsafe { libc::syscall(SYS_CREATE_RULESET, &raw const attr, size, 0u32) };
        if fd < 0 {
            return false;
        }
        let Ok(raw) = i32::try_from(fd) else {
            return false;
        };
        // SAFETY: the kernel gave this descriptor to this call; it is owned here alone.
        let ruleset = unsafe { OwnedFd::from_raw_fd(raw) };
        for path in allowed.read {
            if !add(&ruleset, path, READ_FILE | READ_DIR, handled) {
                return false;
            }
        }
        let make = READ_FILE
            | READ_DIR
            | WRITE_FILE
            | REMOVE_DIR
            | REMOVE_FILE
            | MAKE_DIR
            | MAKE_REG
            | TRUNCATE
            | (1 << 13);
        for path in allowed.write {
            if !add(&ruleset, path, make, handled) {
                return false;
            }
        }
        // SAFETY: the options are plain integers.
        let no_new = unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) };
        if no_new != 0 {
            return false;
        }
        // SAFETY: the descriptor is a ruleset this call made; nothing else is read.
        unsafe { libc::syscall(SYS_RESTRICT_SELF, ruleset.as_raw_fd(), 0u32) == 0 }
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::Allowed;

    /// Nothing to hold the thread with here: the work is not confined.
    pub(super) fn confine(_: &Allowed<'_>) -> bool {
        false
    }

    #[cfg(test)]
    pub(super) fn abi_of_kernel() -> i64 {
        0
    }
}

#[cfg(test)]
mod tests;
