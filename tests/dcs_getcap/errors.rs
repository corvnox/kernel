// SPDX-License-Identifier: GPL-3.0-or-later

//! XTGETTCAP error, burst cap and capture bound tests.

use super::fixture::{term, xtget};

#[test]
fn xtgettcap_unknown_malformed_and_empty_fail() {
    let fail = b"\x1bP0+r\x1b\\".to_vec();
    assert_eq!(xtget(b"5858"), fail);
    assert_eq!(
        xtget(b"544E;5858"),
        b"\x1bP0+r544E=636F72766E6F78\x1b\\".to_vec()
    );
    assert_eq!(xtget(b"5"), fail);
    assert_eq!(xtget(b"ZZ"), fail);
    assert_eq!(xtget(b""), fail);
    assert_eq!(
        xtget(b"544E;5"),
        b"\x1bP0+r544E=636F72766E6F78\x1b\\".to_vec()
    );
}

#[test]
fn xtgettcap_burst_is_capped_per_feed() {
    let mut terminal = term(8, 2);
    let mut burst = Vec::new();
    for _ in 0..100 {
        burst.extend_from_slice(b"\x1bP+q5463\x1b\\");
    }
    terminal.feed(&burst);
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 32);
    assert!(replies.iter().all(|reply| reply == b"\x1bP1+r5463\x1b\\"));
    assert!(terminal.take_events().is_empty());
}

#[test]
fn xtgettcap_query_capture_is_bounded() {
    let mut terminal = term(8, 2);
    let mut oversized = b"\x1bP+q".to_vec();
    oversized.extend_from_slice(&vec![b'4'; 4097]);
    oversized.extend_from_slice(b"\x1b\\");
    terminal.feed(&oversized);
    assert!(terminal.take_replies().is_empty());

    let mut exact = b"\x1bP+q".to_vec();
    exact.extend_from_slice(&vec![b'4'; 4096]);
    exact.extend_from_slice(b"\x1b\\");
    terminal.feed(&exact);
    let replies = terminal.take_replies();
    assert_eq!(replies, vec![b"\x1bP0+r\x1b\\".to_vec()]);
}
