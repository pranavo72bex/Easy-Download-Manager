// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A newer EDM made ready in the background, in force from EDM's next start: only where the
//! person turned that on (Options › General, issue 416), and never in the EDM that is running,
//! whose downloads go on.
//!
//! An AppImage is replaced by the new one where it is, as the running one keeps the file it
//! opened. An EDM installed by Windows' setup keeps the new setup in its home and runs it, with
//! no window, when it is next opened ([`at_start`]). On macOS EDM.app is changed for the new one
//! where it is, as the running one keeps the program it opened. Every other EDM (a package, a
//! portable copy, one run from its disk image) is offered the update as before. What is fetched
//! is believed only with the digest the signed manifest gave.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use super::{Installer, Update};
use crate::platform::{bundle, programs};

/// The version made ready by this EDM, so a later check does not fetch it again.
static READY: Mutex<Option<String>> = Mutex::new(None);

/// The setup, in the home's update folder.
const SETUP: &str = "setup.exe";
/// What the setup beside it is: written last, once its digest was right.
const RECORD: &str = "ready.json";
/// Left for the EDM the setup starts: the one before it was opened with no window.
const HIDDEN: &str = "hidden";
/// How long [`HIDDEN`] counts: a setup that failed does not hide a later start.
const HIDDEN_FOR: std::time::Duration = std::time::Duration::from_secs(300);
/// More than any installer: a server that never stops sending does not fill the disk.
const MOST: u64 = 1 << 30;

/// How this copy of EDM can be updated with nobody asked.
#[derive(Debug, PartialEq)]
enum Way {
    /// This AppImage, replaced where it is.
    Replace(PathBuf),
    /// This EDM.app, changed for the one in the new disk image.
    Bundle(PathBuf),
    /// Windows' setup, kept until the next start.
    Setup,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Record {
    version: String,
    sha256: String,
}

fn way() -> Option<Way> {
    let exe = std::env::current_exe().ok()?;
    if cfg!(windows) {
        // Written by the setup: a portable or a built copy has none.
        return exe
            .with_file_name("uninstall.exe")
            .is_file()
            .then_some(Way::Setup);
    }
    if cfg!(target_os = "macos") {
        let app = crate::host::app_bundle(&exe)?;
        if crate::register::transient(&exe) || !bundle::replaceable(&app) {
            return None;
        }
        return (!bundle_keeps_data(&app, exe.parent()?, &crate::settings::home()))
            .then_some(Way::Bundle(app));
    }
    if !cfg!(target_os = "linux") {
        return None;
    }
    let var = |name| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    appimage(&var("APPIMAGE")?, &var("APPDIR")?, &exe).map(Way::Replace)
}

/// Portable copies get the manual offer. An explicitly chosen home inside the
/// bundle must also be preserved, including when it is reached through a symlink.
fn bundle_keeps_data(app: &Path, program_dir: &Path, home: &Path) -> bool {
    crate::settings::portable_marker_dir(program_dir).is_some()
        || home.starts_with(app)
        || app
            .canonicalize()
            .is_ok_and(|app| home.canonicalize().is_ok_and(|home| home.starts_with(app)))
}

/// The AppImage `exe` runs from. An EDM started by another program's AppImage inherits that
/// one's variables, and must not replace it.
fn appimage(image: &Path, mounted: &Path, exe: &Path) -> Option<PathBuf> {
    let (mounted, exe) = (mounted.canonicalize().ok()?, exe.canonicalize().ok()?);
    let image = image.canonicalize().ok()?;
    (exe.starts_with(mounted) && image.is_file()).then_some(image)
}

/// Whether this copy of EDM can be updated with nobody asked.
pub fn possible() -> bool {
    // Looked up once: Options asks as it draws, and it does not change while EDM runs.
    static POSSIBLE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| way().is_some());
    *POSSIBLE
}

/// Whether `version` is ready for the next start.
pub(super) fn is_ready(version: &str) -> bool {
    edm_core::lock(&READY).as_deref() == Some(version)
}

/// Fetches `installer` in the background and makes `version` ready for EDM's next start, said
/// in `into`; `done` hears how it went. Nothing is left changed by a failure.
pub fn prepare(
    backend: &crate::app::backend::Backend,
    version: String,
    installer: Installer,
    into: Arc<Mutex<Update>>,
    done: impl FnOnce(Result<(), crate::Error>) + Send + 'static,
) {
    let client = backend.client();
    backend.runtime.spawn(async move {
        let made = match way() {
            Some(Way::Replace(image)) => replace(&client, &installer, &image).await,
            Some(Way::Bundle(app)) => replace_bundle(&client, &installer, &app).await,
            Some(Way::Setup) => {
                let folder = crate::settings::home().join(edm_core::paths::UPDATE);
                keep(&client, &version, &installer, &folder).await
            }
            None => Err("this copy of EDM is not updated by itself".into()),
        };
        if made.is_ok() {
            *edm_core::lock(&READY) = Some(version.clone());
            *edm_core::lock(&into) = Update::Ready(version);
        }
        done(made);
    });
}

/// Where the new one is made ready: hidden, and on `current`'s own disk.
fn beside(current: &Path) -> PathBuf {
    let mut name = std::ffi::OsString::from(".");
    name.push(current.file_name().unwrap_or_default());
    name.push(".update");
    current.with_file_name(name)
}

/// The EDM.app in the new disk image in the place of `app`.
async fn replace_bundle(
    client: &edm_core::reqwest::Client,
    installer: &Installer,
    app: &Path,
) -> Result<(), crate::Error> {
    let folder = beside(app);
    // One cut short left it.
    let _ = std::fs::remove_dir_all(&folder);
    let mounted = folder.join("mounted");
    std::fs::create_dir_all(&mounted).map_err(|e| e.to_string())?;
    let put = async {
        let image = folder.join("EDM.dmg");
        fetch(client, installer, &image).await?;
        let (app, new) = (app.to_path_buf(), folder.join("EDM.app"));
        tokio::task::spawn_blocking(move || {
            programs::app_from_image(&image, &mounted, &new)?;
            bundle::swap(&new, &app).map_err(|e| e.to_string().into())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    .await;
    // The one before it with it, once they changed places.
    let _ = std::fs::remove_dir_all(&folder);
    put
}

/// The new AppImage in the place of `image`, as runnable as it was.
async fn replace(
    client: &edm_core::reqwest::Client,
    installer: &Installer,
    image: &Path,
) -> Result<(), crate::Error> {
    let part = beside(image);
    let put = async {
        fetch(client, installer, &part).await?;
        let mode = std::fs::metadata(image).map_err(|e| e.to_string())?;
        std::fs::set_permissions(&part, mode.permissions()).map_err(|e| e.to_string())?;
        std::fs::rename(&part, image).map_err(|e| e.to_string())?;
        Ok(())
    }
    .await;
    if put.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    put
}

/// The new setup in `folder`, and then the record that [`at_start`] runs it by.
async fn keep(
    client: &edm_core::reqwest::Client,
    version: &str,
    installer: &Installer,
    folder: &Path,
) -> Result<(), crate::Error> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(folder.join(RECORD));
    let setup = folder.join(SETUP);
    if let Err(why) = fetch(client, installer, &setup).await {
        let _ = std::fs::remove_file(&setup);
        return Err(why);
    }
    let record = serde_json::to_vec(&Record {
        version: version.to_owned(),
        sha256: installer.sha256.clone(),
    })
    .map_err(|e| e.to_string())?;
    edm_core::write_atomic(&folder.join(RECORD), &record).map_err(|e| e.to_string())?;
    Ok(())
}

/// `installer` fetched to `path`, on the disk, with the digest the release published.
async fn fetch(
    client: &edm_core::reqwest::Client,
    installer: &Installer,
    path: &Path,
) -> Result<(), crate::Error> {
    edm_core::contacted::because(
        edm_core::contacted::Reason::UpdateCheck,
        fetch_asked(client, installer, path),
    )
    .await
}

async fn fetch_asked(
    client: &edm_core::reqwest::Client,
    installer: &Installer,
    path: &Path,
) -> Result<(), crate::Error> {
    use sha2::{Digest as _, Sha256};
    use tokio::io::AsyncWriteExt as _;
    // Made first: a folder that cannot be written is known before anything is fetched.
    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|e| e.to_string())?;
    let mut res = edm_core::redirects::send(client.get(&installer.url))
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("the server answered {}", res.status()).into());
    }
    let (mut digest, mut had) = (Sha256::new(), 0);
    while let Some(chunk) = res.chunk().await.map_err(|e| e.to_string())? {
        had += chunk.len() as u64;
        if had > MOST {
            return Err("more than any installer".into());
        }
        digest.update(&chunk);
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
    }
    file.sync_all().await.map_err(|e| e.to_string())?;
    if super::hex(&digest.finalize()) != installer.sha256 {
        return Err("not the digest the manifest said".into());
    }
    Ok(())
}

/// How EDM's start goes on once an update kept for it was looked for.
#[derive(Debug, PartialEq)]
pub enum Start {
    /// As it was asked.
    Asked,
    /// With no window: the EDM the setup replaced was opened so.
    Hidden,
    /// Not at all: the setup is running, and opens the new EDM itself.
    Installing,
}

/// Runs the setup kept for this start, before this EDM is the running one. Only for a start by
/// the person or the login item (`args`): one by a browser has a download waiting for EDM.
pub fn at_start(args: &[String], running: &str) -> Start {
    let home = crate::settings::home();
    let folder = home.join(edm_core::paths::UPDATE);
    if !folder.is_dir() || args.iter().any(|a| a != "--hidden") || way() != Some(Way::Setup) {
        return Start::Asked;
    }
    // Held until the setup runs: of two starts at once, one must not delete what the other took.
    let Ok(Some(_alone)) = crate::instance::try_claim(&home) else {
        return Start::Asked;
    };
    let wanted = crate::host::saved(&home).general;
    start_in(
        &folder,
        !args.is_empty(),
        running,
        wanted.check_updates && wanted.install_updates,
        programs::run_setup,
    )
}

fn start_in(
    folder: &Path,
    hidden: bool,
    running: &str,
    wanted: bool,
    run: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Start {
    let marker = folder.join(HIDDEN);
    let was_hidden = std::fs::metadata(&marker)
        .and_then(|m| m.modified())
        .is_ok_and(|at| at.elapsed().is_ok_and(|ago| ago < HIDDEN_FOR));
    let _ = std::fs::remove_file(&marker);
    let setup = folder.join(SETUP);
    if let Some(sha256) = taken(folder, running).filter(|_| wanted) {
        let right = std::fs::read(&setup).is_ok_and(|b| super::sha256_hex(&b) == sha256);
        if right {
            if hidden {
                let _ = std::fs::write(&marker, b"");
            }
            match run(&setup) {
                Ok(()) => return Start::Installing,
                Err(e) => edm_core::note!(warn, "EDM: the update could not be installed: {e}"),
            }
            let _ = std::fs::remove_file(&marker);
        }
    }
    // Installed, refused or not wanted any more. One still open is taken at a later start.
    let _ = std::fs::remove_file(&setup);
    if was_hidden {
        Start::Hidden
    } else {
        Start::Asked
    }
}

/// The digest of the setup kept in `folder` for a version later than `running`. Its record is
/// taken away first: a setup that fails is tried once, not at every start.
fn taken(folder: &Path, running: &str) -> Option<String> {
    let path = folder.join(RECORD);
    let record: Record = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
    std::fs::remove_file(&path).ok()?;
    super::newer(&record.version, running).then_some(record.sha256)
}

#[cfg(test)]
mod tests;
