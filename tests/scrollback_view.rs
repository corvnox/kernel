// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only scrollback accessors: text, attrs, width, wrap and bounds.

use corvnox_kernel::{CellWidth, Terminal, TerminalConfig};
use corvnox_types::{Attrs, ColorSpec};

fn term(cols: usize, rows: usize, scrollback_lines: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback_lines;
    Terminal::new(config)
}

fn visible_row(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

fn history_row(terminal: &Terminal, row: usize) -> String {
    terminal
        .screen()
        .scrollback_row_text(row)
        .trim_end()
        .to_string()
}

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

#[test]
fn scrollback_preserves_wide_leader_continuation_and_attrs() {
    let mut terminal = term(5, 2, 8);
    terminal.feed_str("\x1b[42ma中b\x1b[0m\r\nxy\r\n");

    let screen = terminal.screen();
    assert_eq!(screen.scrollback_len(), 1);
    let leader = screen.scrollback_cell(0, 1).expect("wide leader");
    let continuation = screen.scrollback_cell(0, 2).expect("continuation");
    assert_eq!(leader.width(), CellWidth::Wide);
    assert_eq!(continuation.width(), CellWidth::Continuation);
    assert_eq!(leader.attrs().bg, ColorSpec::Indexed(2));
    assert_eq!(continuation.attrs().bg, ColorSpec::Indexed(2));
    assert_eq!(screen.scrollback_text_at(0, 1), Some("中"));
    assert_eq!(screen.scrollback_text_at(0, 2), None);
    assert_eq!(screen.scrollback_row_text(0), "a中b ");
}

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
