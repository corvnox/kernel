// SPDX-License-Identifier: GPL-3.0-or-later

//! Character and line editing within horizontal margins.

use corvnox_types::CellPos;

use super::fixtures::{row, term};

#[test]
fn ich_and_dch_respect_horizontal_margins_and_cursor_gate() {
    let mut insert = term(8, 1);
    insert.feed_str("abcdefgh");
    insert.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;5H\x1b[2@");
    assert_eq!(row(&insert, 0), "abcd  gh");
    assert_eq!(insert.screen().cursor(), CellPos::new(0, 4));

    let mut delete = term(8, 1);
    delete.feed_str("abcdefgh");
    delete.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;3H\x1b[2P");
    assert_eq!(row(&delete, 0), "abef  gh");

    let mut outside = term(8, 1);
    outside.feed_str("abcdefgh");
    outside.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;2H\x1b[2@\x1b[1;8H\x1b[2P");
    assert_eq!(row(&outside, 0), "abcdefgh");
}

#[test]
fn insert_lines_and_delete_lines_scroll_only_the_margin_rectangle() {
    let mut terminal = term(6, 3);
    terminal.feed_str("ABCDEF\r\nGHIJKL\r\nMNOPQR");
    terminal.feed(b"\x1b[?69h\x1b[2;4s\x1b[2;3H");

    terminal.feed(b"\x1b[L");
    assert_eq!(row(&terminal, 0), "ABCDEF");
    assert_eq!(row(&terminal, 1), "G   KL");
    assert_eq!(row(&terminal, 2), "MHIJQR");

    terminal.feed(b"\x1b[M");
    assert_eq!(row(&terminal, 1), "GHIJKL");
    assert_eq!(row(&terminal, 2), "M   QR");

    terminal.feed(b"\x1b[1;1H\x1b[L\x1b[M");
    assert_eq!(row(&terminal, 0), "ABCDEF");
    assert_eq!(row(&terminal, 1), "GHIJKL");
    assert_eq!(row(&terminal, 2), "M   QR");
}

#[test]
fn su_and_sd_scroll_rectangles_without_scrollback() {
    let mut terminal = term(6, 2);
    terminal.feed_str("abcdef\r\nghijkl");
    terminal.feed(b"\x1b[?69h\x1b[2;5s\x1b[1;1H");

    terminal.feed(b"\x1b[S");
    assert_eq!(row(&terminal, 0), "ahijkf");
    assert_eq!(row(&terminal, 1), "g    l");
    assert_eq!(terminal.screen().scrollback_len(), 0);

    terminal.feed(b"\x1b[T");
    assert_eq!(row(&terminal, 0), "a    f");
    assert_eq!(row(&terminal, 1), "ghijkl");
    assert_eq!(terminal.screen().scrollback_len(), 0);
}
