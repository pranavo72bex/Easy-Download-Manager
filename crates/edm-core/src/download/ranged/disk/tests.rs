// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

const MB: f64 = 1024.0 * 1024.0;

fn seen(in_writes: f64, rate: f64, connections: usize) -> Sample {
    Sample {
        in_writes,
        rate,
        connections,
    }
}

/// Where writes are never queued two deep (an SSD, or a network that is the limit), the
/// writers are never held back, however many connections there are.
#[test]
fn a_disk_that_keeps_up_never_has_its_writers_held_back() {
    let mut governor = Governor::default();
    for _ in 0..100 {
        assert_eq!(governor.step(seen(0.3, 40.0 * MB, 16)), None);
        assert_eq!(governor.step(seen(1.4, 40.0 * MB, 16)), None);
    }
}

/// Writes queued inside a disk that slows with more of them at once: the writers are halved, and
/// halved again while each halving raised the rate, and kept at what the disk kept up with.
#[test]
fn fewer_writers_are_kept_while_they_raise_the_rate() {
    let mut governor = Governor::default();
    // Eight writers, 2.8 MB/s: halved.
    assert_eq!(governor.step(seen(7.5, 2.8 * MB, 8)), Some(4));
    // The window of the change is not judged.
    assert_eq!(governor.step(seen(4.0, 3.0 * MB, 8)), None);
    // Four brought 4 MB/s: kept, and halved again, the writes still queued.
    assert_eq!(governor.step(seen(3.9, 4.0 * MB, 8)), Some(2));
    assert_eq!(governor.step(seen(2.0, 5.5 * MB, 8)), None);
    // Two brought 5.6: kept; one writer alone is never queued, so there it stays.
    assert_eq!(governor.step(seen(2.0, 5.6 * MB, 8)), Some(1));
    assert_eq!(governor.step(seen(1.0, 7.9 * MB, 8)), None);
    assert_eq!(governor.step(seen(1.0, 8.0 * MB, 8)), None);
    assert_eq!(governor.step(seen(1.0, 8.0 * MB, 8)), None);
}

/// A try that did not raise the rate (a disk that is slow however many write) is given back at
/// once, and not tried again until some windows have passed, longer each time.
#[test]
fn fewer_writers_that_did_not_help_are_given_back_and_not_tried_again_for_a_while() {
    let mut governor = Governor::default();
    let queued = || seen(6.0, 3.0 * MB, 8);
    assert_eq!(governor.step(queued()), Some(4));
    assert_eq!(governor.step(queued()), None, "the window of the change");
    assert_eq!(governor.step(queued()), Some(MOST), "no better: given back");
    let mut waited = 0;
    while governor.step(queued()).is_none() {
        waited += 1;
        assert!(waited < 1000);
    }
    assert!(waited >= COOL as usize - 1, "tried again after {waited}");
    // Failed again: it waits twice as long.
    assert_eq!(governor.step(queued()), None);
    assert_eq!(governor.step(queued()), Some(MOST));
    let mut waited_again = 0;
    while governor.step(queued()).is_none() {
        waited_again += 1;
        assert!(waited_again < 1000);
    }
    assert!(waited_again > waited, "{waited_again} after {waited}");
}

/// Once the disk is no longer the limit with the writers held back, they are let in again.
#[test]
fn writers_held_back_are_let_in_once_the_disk_is_idle_again() {
    let mut governor = Governor::default();
    assert_eq!(governor.step(seen(7.0, 2.0 * MB, 8)), Some(4));
    assert_eq!(governor.step(seen(3.0, 2.0 * MB, 8)), None);
    assert_eq!(governor.step(seen(3.0, 3.0 * MB, 8)), Some(2));
    assert_eq!(governor.step(seen(0.2, 3.0 * MB, 8)), None);
    assert_eq!(governor.step(seen(0.2, 5.0 * MB, 8)), Some(MOST));
}

/// With one connection, or a limit already at one, there is nothing to hold back.
#[test]
fn one_writer_is_never_held_back() {
    let mut governor = Governor::default();
    assert_eq!(governor.step(seen(9.0, MB, 1)), None);
    assert_eq!(governor.step(seen(9.0, MB, 0)), None);
}

/// No more writers are inside a write at once than the limit lets in, and the time they spend
/// there is counted.
#[tokio::test]
async fn no_more_writers_write_at_once_than_the_limit_lets_in() {
    let disk = Arc::new(Disk::default());
    disk.allow(2).await;
    assert_eq!(disk.limit(), 2);
    let inside = Arc::new(AtomicUsize::new(0));
    let most = Arc::new(AtomicUsize::new(0));
    let mut writers = Vec::new();
    for _ in 0..8 {
        let (disk, inside, most) = (disk.clone(), inside.clone(), most.clone());
        writers.push(tokio::spawn(async move {
            disk.write(async {
                let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(20)).await;
                inside.fetch_sub(1, Ordering::SeqCst);
            })
            .await;
        }));
    }
    for writer in writers {
        writer.await.unwrap();
    }
    assert_eq!(most.load(Ordering::SeqCst), 2);
    // Eight writes of 20 ms each.
    let counted = Duration::from_nanos(disk.in_writes.load(Ordering::Relaxed));
    assert!(counted >= Duration::from_millis(150), "{counted:?}");

    // Let in again: all eight at once.
    disk.allow(MOST).await;
    most.store(0, Ordering::SeqCst);
    let mut writers = Vec::new();
    for _ in 0..8 {
        let (disk, inside, most) = (disk.clone(), inside.clone(), most.clone());
        writers.push(tokio::spawn(async move {
            disk.write(async {
                let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(50)).await;
                inside.fetch_sub(1, Ordering::SeqCst);
            })
            .await;
        }));
    }
    for writer in writers {
        writer.await.unwrap();
    }
    assert!(most.load(Ordering::SeqCst) >= 4, "{most:?}");
}
