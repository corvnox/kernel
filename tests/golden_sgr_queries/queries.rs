// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQSS margin/cursor-style and XTGETTCAP snapshot tests.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use crate::support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn decrqss_margins_and_cursor_style_snapshot() {
    let config = TerminalConfig::new(8, 6);
    let stream = b"\x1b[2;4r\x1bP$qr\x1b\\\x1b[5 q\x1bP$q q\x1b\\\
                   \x1b[?69h\x1b[2;6s\x1bP$qs\x1b\\\x1b[?69l\x1bP$qs\x1b\\";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let modes = ModeSnapshot {
        cursor_style: 5,
        ..ModeSnapshot::default()
    };
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 6,
            lines: vec![String::new(); 6],
            cursor: CellPos::new(0, 0),
            modes,
            wrapped: vec![false; 6],
            scrollback_len: 0,
            events: vec![],
            replies: vec![
                b"\x1bP1$r2;4r\x1b\\".to_vec(),
                b"\x1bP1$r5 q\x1b\\".to_vec(),
                b"\x1bP1$r2;6s\x1b\\".to_vec(),
                b"\x1bP0$r\x1b\\".to_vec(),
            ],
        }
    );
}

#[test]
fn xtgettcap_known_unknown_and_malformed_snapshot() {
    let config = TerminalConfig::new(8, 2);
    let stream = b"\x1bP+q544E;436F;5463\x1b\\\x1bP+q5858\x1b\\\x1bP+q5\x1b\\";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 2,
            lines: vec![String::new(), String::new()],
            cursor: CellPos::new(0, 0),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![
                b"\x1bP1+r544E=636F72766E6F78;436F=323536;5463\x1b\\".to_vec(),
                b"\x1bP0+r\x1b\\".to_vec(),
                b"\x1bP0+r\x1b\\".to_vec(),
            ],
        }
    );
}
