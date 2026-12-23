// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

const GOOD: &str = r#"{"name":"A","entrypoint":"run.py","matchers":{"domains":["example.com"]}}"#;

fn put(home: &Path, id: &str, manifest: &str) -> PathBuf {
    let folder = home.join(id);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("manifest.json"), manifest).unwrap();
    std::fs::write(folder.join("run.py"), "").unwrap();
    folder
}

fn wrong(all: &[Found], id: &str) -> String {
    let found = all.iter().find(|f| f.id == id).unwrap();
    found.manifest.clone().unwrap_err()
}

#[test]
fn a_bad_folder_does_not_hide_the_others() {
    let home = tempfile::tempdir().unwrap();
    let home = home.path();
    put(home, "my.good", GOOD);
    put(home, "my.bad", "{");
    put(home, "edm.video", GOOD);
    put(home, "my.long", &" ".repeat(LONGEST + 1));
    std::fs::remove_file(put(home, "my.gone", GOOD).join("run.py")).unwrap();
    std::fs::create_dir(home.join("my.empty")).unwrap();
    std::fs::write(home.join("notes.txt"), "").unwrap();

    let all = found(&[("edm.torrent", GOOD)], home);
    let ids: Vec<&str> = all.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "edm.torrent",
            "edm.video",
            "my.bad",
            "my.empty",
            "my.gone",
            "my.good",
            "my.long"
        ]
    );
    let good: Vec<&str> = all
        .iter()
        .filter(|f| f.manifest.is_ok())
        .map(|f| f.id.as_str())
        .collect();
    assert_eq!(good, ["edm.torrent", "my.good"]);
    assert!(wrong(&all, "edm.video").contains("rename the folder"));
    assert!(wrong(&all, "my.gone").contains("run.py"));
    assert!(wrong(&all, "my.long").contains("64 KiB"));

    assert_eq!(found(&[], &home.join("nowhere")), []);
}

#[cfg(unix)]
#[test]
fn a_link_out_is_refused() {
    use std::os::unix::fs::symlink;
    let home = tempfile::tempdir().unwrap();
    let outside = home.path().join("outside.py");
    std::fs::write(&outside, "").unwrap();
    let own = home.path().join("connectors");
    let linked = |id: &str, to: &Path| {
        let folder = put(&own, id, GOOD);
        std::fs::remove_file(folder.join("run.py")).unwrap();
        symlink(to, folder.join("run.py")).unwrap();
        folder
    };
    linked("my.out", &outside);
    let within = linked("my.within", Path::new("real.py"));
    std::fs::write(within.join("real.py"), "").unwrap();

    let all = found(&[], &own);
    assert!(wrong(&all, "my.out").contains("outside the folder"));
    assert!(all
        .iter()
        .any(|f| f.id == "my.within" && f.manifest.is_ok()));
}
