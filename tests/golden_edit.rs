// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::CellPos;

use support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn tabs_insert_delete_and_erase_snapshot() {
    let config = TerminalConfig::new(8, 3);
    let stream =
        b"\x1b[1;1H\tX\r\nabcdef\x1b[2;3H\x1b[2@\x1b[2P\x1b[2;4H\x1b[K\x1b[2;1H\x1b[2X";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 3,
            lines: vec!["       X".into(), "  c".into(), String::new()],
            cursor: CellPos::new(1, 0),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}

#[test]
fn line_feeds_scroll_into_bounded_scrollback_snapshot() {
    let mut config = TerminalConfig::new(4, 3);
    config.scrollback_lines = 2;
    let stream = b"a\r\nb\r\nc\r\nd\r\ne\r\nf";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 4,
            rows: 3,
            lines: vec!["d".into(), "e".into(), "f".into()],
            cursor: CellPos::new(2, 1),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false, false],
            scrollback_len: 2,
            events: vec![],
            replies: vec![],
        }
    );
}
