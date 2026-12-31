// SPDX-License-Identifier: GPL-3.0-or-later

//! Reflow cap and wide-cell invariant test.

use super::fixture::{assert_wide_invariants, term};

#[test]
fn scrollback_and_reflow_respect_cap_and_wide_invariants() {
    let mut terminal = term(6, 2, 2);
    terminal.feed_str("a中bcd\r\n123456\r\nxy中z");
    assert!(terminal.screen().scrollback_len() <= 2);
    terminal.resize(3, 3);
    assert!(terminal.screen().scrollback_len() <= 2);
    assert_wide_invariants(&terminal);
    terminal.resize(5, 2);
    assert!(terminal.screen().scrollback_len() <= 2);
    assert_wide_invariants(&terminal);
}
