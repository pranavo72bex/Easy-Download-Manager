// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! A download is stopped and put back in line at once (Pause all and then Resume all, as a
//! script over the control port does it): the run that was stopped ends a moment later, and
//! its word that it was paused must not turn the row it already put back in line into a
//! paused one that nothing restarts.

mod common;

use std::time::Duration;

use edm_core::{client, DownloadList, State};

use common::tempdir;

/// An address that takes every connection and never answers, so a download from it stays
/// running until it is stopped.
async fn silent() -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((stream, _)) = listener.accept().await {
            held.push(stream);
        }
    });
    address
}

/// The stopped run, finishing, asks the disk where it stands (`out_of_room`) on a thread of
/// the runtime's blocking pool with the queue's lock let go. The pool has one thread here, and
/// it is busy, so that what is put back in line meanwhile is seen to land between the two.
#[test]
fn a_resume_while_the_stopped_run_is_still_being_recorded_is_not_undone_by_it() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(1)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let address = silent().await;
        let dir = tempdir();
        let queue = DownloadList::new(
            client(),
            edm_core::Options {
                connections: 1,
                ..common::options(dir.path())
            },
            1,
        );
        let id = queue
            .add(&format!("http://{address}/file.bin"))
            .await
            .unwrap();
        queue.pause(id).await;
        assert!(queue.start_outside_schedule(id).await);
        // The run is waiting for the server's answer.
        tokio::time::sleep(Duration::from_millis(300)).await;

        queue.pause(id).await;
        let busy = tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(900)));
        // It notices within a quarter of a second, and is now waiting for the pool.
        tokio::time::sleep(Duration::from_millis(400)).await;
        let resumed = tokio::spawn({
            let queue = queue.clone();
            async move { queue.resume(id).await }
        });
        busy.await.unwrap();
        resumed.await.unwrap();
        tokio::time::sleep(Duration::from_millis(200)).await;

        assert_eq!(
            queue.get(id).await.unwrap().state,
            State::Queued,
            "the stopped run's word undid the resume"
        );
    });
}
