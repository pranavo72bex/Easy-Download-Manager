// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Which connectors are on this computer.

use super::manifest::{validate_manifest, Manifest, LONGEST};
use std::io::Read;
use std::path::{Path, PathBuf};

/// The start of the IDs that are EDM's own.
const SHIPPED: &str = "edm.";

/// One connector's folder, or one that comes with EDM.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// Its ID: a person's own has its folder's name.
    pub id: String,
    /// Its folder; none for one that comes with EDM, which is EDM's own program.
    pub folder: Option<PathBuf>,
    /// What it says of itself, or in words why it cannot be used.
    pub manifest: Result<Manifest, String>,
}

/// Every connector: those that come with EDM, by ID and manifest, then the folders in `own`, by
/// name. A bad one is listed with what is wrong and hides none of the others.
pub fn found(shipped: &[(&str, &str)], own: &Path) -> Vec<Found> {
    let shipped = shipped.iter().map(|(id, text)| Found {
        id: (*id).to_owned(),
        folder: None,
        manifest: validate_manifest(text, id).map_err(|e| e.to_string()),
    });
    let own = crate::folders::inside(own).into_iter().map(|folder| {
        let id = folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Found {
            manifest: read(&folder, &id),
            id,
            folder: Some(folder),
        }
    });
    shipped.chain(own).collect()
}

/// The manifest in a person's `folder`, its program checked to be there and inside it.
pub(super) fn read(folder: &Path, id: &str) -> Result<Manifest, String> {
    if id.starts_with(SHIPPED) {
        return Err(format!(
            "\"{SHIPPED}\" begins the names of EDM's own connectors; rename the folder"
        ));
    }
    let manifest =
        validate_manifest(&text(&folder.join("manifest.json"))?, id).map_err(|e| e.to_string())?;
    let file = manifest.entrypoint.file(cfg!(windows));
    let real = |path: &Path| {
        path.canonicalize()
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let program = real(&folder.join(file))?;
    if !program.starts_with(real(folder)?) {
        return Err(format!("{file} is a link to a file outside the folder"));
    }
    if !program.is_file() {
        return Err(format!("{file} is not a file"));
    }
    Ok(manifest)
}

pub(super) fn text(path: &Path) -> Result<String, String> {
    let say = |e: std::io::Error| format!("manifest.json: {e}");
    // Asked first: opening a pipe would wait for its writer.
    if !path.metadata().map_err(say)?.is_file() {
        return Err("manifest.json is not a file".to_owned());
    }
    let mut text = String::new();
    std::fs::File::open(path)
        .map_err(say)?
        .take(LONGEST as u64 + 1)
        .read_to_string(&mut text)
        .map_err(say)?;
    Ok(text)
}

#[cfg(test)]
mod tests;
