// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC terminal fixture.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}
