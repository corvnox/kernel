// SPDX-License-Identifier: GPL-3.0-or-later

//! Wrap-link, pending-wrap and margin resize tests.

use corvnox_types::CellPos;

use super::fixture::{row_text, term, wrap_flags};

#[test]
fn scroll_down_breaks_wrap_link_at_region_bottom_and_cursor_clamps() {
    let mut terminal = term(5, 2, 10);
    terminal.feed_str("abcdef");
    assert_eq!(wrap_flags(&terminal), vec![true, false]);
    terminal.feed(b"\x1b[1;1H\x1bM");
    assert_eq!(row_text(&terminal, 0), "");
    assert_eq!(row_text(&terminal, 1), "abcde");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);

    let mut clamped = term(4, 4, 10);
    clamped.feed(b"\x1b[4;4H");
    clamped.resize(2, 2);
    assert_eq!(clamped.screen().cursor(), CellPos::new(1, 0));
}

#[test]
fn pending_wrap_is_kept_when_shrunk_row_still_fills_the_width() {
    let mut terminal = term(6, 2, 10);
    terminal.feed_str("abcdef");
    terminal.resize(3, 3);
    assert_eq!(row_text(&terminal, 0), "abc");
    assert_eq!(row_text(&terminal, 1), "def");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 2));
    terminal.feed_str("g");
    assert_eq!(row_text(&terminal, 2), "g");
    assert_eq!(wrap_flags(&terminal), vec![true, true, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
}

#[test]
fn horizontal_margin_wraps_set_flags_and_crop_resize_preserves_them() {
    let mut terminal = term(8, 3, 10);
    terminal.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;3Habcdefgh");
    assert_eq!(row_text(&terminal, 0), "  abcd");
    assert_eq!(row_text(&terminal, 1), "  efgh");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);

    terminal.resize(7, 3);
    assert_eq!(row_text(&terminal, 0), "  abcd");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);
}
