// SPDX-License-Identifier: GPL-3.0-or-later

//! Column rewrapping, zero-scrollback and blank-row reflow tests.

use corvnox_types::CellPos;

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn shrink_columns_rewraps_both_scrollback_and_visible_rows() {
    let mut terminal = term(6, 3, 10);
    terminal.feed_str("abcdefghi\r\njkl\r\nmno");
    assert_eq!(terminal.screen().scrollback_len(), 1);
    assert_eq!(row_text(&terminal, 0), "ghi");
    assert_eq!(row_text(&terminal, 1), "jkl");
    assert_eq!(row_text(&terminal, 2), "mno");

    terminal.resize(4, 4);
    assert_eq!(terminal.screen().scrollback_len(), 1);
    assert_eq!(row_text(&terminal, 0), "efgh");
    assert_eq!(row_text(&terminal, 1), "i");
    assert_eq!(row_text(&terminal, 2), "jkl");
    assert_eq!(row_text(&terminal, 3), "mno");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(3, 3));
}

#[test]
fn zero_scrollback_keeps_only_the_visible_reflowed_rows() {
    let mut terminal = term(4, 2, 0);
    terminal.feed_str("abcdefgh");
    terminal.resize(2, 3);
    assert_eq!(terminal.screen().scrollback_len(), 0);
    assert_eq!(row_text(&terminal, 0), "cd");
    assert_eq!(row_text(&terminal, 1), "ef");
    assert_eq!(row_text(&terminal, 2), "gh");
    assert_eq!(wrap_flags(&terminal), vec![true, true, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
}

#[test]
fn blank_shrink_and_leading_blank_rows_do_not_pad_scrollback() {
    let mut blank = term(5, 8, 10);
    blank.resize(5, 4);
    assert_eq!(blank.screen().scrollback_len(), 0);
    assert_eq!(row_text(&blank, 0), "");

    let mut leading = term(5, 8, 10);
    for _ in 0..7 {
        leading.feed_str("\r\n");
    }
    leading.feed_str("x");
    leading.resize(5, 4);
    assert_eq!(leading.screen().scrollback_len(), 0);
    assert_eq!(row_text(&leading, 0), "");
    assert_eq!(row_text(&leading, 2), "");
    assert_eq!(row_text(&leading, 3), "x");

    let mut top = term(5, 8, 10);
    top.feed_str("hello\r\nworld");
    top.resize(5, 2);
    assert_eq!(top.screen().scrollback_len(), 0);
    assert_eq!(row_text(&top, 0), "hello");
    assert_eq!(row_text(&top, 1), "world");
}
