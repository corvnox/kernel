// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal, row, cursor, reply and width fixtures.

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn row(terminal: &Terminal, index: usize) -> String {
    terminal.screen().row_text(index).trim_end().to_string()
}

pub(super) fn cursor(terminal: &Terminal) -> CellPos {
    terminal.screen().cursor()
}

pub(super) fn reqss(terminal: &mut Terminal) -> Vec<Vec<u8>> {
    terminal.feed(b"\x1bP$qs\x1b\\");
    terminal.take_replies()
}

pub(super) fn width(terminal: &Terminal, row: usize, col: usize) -> Option<CellWidth> {
    terminal
        .screen()
        .cell(CellPos::new(row, col))
        .map(Cell::width)
}
