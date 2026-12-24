// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = 2;
    Terminal::new(config)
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
                    let prev = if col == 0 {
                        None
                    } else {
                        terminal
                            .screen()
                            .cell(CellPos::new(row, col - 1))
                            .map(Cell::width)
                    };
                    assert_eq!(prev, Some(CellWidth::Wide));
                }
                CellWidth::Narrow => {}
            }
        }
    }
}

#[test]
fn insert_delete_and_resize_preserve_wide_invariants() {
    let mut terminal = term(6, 2);
    terminal.feed_str("中");
    terminal.feed(b"\x1b[1;2H\x1b[@");
    assert_wide_invariants(&terminal);
    terminal.feed(b"\x1b[1;2H\x1b[P");
    assert_wide_invariants(&terminal);

    let mut insert_mode = term(6, 2);
    insert_mode.feed_str("中");
    insert_mode.feed(b"\x1b[1;2H\x1b[4hX");
    assert_wide_invariants(&insert_mode);

    let mut boundary = term(3, 1);
    boundary.feed_str("a中");
    boundary.resize(2, 1);
    assert_wide_invariants(&boundary);
}

#[test]
fn join_at_last_column_does_not_create_orphan_wide() {
    let mut terminal = term(4, 2);
    terminal.feed_str("abcd");
    terminal.feed_str("\u{FE0F}");
    assert_wide_invariants(&terminal);
    let last = terminal
        .screen()
        .cell(CellPos::new(0, 3))
        .expect("last cell");
    assert_eq!(last.width(), CellWidth::Narrow);
}
