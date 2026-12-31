// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA terminal and query fixtures.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn enabled(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.policy.decrqcra = true;
    Terminal::new(config)
}

pub(super) fn query(terminal: &mut Terminal, sequence: &[u8]) -> Vec<Vec<u8>> {
    terminal.feed(sequence);
    terminal.take_replies()
}
