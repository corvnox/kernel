// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback wrap flags, FIFO bound, ED3 clear and ordering tests.

use super::fixture::{history_row, term, visible_row};

#[test]
fn scrollback_records_soft_wrap_flags() {
    let mut terminal = term(4, 2, 8);
    terminal.feed_str("abcdef\r\n");
    terminal.feed_str("gh\r\n");

    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 2);
    assert_eq!(history_row(&terminal, 0), "abcd");
    assert_eq!(history_row(&terminal, 1), "ef");
    assert!(screen.scrollback_row_wrapped(0));
    assert!(!screen.scrollback_row_wrapped(1));
    assert_eq!(visible_row(&terminal, 0), "gh");
}

#[test]
fn scrollback_is_bounded_fifo_and_cleared_by_ed3() {
    let mut terminal = term(4, 1, 2);
    terminal.feed_str("a\r\nb\r\nc\r\nd");

    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 2);
    assert_eq!(history_row(&terminal, 0), "b");
    assert_eq!(history_row(&terminal, 1), "c");
    assert_eq!(visible_row(&terminal, 0), "d");
    assert_eq!(screen.scrollback_cell(2, 0), None);

    terminal.feed_str("\x1b[3J");
    assert_eq!(terminal.screen().scrollback_len(), 0);
    assert_eq!(terminal.screen().scrollback_cell(0, 0), None);
    assert_eq!(terminal.screen().scrollback_row_text(0), "");
}

#[test]
fn scrollback_after_scroll_orders_newest_rows_at_end() {
    let mut terminal = term(4, 2, 16);
    for line in ["one", "two", "abc"] {
        terminal.feed_str(line);
        terminal.feed_str("\r\n");
    }
    terminal.feed_str("end");

    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 2);
    assert_eq!(history_row(&terminal, 0), "one");
    assert_eq!(history_row(&terminal, 1), "two");
    assert_eq!(visible_row(&terminal, 0), "abc");
    assert_eq!(visible_row(&terminal, 1), "end");
    assert_eq!(
        screen.scrollback_text_at(screen.scrollback_len() - 1, 0),
        Some("t")
    );
}
