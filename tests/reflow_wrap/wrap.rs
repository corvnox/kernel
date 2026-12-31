// SPDX-License-Identifier: GPL-3.0-or-later

//! Reflow grow/shrink, pending wrap and autowrap-off tests.

use corvnox_types::CellPos;

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn reflow_grows_and_shrinks_and_preserves_pending_wrap() {
    let mut terminal = term(5, 3, 10);
    terminal.feed_str("abcdefghij");
    assert_eq!(row_text(&terminal, 0), "abcde");
    assert_eq!(row_text(&terminal, 1), "fghij");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);

    terminal.resize(10, 3);
    assert_eq!(row_text(&terminal, 0), "abcdefghij");
    assert_eq!(wrap_flags(&terminal), vec![false, false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 9));

    terminal.feed_str("k");
    assert_eq!(row_text(&terminal, 0), "abcdefghij");
    assert_eq!(row_text(&terminal, 1), "k");
    assert!(terminal.screen().row_wrapped(0));

    terminal.resize(5, 3);
    assert_eq!(row_text(&terminal, 0), "abcde");
    assert_eq!(row_text(&terminal, 1), "fghij");
    assert_eq!(row_text(&terminal, 2), "k");
    assert_eq!(wrap_flags(&terminal), vec![true, true, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
}

#[test]
fn autowrap_off_overwrites_last_column_without_setting_wrap_flag() {
    let mut terminal = term(4, 2, 10);
    terminal.feed(b"\x1b[?7l");
    terminal.feed_str("abcde");
    assert_eq!(row_text(&terminal, 0), "abce");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 3));
}
