// SPDX-License-Identifier: GPL-3.0-or-later

//! Grow and shrink row reflow scrollback tests.

use corvnox_types::CellPos;

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn grow_pulls_scrollback_back_into_visible_area_and_joins_wrapped_lines() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcde");
    terminal.feed_str("fghij");
    terminal.feed_str("k");
    assert_eq!(row_text(&terminal, 0), "fghij");
    assert_eq!(row_text(&terminal, 1), "k");
    assert_eq!(wrap_flags(&terminal), vec![true, false]);
    assert_eq!(terminal.screen().scrollback_len(), 1);

    terminal.resize(5, 5);
    assert_eq!(terminal.screen().scrollback_len(), 0);
    assert_eq!(row_text(&terminal, 0), "abcde");
    assert_eq!(row_text(&terminal, 1), "fghij");
    assert_eq!(row_text(&terminal, 2), "k");
    assert_eq!(row_text(&terminal, 3), "");
    assert_eq!(row_text(&terminal, 4), "");
    assert_eq!(wrap_flags(&terminal), vec![true, true, false, false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
}

#[test]
fn shrink_rows_spills_top_rows_to_scrollback_and_grow_restores_them() {
    let mut terminal = term(5, 4, 10);
    terminal.feed_str("abcde");
    terminal.feed_str("fgh");
    terminal.resize(5, 1);
    assert_eq!(terminal.screen().scrollback_len(), 1);
    assert_eq!(row_text(&terminal, 0), "fgh");
    assert_eq!(wrap_flags(&terminal), vec![false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 3));

    terminal.resize(5, 4);
    assert_eq!(terminal.screen().scrollback_len(), 0);
    assert_eq!(row_text(&terminal, 0), "abcde");
    assert_eq!(row_text(&terminal, 1), "fgh");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false, false]);
}
