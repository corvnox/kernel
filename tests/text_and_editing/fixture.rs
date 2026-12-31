// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal and row-text fixtures with bounded scrollback.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = 2;
    Terminal::new(config)
}

pub(super) fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}
