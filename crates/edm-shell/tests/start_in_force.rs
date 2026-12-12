// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! What the saved settings put in force across the engine is in force from the
//! start, not first after Options' OK: "Identify as EDM only" (contract row B51:
//! "the change applies at once and is kept"). It is not left as the engine began until a setting
//! changes (compared beside reference A).

use edm_shell::settings::Settings;
use edm_shell::shell;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn saved_settings_are_in_force_from_the_start() {
    let home = tempfile::tempdir().unwrap();
    // SAFETY: the one test in this binary, so the process-wide home is its own
    // and nothing else is reading the environment while it is set.
    unsafe { std::env::set_var("EDM_HOME", home.path()) };
    let saved = Settings {
        identify_as_dm: true,
        folders: edm_shell::settings::FolderSettings {
            download_dir: home.path().join("out"),
            ..Default::default()
        },
        ..Settings::default()
    };
    saved.save().unwrap();

    let _started = shell::start(&shell::orders(&[])).await;
    assert_eq!(
        edm_core::first_agent(),
        edm_core::USER_AGENT,
        "a saved Identify as EDM only was not in force at the start"
    );
}
