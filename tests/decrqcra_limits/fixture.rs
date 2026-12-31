// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA terminal, query and request-burst fixtures.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn enabled(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.policy.decrqcra = true;
    Terminal::new(config)
}

pub(super) fn query(terminal: &mut Terminal, sequence: &[u8]) -> Vec<Vec<u8>> {
    terminal.feed(sequence);
    terminal.take_replies()
}

pub(super) fn burst(count: usize) -> Vec<u8> {
    b"\x1b[1*y".repeat(count)
}
