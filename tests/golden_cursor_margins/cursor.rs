// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor save/restore and origin mode snapshot tests.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, CellPos, ColorSpec};

use crate::support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn cursor_save_and_restore_restores_position_attributes_and_mode() {
    let config = TerminalConfig::new(6, 4);
    let stream = b"\x1b[?7l\x1b[2;3H\x1b[1;31m\x1b7\x1b[?7h\x1b[0m\x1b[4;1H\x1b8X";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let modes = ModeSnapshot {
        auto_wrap: false,
        ..ModeSnapshot::default()
    };
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 6,
            rows: 4,
            lines: vec![String::new(), "  X".into(), String::new(), String::new(),],
            cursor: CellPos::new(1, 3),
            modes,
            wrapped: vec![false; 4],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
    let attrs = terminal
        .screen()
        .cell(CellPos::new(1, 2))
        .map(|cell| cell.attrs())
        .unwrap_or_default();
    assert!(attrs.flags.contains(AttrFlags::BOLD));
    assert_eq!(attrs.fg, ColorSpec::Indexed(1));
}

#[test]
fn origin_mode_addresses_inside_decstbm_region() {
    let config = TerminalConfig::new(8, 5);
    let stream = b"\x1b[2;4r\x1b[?6h\x1b[1;1H\x1b[2;3HX";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let modes = ModeSnapshot {
        origin_mode: true,
        ..ModeSnapshot::default()
    };
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 5,
            lines: vec![
                String::new(),
                String::new(),
                "  X".into(),
                String::new(),
                String::new(),
            ],
            cursor: CellPos::new(2, 3),
            modes,
            wrapped: vec![false; 5],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}
