// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

async fn served(body: &'static [u8]) -> Installer {
    let app = axum::Router::new().route("/new", axum::routing::get(move || async move { body }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    Installer {
        url: format!("http://{at}/new"),
        sha256: super::super::sha256_hex(body),
    }
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn an_appimage_is_replaced_only_by_what_the_manifest_named() {
    let home = tempfile::tempdir().unwrap();
    let image = home.path().join("EDM.AppImage");
    std::fs::write(&image, "old").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&image, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let client = edm_core::reqwest_defaults();
    let good = served(b"new").await;
    let bad = Installer {
        sha256: super::super::sha256_hex(b"other"),
        ..good.clone()
    };
    assert!(replace(&client, &bad, &image).await.is_err());
    assert_eq!(std::fs::read(&image).unwrap(), b"old");
    assert_eq!(names(home.path()), ["EDM.AppImage"]);

    replace(&client, &good, &image).await.unwrap();
    assert_eq!(std::fs::read(&image).unwrap(), b"new");
    assert_eq!(names(home.path()), ["EDM.AppImage"]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(&image).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }
}

#[test]
fn another_programs_appimage_is_not_edms_to_replace() {
    let home = tempfile::tempdir().unwrap();
    let (image, mounted) = (home.path().join("T.AppImage"), home.path().join("mount"));
    std::fs::create_dir(&mounted).unwrap();
    for file in [&image, &mounted.join("edm"), &home.path().join("edm")] {
        std::fs::write(file, "").unwrap();
    }
    assert!(appimage(&image, &mounted, &mounted.join("edm")).is_some());
    assert_eq!(appimage(&image, &mounted, &home.path().join("edm")), None);
}

#[tokio::test]
async fn a_kept_setup_runs_once_at_the_next_start_and_only_as_it_was_fetched() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("update");
    let client = edm_core::reqwest_defaults();
    let new = served(b"setup").await;
    let never = |_: &Path| -> std::io::Result<()> { panic!("not to be run") };

    keep(&client, "2.0.0", &new, &folder).await.unwrap();
    assert_eq!(
        start_in(&folder, true, "1.0.0", true, |setup| {
            assert_eq!(std::fs::read(setup).unwrap(), b"setup");
            Ok(())
        }),
        Start::Installing
    );
    // The EDM it starts, with no window as the one before, and then one the person opens.
    assert_eq!(
        start_in(&folder, false, "2.0.0", true, never),
        Start::Hidden
    );
    assert_eq!(start_in(&folder, false, "2.0.0", true, never), Start::Asked);
    assert!(names(&folder).is_empty());

    // Changed since, turned off since, or not newer: EDM starts as it is.
    keep(&client, "2.0.0", &new, &folder).await.unwrap();
    std::fs::write(folder.join(SETUP), "changed").unwrap();
    assert_eq!(start_in(&folder, false, "1.0.0", true, never), Start::Asked);
    keep(&client, "2.0.0", &new, &folder).await.unwrap();
    assert_eq!(
        start_in(&folder, false, "1.0.0", false, never),
        Start::Asked
    );
    keep(&client, "2.0.0", &new, &folder).await.unwrap();
    assert_eq!(start_in(&folder, false, "2.0.0", true, never), Start::Asked);
    assert!(names(&folder).is_empty());

    // One that cannot be run is not tried again.
    keep(&client, "2.0.0", &new, &folder).await.unwrap();
    let fails = |_: &Path| Err(std::io::Error::other("no"));
    assert_eq!(start_in(&folder, true, "1.0.0", true, fails), Start::Asked);
    assert_eq!(start_in(&folder, false, "1.0.0", true, never), Start::Asked);
}

#[test]
fn portable_bundles_and_in_bundle_homes_are_protected_from_replacement() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("EDM.app");
    let program_dir = app.join("Contents/MacOS");
    let external_home = root.path().join("external");
    std::fs::create_dir_all(&program_dir).unwrap();
    assert!(!bundle_keeps_data(&app, &program_dir, &external_home));

    for dir in [&program_dir, root.path()] {
        let marker = dir.join(crate::settings::PORTABLE_MARKER);
        std::fs::write(&marker, "").unwrap();
        assert!(bundle_keeps_data(&app, &program_dir, &external_home));
        std::fs::remove_file(marker).unwrap();
    }

    assert!(bundle_keeps_data(&app, &program_dir, &app.join("data")));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&program_dir, &external_home).unwrap();
        assert!(bundle_keeps_data(&app, &program_dir, &external_home));
    }
}

/// The whole way on a real disk image, made here with the system's own tools.
#[cfg(target_os = "macos")]
#[tokio::test]
async fn an_app_is_changed_for_the_one_in_the_new_disk_image() {
    let run = |program: &str, args: &[&std::ffi::OsStr]| {
        let out = std::process::Command::new(program)
            .args(args)
            .output()
            .unwrap();
        let why = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{program}: {why}");
    };
    let made = |folder: &Path, version: &str| {
        let app = folder.join("EDM.app");
        std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        std::fs::copy("/usr/bin/true", app.join("Contents/MacOS/edm-gpui")).unwrap();
        let plist = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>edm-gpui</string>
<key>CFBundleIdentifier</key><string>com.edm.test</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{version}</string>
</dict></plist>"#
        );
        std::fs::write(app.join("Contents/Info.plist"), plist).unwrap();
        let sign = ["--force", "--sign", "-"].map(std::ffi::OsStr::new);
        run(
            "/usr/bin/codesign",
            &[&sign[..], &[app.as_os_str()]].concat(),
        );
        app
    };
    let image_of = |folder: &Path, image: &Path| {
        let (create, from) = (["create", "-quiet", "-srcfolder"], folder.as_os_str());
        let create = create.map(std::ffi::OsStr::new);
        run(
            "/usr/bin/hdiutil",
            &[&create[..], &[from, image.as_os_str()]].concat(),
        );
        &*std::fs::read(image).unwrap().leak()
    };

    let home = tempfile::tempdir().unwrap();
    let (installed, release) = (home.path().join("installed"), home.path().join("release"));
    let app = made(&installed, "1.0.0");
    made(&release, "2.0.0");
    let image = image_of(&release, &home.path().join("new.dmg"));
    let version = || std::fs::read_to_string(app.join("Contents/Info.plist")).unwrap();
    assert!(bundle::replaceable(&app));

    let client = edm_core::reqwest_defaults();
    let good = served(image).await;
    let bad = Installer {
        sha256: super::super::sha256_hex(b"other"),
        ..good.clone()
    };
    assert!(replace_bundle(&client, &bad, &app).await.is_err());
    assert!(version().contains("1.0.0"));
    assert_eq!(names(&installed), ["EDM.app"]);

    // One changed after it was signed stays where it is, whatever the digest says.
    let broken = home.path().join("broken");
    let inside = made(&broken, "3.0.0").join("Contents/Info.plist");
    let plist = std::fs::read_to_string(&inside).unwrap();
    std::fs::write(&inside, plist.replace("3.0.0", "3.0.1")).unwrap();
    let broken = served(image_of(&broken, &home.path().join("broken.dmg"))).await;
    assert!(replace_bundle(&client, &broken, &app).await.is_err());
    assert!(version().contains("1.0.0"));
    assert_eq!(names(&installed), ["EDM.app"]);

    // What a cut-short one left is no hindrance.
    std::fs::create_dir_all(beside(&app).join("EDM.app/Contents")).unwrap();
    replace_bundle(&client, &good, &app).await.unwrap();
    assert!(version().contains("2.0.0"));
    assert_eq!(names(&installed), ["EDM.app"]);
}
