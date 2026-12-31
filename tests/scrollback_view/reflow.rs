// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback accessor behavior across resize and reflow.

use corvnox_types::ColorSpec;

use super::fixture::{history_row, term, visible_row};

#[test]
fn scrollback_accessors_follow_resize_and_reflow() {
    let mut terminal = term(6, 3, 10);
    terminal.feed_str("\x1b[31mabcdefghi\x1b[0m\r\njkl\r\nmno");

    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 1);
    assert_eq!(history_row(&terminal, 0), "abcdef");
    assert!(screen.scrollback_row_wrapped(0));
    assert_eq!(
        screen.scrollback_cell(0, 5).map(|cell| cell.attrs().fg),
        Some(ColorSpec::Indexed(1))
    );

    terminal.resize(4, 4);
    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 1);
    assert_eq!(history_row(&terminal, 0), "abcd");
    assert!(screen.scrollback_row_wrapped(0));
    let cell = screen.scrollback_cell(0, 3).expect("reflowed cell");
    assert_eq!(cell.attrs().fg, ColorSpec::Indexed(1));
    assert_eq!(screen.scrollback_text_at(0, 3), Some("d"));
    assert_eq!(visible_row(&terminal, 0), "efgh");
    assert_eq!(visible_row(&terminal, 1), "i");
    assert_eq!(visible_row(&terminal, 2), "jkl");
    assert_eq!(visible_row(&terminal, 3), "mno");

    terminal.resize(4, 6);
    assert_eq!(terminal.screen().scrollback_len(), 0);
    assert_eq!(terminal.screen().scrollback_cell(0, 0), None);
    assert_eq!(visible_row(&terminal, 0), "abcd");
    assert_eq!(
        terminal
            .screen()
            .cell(corvnox_types::CellPos::new(0, 0))
            .map(|cell| cell.attrs().fg),
        Some(ColorSpec::Indexed(1))
    );
}
