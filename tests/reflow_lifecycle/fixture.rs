// SPDX-License-Identifier: GPL-3.0-or-later

//! Reflow terminal, row and wrap-flag fixtures.

use corvnox_kernel::{Terminal, TerminalConfig};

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
