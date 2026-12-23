// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A person's own connectors are read at the start and ended with EDM.

use edm_core::connectors::queue_item::Standing;
use edm_core::connectors::rpc::Resolve;
use edm_core::connectors::Trouble;
use edm_shell::shell;
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const STAYS: &str = "test.stand-in";
const SHORT: &str = "test.short";

fn put(home: &Path, id: &str, name: &str, stays: bool) {
    let folder = home.join("connectors").join(id);
    std::fs::create_dir_all(&folder).unwrap();
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::fs::copy(edm_test_support::connector_stand_in(), folder.join(&file)).unwrap();
    let text = format!(
        r#"{{"name":"A","entrypoint":"{file}","stays":{stays},"matchers":{{"domains":["a.example"]}}}}"#
    );
    std::fs::write(folder.join("manifest.json"), text).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn closing_ends_every_connector() {
    let home = tempfile::tempdir().unwrap();
    // SAFETY: the one test in this binary, so the process-wide home is its own
    // and nothing else is reading the environment while it is set.
    unsafe { std::env::set_var("EDM_HOME", home.path()) };
    put(home.path(), STAYS, "stays", true);
    put(home.path(), SHORT, "once", false);
    let on = r#"{"enabled":true}"#;
    let choices = format!(r#"{{"format":1,"connectors":{{"{STAYS}":{on},"{SHORT}":{on}}}}}"#);
    std::fs::write(home.path().join("connectors.json"), choices).unwrap();

    let queue = shell::start(&shell::orders(&[])).await.queue;
    let all = queue.connectors().unwrap().clone();
    let ask = |id: &'static str, url: &str| {
        let (all, url) = (all.clone(), url.to_owned());
        tokio::spawn(async move {
            let link = Resolve {
                url,
                settings: Default::default(),
                quality: None,
                cookies: None,
                page: false,
            };
            all.call(id, link, mpsc::unbounded_channel().0).await
        })
    };
    let mut waiting = Vec::new();
    for id in [STAYS, SHORT] {
        assert!(ask(id, "http://a.example/1").await.unwrap().is_ok(), "{id}");
        waiting.push(ask(id, "http://a.example/hang"));
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(waiting.iter().all(|w| !w.is_finished()));

    let began = Instant::now();
    queue.shut_down(Duration::from_secs(20)).await;
    assert!(
        began.elapsed() < Duration::from_secs(10),
        "one was waited for"
    );
    for hanging in waiting {
        assert_eq!(hanging.await.unwrap(), Err(Trouble::Ended));
    }
    for id in [STAYS, SHORT] {
        let again = ask(id, "http://a.example/2").await.unwrap();
        assert_eq!(again, Err(Trouble::NotOn(Standing::Missing)));
    }
    // Its log is written apart from its end.
    let log = home.path().join("connectors").join(format!("{STAYS}.log"));
    for _ in 0..200 {
        if std::fs::read_to_string(&log).is_ok_and(|l| l.contains("ended")) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("it was not left to end by itself");
}
