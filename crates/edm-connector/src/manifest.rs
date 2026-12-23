// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

/// Whether `path` names a file inside the connector's own folder on every system: relative, `/`
/// between its parts, no part empty, `.` or `..`, and no `\`, `:` or NUL.
pub fn is_inside(path: &[u8]) -> bool {
    let (mut len, mut dots) = (0usize, 0usize);
    for &b in path {
        match b {
            0 | b'\\' | b':' => return false,
            b'/' => {
                if len == 0 || (len == dots && len <= 2) {
                    return false;
                }
                (len, dots) = (0, 0);
            }
            _ => {
                len += 1;
                dots += usize::from(b == b'.');
            }
        }
    }
    !(len == 0 || (len == dots && len <= 2))
}

/// The same said another way: by looking at each place alone.
#[cfg(kani)]
fn stays_inside(path: &[u8]) -> bool {
    let edge = |at: usize| at >= path.len() || path[at] == b'/';
    if path.is_empty() || path[0] == b'/' {
        return false;
    }
    let mut at = 0;
    while at < path.len() {
        let begins = at == 0 || path[at - 1] == b'/';
        if matches!(path[at], 0 | b'\\' | b':') {
            return false;
        }
        if begins && edge(at) {
            return false;
        }
        if begins && path[at] == b'.' && (edge(at + 1) || (path[at + 1] == b'.' && edge(at + 2))) {
            return false;
        }
        at += 1;
    }
    path[path.len() - 1] != b'/'
}

/// Whether `id` can be a connector's ID, which is also its folder's name: 3 to 64 of `a-z`,
/// `0-9`, `-` and `.`, with a `.` inside and every part beginning and ending in a letter or digit.
pub fn is_id(id: &[u8]) -> bool {
    if id.len() < 3 || id.len() > 64 {
        return false;
    }
    let (mut before, mut dotted) = (b'.', false);
    for &b in id {
        match b {
            b'a'..=b'z' | b'0'..=b'9' => {}
            b'-' if before != b'.' => {}
            b'.' if before != b'.' && before != b'-' => dotted = true,
            _ => return false,
        }
        before = b;
    }
    dotted && before != b'.' && before != b'-'
}

/// Every `.` has a letter or digit at each side.
#[cfg(kani)]
fn dots_are_between(id: &[u8]) -> bool {
    let plain = |at: usize| at < id.len() && id[at].is_ascii_alphanumeric();
    let mut at = 0;
    while at < id.len() {
        if id[at] == b'.' && (at == 0 || !plain(at - 1) || !plain(at + 1)) {
            return false;
        }
        at += 1;
    }
    plain(0) && plain(id.len() - 1)
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    #[kani::unwind(10)]
    fn verify_is_inside() {
        let bytes: [u8; 8] = kani::any();
        let path = kani::slice::any_slice_of_array(&bytes);
        let ok = is_inside(path);
        assert_eq!(ok, stays_inside(path));
        kani::cover!(ok && path.len() == 8, "a long path passes");
        kani::cover!(
            !ok && path.len() > 3 && path[0] == b'a',
            "one begun well is refused"
        );
    }

    #[kani::proof]
    #[kani::unwind(10)]
    fn verify_is_id() {
        let bytes: [u8; 8] = kani::any();
        let id = kani::slice::any_slice_of_array(&bytes);
        let ok = is_id(id);
        assert!(!ok || (stays_inside(id) && dots_are_between(id)));
        kani::cover!(ok && id.len() == 8, "a long ID passes");
        kani::cover!(!ok && id.len() == 8, "a long ID is refused");
    }
}
