// SPDX-License-Identifier: GPL-3.0-or-later

//! XTGETTCAP terminal fixture.

use corvnox_kernel::{Terminal, TerminalConfig};

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn xtget(payload: &[u8]) -> Vec<u8> {
    let mut stream = b"\x1bP+q".to_vec();
    stream.extend_from_slice(payload);
    stream.extend_from_slice(b"\x1b\\");
    let mut terminal = term(8, 5);
    terminal.feed(&stream);
    assert!(terminal.take_events().is_empty());
    let replies = terminal.take_replies();
    assert_eq!(replies.len(), 1);
    replies.into_iter().next().unwrap_or_default()
}
