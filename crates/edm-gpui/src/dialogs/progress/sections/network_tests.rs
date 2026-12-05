// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The tests of the network section.

use super::*;

fn connection(done: u64, network: u8) -> edm_core::Connection {
    edm_core::Connection {
        start: 0,
        end: 0,
        done,
        started: true,
        second: network > 0,
        network,
    }
}

/// Each network's speed and share of what is done; said where the second brings nothing
/// while it runs; nothing said where it carries none of the download (gaps row K4).
#[test]
fn each_networks_speed_and_share_are_said() {
    let both = [connection(600, 0), connection(400, 1)];
    let said = networks_words(
        &both,
        &[2_000_000.0, 1_000_000.0],
        ["iPhone USB", "Ethernet"],
        [Some(std::time::Duration::from_millis(40)), None, None],
        true,
    )
    .unwrap();
    // How long the first takes to answer, where it is known (gaps row K4).
    assert!(said.contains("answers in 40 ms"), "{said}");
    assert_eq!(said.matches("answers in").count(), 1, "{said}");
    assert!(
        said.contains("This computer’s connection") && said.contains("60%"),
        "{said}"
    );
    assert!(
        said.contains("iPhone USB") && said.contains("40%"),
        "{said}"
    );
    assert!(!said.contains("brings nothing"), "{said}");
    let idle = networks_words(
        &both,
        &[2_000_000.0, 0.0],
        ["iPhone USB", "Ethernet"],
        [None; 3],
        true,
    )
    .unwrap();
    assert!(idle.contains("brings nothing"), "{idle}");
    let first_only = [connection(600, 0)];
    assert_eq!(
        networks_words(
            &first_only,
            &[1.0],
            ["iPhone USB", "Ethernet"],
            [None; 3],
            true
        ),
        None
    );
    // A third network beside the second, each by its own name and share (gaps row K3).
    let three = [connection(500, 0), connection(300, 1), connection(200, 2)];
    let said = networks_words(
        &three,
        &[1.0e6, 1.0e6, 1.0e6],
        ["iPhone USB", "Ethernet"],
        [None; 3],
        true,
    )
    .unwrap();
    assert!(
        said.contains("iPhone USB") && said.contains("30%"),
        "{said}"
    );
    assert!(said.contains("Ethernet") && said.contains("20%"), "{said}");
}
