// SPDX-License-Identifier: GPL-3.0-or-later

//! Reflow terminal, row, wrap-flag and wide-invariant fixtures.

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

pub(super) fn term(cols: usize, rows: usize, scrollback_lines: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback_lines;
    Terminal::new(config)
}

pub(super) fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

pub(super) fn wrap_flags(terminal: &Terminal) -> Vec<bool> {
    (0..terminal.screen().size().rows)
        .map(|row| terminal.screen().row_wrapped(row))
        .collect()
}

pub(super) fn assert_wide_invariants(terminal: &Terminal) {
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
