// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::TerminalConfig;
use corvnox_types::CellPos;

use support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn utf8_combining_and_wide_soft_wrap_snapshot() {
    let config = TerminalConfig::new(4, 3);
    let stream = "aé中e\u{0301}b".as_bytes();
    assert_chunk_invariant(&config, stream);

    let mut terminal = corvnox_kernel::Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 4,
            rows: 3,
            lines: vec!["aé中".into(), "e\u{0301}b".into(), String::new()],
            cursor: CellPos::new(1, 2),
            modes: ModeSnapshot::default(),
            wrapped: vec![true, false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}

#[test]
fn hard_newlines_leave_cursor_column_and_wrap_snapshot() {
    let config = TerminalConfig::new(4, 3);
    let stream = b"ab\ncd\r\nx";
    assert_chunk_invariant(&config, stream);

    let mut terminal = corvnox_kernel::Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 4,
            rows: 3,
            lines: vec!["ab".into(), "  cd".into(), "x".into()],
            cursor: CellPos::new(2, 1),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}

#[test]
fn autowrap_off_overwrites_last_column_snapshot() {
    let config = TerminalConfig::new(4, 2);
    let stream = b"\x1b[?7labcde";
    assert_chunk_invariant(&config, stream);

    let mut terminal = corvnox_kernel::Terminal::new(config);
    terminal.feed(stream);
    let modes = ModeSnapshot {
        auto_wrap: false,
        ..ModeSnapshot::default()
    };
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 4,
            rows: 2,
            lines: vec!["abce".into(), String::new()],
            cursor: CellPos::new(0, 3),
            modes,
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}
