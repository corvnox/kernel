// SPDX-License-Identifier: GPL-3.0-or-later

#![no_main]

use libfuzzer_sys::fuzz_target;

use corvnox_kernel::{Terminal, TerminalConfig};

fuzz_target!(|data: &[u8]| {
    let Some((&head, rest)) = data.split_first() else {
        return;
    };
    let cols = usize::from(head & 0x3f).max(1);
    let rows = usize::from((head >> 6) & 0x0f).max(1) + 1;
    let mut terminal = Terminal::new(TerminalConfig::new(cols, rows));
    terminal.feed(rest);
    let _ = terminal.take_events();
    let _ = terminal.take_replies();
    if rest.len() > 2 {
        terminal.resize(cols.saturating_add(usize::from(rest[0] & 0x1f)), rows);
        let _ = terminal.screen().row_text(0);
    }
});
