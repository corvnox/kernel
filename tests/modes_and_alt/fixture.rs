// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal and row-text fixtures.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}
