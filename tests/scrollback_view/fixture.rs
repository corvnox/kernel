// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollback terminal and row-text fixtures.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn term(cols: usize, rows: usize, scrollback_lines: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback_lines;
    Terminal::new(config)
}

pub(super) fn visible_row(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

pub(super) fn history_row(terminal: &Terminal, row: usize) -> String {
    terminal
        .screen()
        .scrollback_row_text(row)
        .trim_end()
        .to_string()
}
