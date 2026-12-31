// SPDX-License-Identifier: GPL-3.0-or-later

//! Insert/delete/erase and scroll-margin scrollback cap tests.

use corvnox_types::{CellPos, ColorSpec};

use super::fixture::{row_text, term};

#[test]
fn erase_insert_delete_and_bce() {
    let mut terminal = term(8, 2);
    terminal.feed_str("abcdef");
    terminal.feed(b"\x1b[1;3H\x1b[2@"); // insert 2 blanks at col 3
    assert_eq!(row_text(&terminal, 0), "ab  cdef");
    terminal.feed(b"\x1b[1;3H\x1b[2P"); // delete 2 blanks
    assert_eq!(row_text(&terminal, 0), "abcdef");
    terminal.feed(b"\x1b[1;3H\x1b[K"); // erase to right
    assert_eq!(row_text(&terminal, 0), "ab");
    terminal.feed(b"\x1b[1;1H\x1b[2J"); // erase all
    assert_eq!(row_text(&terminal, 0), "");
    terminal.feed(b"\x1b[44mX\x1b[K");
    let cell = terminal.screen().cell(CellPos::new(0, 1)).expect("cell");
    assert_eq!(cell.attrs().bg, ColorSpec::Indexed(4));
}

#[test]
fn scroll_margins_and_scrollback_cap() {
    let mut terminal = term(4, 3);
    terminal.feed(b"\x1b[2J");
    terminal.feed_str("r0\r\nr1\r\nr2\r\nr3\r\nr4");
    assert!(terminal.screen().scrollback_len() <= 2);
    assert_eq!(row_text(&terminal, 2), "r4");
    let mut region = term(4, 3);
    region.feed_str("a\r\nb\r\nc");
    region.feed(b"\x1b[2;3r"); // margins rows 2..3
    region.feed(b"\x1b[3;1H"); // row 3
    region.feed_str("\nX");
    assert_eq!(row_text(&region, 0), "a");
    assert_eq!(row_text(&region, 1), "c");
    assert_eq!(row_text(&region, 2), "X");
}
