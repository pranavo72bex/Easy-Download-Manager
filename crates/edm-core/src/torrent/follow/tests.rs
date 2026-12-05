// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::*;

const QUICK: Duration = Duration::from_millis(5);

#[tokio::test]
async fn a_magnet_waiting_for_its_metadata_asks_again_when_the_network_moves() {
    let moved = AtomicU64::new(0);
    let attempts = AtomicU32::new(0);
    let got = retried_on_move(
        || moved.load(Ordering::SeqCst),
        QUICK,
        || {
            let n = attempts.fetch_add(1, Ordering::SeqCst) + 1;
            let moved = &moved;
            async move {
                if n == 1 {
                    // The network moves while the first lookup waits with no end.
                    moved.fetch_add(1, Ordering::SeqCst);
                    std::future::pending::<u32>().await
                } else {
                    n
                }
            }
        },
    )
    .await;
    assert_eq!(got, 2);
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_magnet_whose_network_stays_is_added_once() {
    let attempts = AtomicU32::new(0);
    let got = retried_on_move(
        || 7,
        QUICK,
        || {
            attempts.fetch_add(1, Ordering::SeqCst);
            async {
                tokio::time::sleep(Duration::from_millis(30)).await;
                "added"
            }
        },
    )
    .await;
    assert_eq!(got, "added");
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_failed_add_ends_the_wait_and_is_not_asked_again() {
    let attempts = AtomicU32::new(0);
    let got: Result<(), &str> = retried_on_move(
        || 0,
        QUICK,
        || {
            attempts.fetch_add(1, Ordering::SeqCst);
            async { Err("no metadata") }
        },
    )
    .await;
    assert_eq!(got, Err("no metadata"));
    assert_eq!(attempts.load(Ordering::SeqCst), 1);
}
