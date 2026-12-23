// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.
//! A person's own connector added from a folder or a zip file, and taken away again. What is not
//! finished stands beside the connectors' folder, never in it.

use super::found::{read, text};
use super::manifest::is_inside;
use super::Found;
use crate::paths::CONNECTORS;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Adds the connector in `from`, a folder or a zip file, to those in EDM's `home`: its ID, or in
/// words why not, and then nothing was added. Links in it are left out.
pub fn install(from: &Path, home: &Path) -> Result<String, String> {
    let own = home.join(CONNECTORS);
    let mut room = Room {
        files: 2_000,
        bytes: 200 << 20,
    };
    aside(home, |new| {
        let folder = if from.is_dir() {
            // Before the copy, so that a wrong folder is refused at once.
            check(from)?;
            // A folder without an ID in its manifest has it as its name.
            let new = new.join(from.file_name().unwrap_or_default());
            copy(from, &new, &mut room)?;
            new
        } else {
            let new = new.join(from.file_stem().unwrap_or_default());
            unpack(from, &new, &mut room)?;
            the_one_in(new)
        };
        let id = check(&folder)?;
        let to = own.join(&id);
        if to.symlink_metadata().is_ok() {
            return Err(format!("{id} is there already; remove it first"));
        }
        fs::create_dir_all(&own).map_err(|e| say(&own, e))?;
        fs::rename(&folder, &to).map_err(|e| say(&to, e))?;
        Ok(id)
    })
}

/// Takes a person's own connector away, with its log and the data it kept. It has to have ended.
pub fn uninstall(found: &Found, home: &Path) -> Result<(), String> {
    let Some(folder) = &found.folder else {
        return Err(format!("{} comes with EDM", found.id));
    };
    aside(home, |gone| {
        // Moved first: all of it goes or none.
        fs::rename(folder, gone.join("it")).map_err(|e| say(folder, e))?;
        let _ = fs::rename(super::data_folder(home, &found.id), gone.join("data"));
        let _ = fs::remove_file(home.join(CONNECTORS).join(format!("{}.log", found.id)));
        Ok(())
    })
}

/// Runs `work` with an empty folder on the connectors' disk, which goes with all in it after.
fn aside<T>(home: &Path, work: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = crate::lock(&ONE);
    let folder = home.join("connectors.new");
    // One that EDM was ended over.
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).map_err(|e| say(&folder, e))?;
    let done = work(&folder);
    let _ = fs::remove_dir_all(&folder);
    done
}

/// The ID of the connector in `folder`, once all of it is found right.
fn check(folder: &Path) -> Result<String, String> {
    let manifest: serde_json::Value =
        serde_json::from_str(&text(&folder.join("manifest.json"))?).unwrap_or_default();
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let id = manifest["id"].as_str().unwrap_or(&name).to_owned();
    read(folder, &id)?;
    Ok(id)
}

/// How much more may be added.
struct Room {
    files: usize,
    bytes: u64,
}

impl Room {
    fn file(&mut self) -> Result<(), String> {
        let left = self.files.checked_sub(1);
        self.files = left.ok_or("it holds over 2,000 files")?;
        Ok(())
    }

    fn bytes(&mut self, bytes: u64) -> Result<(), String> {
        let left = self.bytes.checked_sub(bytes);
        self.bytes = left.ok_or("it is over 200 MiB")?;
        Ok(())
    }
}

fn copy(from: &Path, to: &Path, room: &mut Room) -> Result<(), String> {
    fs::create_dir(to).map_err(|e| say(to, e))?;
    for entry in fs::read_dir(from).map_err(|e| say(from, e))? {
        let entry = entry.map_err(|e| say(from, e))?;
        let (path, to) = (entry.path(), to.join(entry.file_name()));
        // Of a link, the link's own.
        let what = entry.metadata().map_err(|e| say(&path, e))?;
        if what.is_dir() {
            room.file()?;
            copy(&path, &to, room)?;
        } else if what.is_file() {
            room.file()?;
            room.bytes(what.len())?;
            fs::copy(&path, &to).map_err(|e| say(&path, e))?;
        }
    }
    Ok(())
}

fn unpack(from: &Path, to: &Path, room: &mut Room) -> Result<(), String> {
    let bad = |e: zip::result::ZipError| format!("{}: {e}", from.display());
    let file = fs::File::open(from).map_err(|e| say(from, e))?;
    let mut all = zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(bad)?;
    fs::create_dir(to).map_err(|e| say(to, e))?;
    for at in 0..all.len() {
        let mut one = all.by_index(at).map_err(bad)?;
        if one.is_symlink() {
            continue;
        }
        let name = one.name().map_err(bad)?.trim_end_matches('/').to_owned();
        if !is_inside(name.as_bytes()) {
            return Err(format!("\"{name}\" in it is not a place inside a folder"));
        }
        room.file()?;
        let path = to.join(name);
        let folder = if one.is_dir() {
            Some(&*path)
        } else {
            path.parent()
        };
        if let Some(folder) = folder {
            fs::create_dir_all(folder).map_err(|e| say(folder, e))?;
        }
        if one.is_dir() {
            continue;
        }
        let mut file = fs::File::create_new(&path).map_err(|e| say(&path, e))?;
        // What it unpacks to, whatever size it claims.
        let some = &mut (&mut one).take(room.bytes + 1);
        room.bytes(std::io::copy(some, &mut file).map_err(|e| say(&path, e))?)?;
        #[cfg(unix)]
        if one.unix_mode().is_some_and(|mode| mode & 0o100 != 0) {
            use std::os::unix::fs::PermissionsExt;
            let runs = fs::Permissions::from_mode(0o755);
            fs::set_permissions(&path, runs).map_err(|e| say(&path, e))?;
        }
    }
    Ok(())
}

/// `folder`, or the folder in it that has the manifest: many zip files hold one folder.
fn the_one_in(folder: PathBuf) -> PathBuf {
    let has = |folder: &PathBuf| folder.join("manifest.json").is_file();
    if has(&folder) {
        return folder;
    }
    let inner = crate::folders::inside(&folder).into_iter().find(has);
    inner.unwrap_or(folder)
}

fn say(path: &Path, e: std::io::Error) -> String {
    format!("{}: {e}", path.display())
}

#[cfg(test)]
mod tests;
