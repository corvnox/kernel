// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal, row, reply and wide-invariant fixtures.

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn row(terminal: &Terminal, index: usize) -> String {
    terminal.screen().row_text(index).trim_end().to_string()
}

pub(super) fn reqss(terminal: &mut Terminal) -> Vec<Vec<u8>> {
    terminal.feed(b"\x1bP$qs\x1b\\");
    terminal.take_replies()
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
