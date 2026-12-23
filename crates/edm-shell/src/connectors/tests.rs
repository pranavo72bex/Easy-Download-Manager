// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;
use edm_core::connectors::manifest::validate_manifest;
use edm_core::connectors::settings::Value as Setting;
use edm_core::secretstore::MemoryStore;
use serde_json::json;

const ID: &str = "my.a";

fn found(folder: Option<&str>) -> Found {
    let text = json!({
        "name": "A", "entrypoint": "a.py", "matchers": {"schemes": ["magnet"]},
        "settings_schema": [
            {"key": "wait", "type": "bool", "label": "Wait", "default": true},
            {"key": "many", "type": "int", "label": "Many", "min": 1, "max": 9},
            {"key": "api_key", "type": "secret", "label": "API key"}
        ]
    });
    Found {
        id: ID.into(),
        folder: folder.map(Into::into),
        manifest: Ok(validate_manifest(&text.to_string(), ID).unwrap()),
    }
}

fn in_store(store: Option<&dyn SecretStore>) -> Secrets<'_> {
    Secrets {
        store,
        ns: "ns".into(),
    }
}

/// `value` set as the setting at `at`, and what was said to it.
fn set(all: &mut Choices, at: usize, value: Value, secrets: &Secrets) -> Result<(), String> {
    let found = found(Some("a"));
    let field = found.manifest.as_ref().unwrap().settings_schema[at].clone();
    all.set(&found, &field, value, secrets)
}

/// The keys of the settings the connector gets, and its secret.
fn given(all: &Choices, secrets: &Secrets) -> (Vec<String>, Option<String>) {
    let (chosen, note) = all.chosen(vec![found(Some("a"))], secrets);
    assert_eq!(note, None);
    let secret = chosen[0].settings.iter().find_map(|set| match &set.value {
        Setting::Secret(secret) => Some(secret.reveal().to_owned()),
        _ => None,
    });
    let keys = chosen[0].settings.iter().map(|set| set.key.clone());
    (keys.collect(), secret)
}

#[test]
fn a_secret_is_not_in_the_file() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("connectors.json");
    let secret = crate::test_secrets::secret("connector");
    let store = MemoryStore::default();
    let secrets = in_store(Some(&store));
    let mut all = Choices::default();
    set(&mut all, 1, json!(3), &secrets).unwrap();
    set(&mut all, 2, json!(secret), &secrets).unwrap();
    all.connectors.get_mut(ID).unwrap().enabled = true;
    all.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains(&secret) && text.contains("\"format\": 1"));

    let (read, note) = Choices::load(&path);
    assert_eq!((&read, note), (&all, None));
    let keys = ["wait", "many", "api_key"].map(str::to_owned).to_vec();
    assert_eq!(given(&read, &secrets), (keys, Some(secret.clone())));
    assert_eq!(secrets.keys(&found(Some("a"))), ["api_key"]);

    // Emptied, it is forgotten; and with no store it is refused, not written in the file.
    set(&mut all, 2, json!(""), &secrets).unwrap();
    assert_eq!(given(&all, &secrets).1, None);
    assert_eq!(secrets.keys(&found(Some("a"))), [""; 0]);
    let before = all.clone();
    let said = set(&mut all, 2, json!(secret), &in_store(None)).unwrap_err();
    assert!(
        said.contains("API key") && !said.contains(&secret),
        "{said}"
    );
    assert_eq!(all, before);
}

#[test]
fn an_unreadable_file_is_set_aside() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("connectors.json");
    assert_eq!(Choices::load(&path), (Choices::default(), None));
    std::fs::write(&path, "{\"order\": 1").unwrap();
    let (read, note) = Choices::load(&path);
    assert_eq!(read, Choices::default());
    let aside = edm_core::paths::unreadable(&path);
    assert!(note.unwrap().contains(&aside.display().to_string()));
    assert!(!path.exists());
    assert_eq!(std::fs::read_to_string(aside).unwrap(), "{\"order\": 1");
}

#[test]
fn a_persons_own_starts_off_and_one_bad_setting_costs_only_itself() {
    let mut all = Choices::default();
    assert!(all.of(&found(None)).enabled && !all.of(&found(Some("a"))).enabled);
    let store = MemoryStore::default();
    let secrets = in_store(Some(&store));
    set(&mut all, 1, json!(99), &secrets).unwrap();
    assert_eq!(given(&all, &secrets).0, Vec::<String>::new(), "it is off");
    all.connectors.get_mut(ID).unwrap().enabled = true;
    assert_eq!(given(&all, &secrets).0, ["wait"]);
}

#[test]
fn removing_takes_its_secrets() {
    let store = MemoryStore::default();
    let (mut all, secrets) = (Choices::default(), in_store(Some(&store)));
    set(&mut all, 1, json!(3), &secrets).unwrap();
    set(&mut all, 2, json!("s3cret"), &secrets).unwrap();
    all.order = vec!["my.b".into(), ID.into()];
    secrets.forget(&found(Some("a"))).unwrap();
    all.forget(ID);
    assert_eq!(secrets.keys(&found(Some("a"))), [""; 0]);
    let left = Choices {
        order: vec!["my.b".into()],
        ..Choices::default()
    };
    assert_eq!(all, left);
}
