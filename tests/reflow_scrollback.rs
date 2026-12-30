// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize, scrollback_lines: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback_lines;
    Terminal::new(config)
}

fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

fn wrap_flags(terminal: &Terminal) -> Vec<bool> {
    (0..terminal.screen().size().rows)
        .map(|row| terminal.screen().row_wrapped(row))
        .collect()
}

fn assert_wide_invariants(terminal: &Terminal) {
    let size = terminal.screen().size();
    for row in 0..size.rows {
        for col in 0..size.cols {
            let Some(cell) = terminal.screen().cell(CellPos::new(row, col)) else {
                continue;
            };
            match cell.width() {
                CellWidth::Wide => {
                    let next = terminal
                        .screen()
                        .cell(CellPos::new(row, col + 1))
                        .map(Cell::width);
                    assert_eq!(next, Some(CellWidth::Continuation));
                }
                CellWidth::Continuation => {
                    let prev = col.checked_sub(1).and_then(|prev| {
                        terminal
                            .screen()
                            .cell(CellPos::new(row, prev))
                            .map(Cell::width)
                    });
                    assert_eq!(prev, Some(CellWidth::Wide));
                }
                CellWidth::Narrow => {}
            }
        }
    }
}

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

#[test]
fn scrollback_and_reflow_respect_cap_and_wide_invariants() {
    let mut terminal = term(6, 2, 2);
    terminal.feed_str("a中bcd\r\n123456\r\nxy中z");
    assert!(terminal.screen().scrollback_len() <= 2);
    terminal.resize(3, 3);
    assert!(terminal.screen().scrollback_len() <= 2);
    assert_wide_invariants(&terminal);
    terminal.resize(5, 2);
    assert!(terminal.screen().scrollback_len() <= 2);
    assert_wide_invariants(&terminal);
}
