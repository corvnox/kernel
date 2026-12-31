// SPDX-License-Identifier: GPL-3.0-or-later

//! Printing and wide-glyph behavior at horizontal margins.

use corvnox_kernel::CellWidth;
use corvnox_types::CellPos;

use super::fixtures::{cursor, row, term, width};

#[test]
fn printing_wraps_at_and_from_outside_the_right_margin() {
    let mut terminal = term(8, 3);
    terminal.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;3Habcd");
    assert_eq!(row(&terminal, 0), "  abcd");
    assert_eq!(cursor(&terminal), CellPos::new(0, 5));
    terminal.feed_str("e");
    assert_eq!(row(&terminal, 0), "  abcd");
    assert_eq!(row(&terminal, 1), "  e");
    assert_eq!(cursor(&terminal), CellPos::new(1, 3));

    let mut outside = term(8, 3);
    outside.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;8HXYZ");
    assert_eq!(row(&outside, 0), "       X");
    assert_eq!(row(&outside, 1), "  YZ");
    assert_eq!(cursor(&outside), CellPos::new(1, 4));
}

#[test]
fn wide_at_right_margin_uses_placeholder_and_wraps_to_left_margin() {
    let mut terminal = term(6, 2);
    terminal.feed_str("abcdef\r\nghijkl");
    terminal.feed(b"\x1b[?69h\x1b[1;4s\x1b[1;4H");
    terminal.feed_str("界");
    assert_eq!(row(&terminal, 0), "abc ef");
    assert_eq!(row(&terminal, 1), "界ijkl");
    assert_eq!(width(&terminal, 0, 3), Some(CellWidth::Narrow));
    assert_eq!(width(&terminal, 1, 0), Some(CellWidth::Wide));
    assert_eq!(width(&terminal, 1, 1), Some(CellWidth::Continuation));
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
    assert_eq!(terminal.screen().text_at(CellPos::new(0, 3)), Some(" "));
}

#[test]
fn wide_without_autowrap_at_margin_is_dropped() {
    let mut terminal = term(6, 2);
    terminal.feed_str("abcdef\r\nghijkl");
    terminal.feed(b"\x1b[?69h\x1b[1;4s\x1b[?7l\x1b[1;4H");
    terminal.feed_str("界");
    assert_eq!(row(&terminal, 0), "abcdef");
    assert_eq!(cursor(&terminal), CellPos::new(0, 3));
    terminal.feed_str("Z");
    assert_eq!(row(&terminal, 0), "abcZef");
    assert_eq!(width(&terminal, 0, 3), Some(CellWidth::Narrow));
}
