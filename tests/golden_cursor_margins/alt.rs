// SPDX-License-Identifier: GPL-3.0-or-later

//! Alternate screen enter/exit snapshot test.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use crate::support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn alt_screen_enter_and_exit_preserves_primary_screen() {
    let config = TerminalConfig::new(6, 2);
    let stream = b"main\x1b[2;3H\x1b[?1049h\x1b[HALT\x1b[?1049l";
    assert_chunk_invariant(&config, stream);

    let mut prefix = Terminal::new(config.clone());
    prefix.feed(b"main\x1b[2;3H\x1b[?1049h\x1b[HALT");
    assert!(prefix.screen().alt_active());
    assert_eq!(prefix.screen().row_text(0).trim_end(), "ALT");

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    assert!(!terminal.screen().alt_active());
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 6,
            rows: 2,
            lines: vec!["main".into(), String::new()],
            cursor: CellPos::new(1, 2),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}
