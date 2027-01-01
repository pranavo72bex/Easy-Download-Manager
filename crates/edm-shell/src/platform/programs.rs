// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The system's own programs edm-shell runs, each behind one function: `ps` for
//! the browser that started the native host, macOS's `open` for EDM's window from Safari's
//! sandbox, Windows' `reg.exe` for the `.reg` copies, EDM's own setup for an update, and
//! macOS's `hdiutil`, `ditto` and `codesign` for one in a disk image. Why each is a program and not a call
//! is in `docs/how-it-works.md` ("The system's programs").

use std::path::Path;

/// The program name of the process `parent` (`ps -o comm= -p <parent>`), as `ps` printed it;
/// `None` where `ps` could not be run.
#[cfg(all(unix, not(target_os = "android")))]
pub(crate) fn process_name(parent: u32) -> Option<String> {
    let out = std::process::Command::new("/bin/ps")
        .args(["-o", "comm=", "-p", &parent.to_string()])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// macOS's `open`, which opens an app as a person's click would.
pub(crate) const OPEN: &str = "/usr/bin/open";

/// Opens `app` with `--desktop` as a person's click would, through macOS's `open` ([`OPEN`]),
/// outside the sandbox the native host runs in; why not, where it could not.
pub(crate) fn open_app(app: &Path, hidden: bool) -> std::io::Result<()> {
    open_app_through(Path::new(OPEN), app, hidden)
}

/// [`open_app`] through `opener` (a test's stand-in for `open`).
pub(crate) fn open_app_through(opener: &Path, app: &Path, hidden: bool) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let opened = Command::new(opener)
        .arg("-a")
        .arg(app)
        .args(["--args", "--desktop"])
        .args(hidden.then_some("--hidden"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if opened.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "macOS could not open {} ({opened})",
            app.display()
        )))
    }
}

/// Windows' own `reg.exe` run with `args` (its `export` and `import`, the `.reg` files): `Ok`
/// where it succeeded, otherwise what it said on its error output.
#[cfg(windows)]
pub(crate) fn reg_exe(args: &[String]) -> Result<(), crate::Error> {
    let out = edm_core::no_window(&mut std::process::Command::new("reg"))
        .args(args)
        .output()
        .map_err(|e| format!("reg.exe could not be run: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().into())
    }
}

/// The EDM.app in the disk image `image`, copied to `to` and its signature checked there. The
/// image is mounted at `mounted` meanwhile, out of Finder's sight.
pub(crate) fn app_from_image(image: &Path, mounted: &Path, to: &Path) -> Result<(), crate::Error> {
    let run = |program: &str, options: &[&str], paths: &[&Path]| {
        let out = std::process::Command::new(program)
            .args(options)
            .args(paths)
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| format!("{program}: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let why = String::from_utf8_lossy(&out.stderr);
        Err(crate::Error::from(format!("{program}: {}", why.trim())))
    };
    const HDIUTIL: &str = "/usr/bin/hdiutil";
    let detach = || run(HDIUTIL, &["detach", "-quiet", "-force"], &[mounted]);
    run(
        HDIUTIL,
        &["attach", "-nobrowse", "-readonly", "-mountpoint"],
        &[mounted, image],
    )?;
    let copied = run("/usr/bin/ditto", &[], &[&mounted.join("EDM.app"), to]).and_then(|()| {
        run(
            "/usr/bin/codesign",
            &["--verify", "--deep", "--strict"],
            &[to],
        )
    });
    let detached = detach();
    copied.and(detached)
}

/// A newer EDM's own setup, run with no window (`/S`), EDM opened again once it is done (`/R`).
pub(crate) fn run_setup(setup: &Path) -> std::io::Result<()> {
    std::process::Command::new(setup)
        .args(["/S", "/R"])
        .spawn()
        .map(|_| ())
}
