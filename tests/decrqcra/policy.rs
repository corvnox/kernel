// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA policy gating and reply format tests.

use super::fixture::{enabled, query, term};

#[test]
fn policy_off_emits_nothing_even_for_valid_requests() {
    let mut terminal = term(6, 2);
    terminal.feed(b"\x1b[1mA B\x1b[0m");
    assert!(query(&mut terminal, b"\x1b[1;1;1;1;1;1*y").is_empty());
    assert!(query(&mut terminal, b"\x1b[0;0;0;0;0;0*y").is_empty());
    assert!(query(&mut terminal, b"\x1b[1*y").is_empty());
    assert!(query(&mut terminal, b"\x1b[1;1;1;1;1;1$y").is_empty());
    assert!(terminal.take_events().is_empty());
}

#[test]
fn policy_on_basic_ascii_and_reply_format() {
    let mut terminal = enabled(4, 1);
    terminal.feed_str("AB");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FF7D\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[42;0;1;1;1;2*y"),
        vec![b"\x1bP42!~FF7D\x1b\\".to_vec()]
    );
    assert!(terminal.take_events().is_empty());
}
