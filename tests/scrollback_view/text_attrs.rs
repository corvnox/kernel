// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback text, attribute and bounds accessor test.

use corvnox_kernel::CellWidth;
use corvnox_types::{Attrs, ColorSpec};

use super::fixture::{term, visible_row};

#[test]
fn scrollback_exposes_text_attrs_blanks_and_bounds() {
    let mut terminal = term(5, 2, 8);
    terminal.feed_str("ab\r\n");
    terminal.feed_str("\x1b[31mcde\x1b[0m\r\n");
    terminal.feed_str("\x1b[44mfgh\x1b[0m\r\n");
    terminal.feed_str("xy");

    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 2);
    assert_eq!(visible_row(&terminal, 0), "fgh");
    assert_eq!(visible_row(&terminal, 1), "xy");

    assert_eq!(screen.scrollback_row_text(0), "ab   ");
    assert_eq!(screen.scrollback_row_text(1), "cde  ");
    assert_eq!(screen.scrollback_text_at(0, 0), Some("a"));
    assert_eq!(screen.scrollback_text_at(0, 1), Some("b"));
    assert_eq!(screen.scrollback_text_at(0, 2), None);
    assert_eq!(screen.scrollback_text_at(1, 0), Some("c"));

    let red = screen.scrollback_cell(1, 0).expect("styled cell");
    assert_eq!(red.width(), CellWidth::Narrow);
    assert_eq!(red.attrs().fg, ColorSpec::Indexed(1));
    assert_eq!(red.attrs().bg, ColorSpec::default());

    let blank = screen.scrollback_cell(0, 2).expect("blank cell");
    assert!(blank.is_blank());
    assert_eq!(blank.attrs(), Attrs::default());
    assert_eq!(
        screen.scrollback_cell(0, 0).map(|cell| cell.is_blank()),
        Some(false)
    );

    assert_eq!(screen.scrollback_cell(2, 0), None);
    assert_eq!(screen.scrollback_cell(0, 5), None);
    assert_eq!(screen.scrollback_text_at(2, 0), None);
    assert_eq!(screen.scrollback_text_at(0, 5), None);
    assert!(!screen.scrollback_row_wrapped(0));
    assert!(!screen.scrollback_row_wrapped(2));
    assert_eq!(screen.scrollback_row_text(2), "");
}
