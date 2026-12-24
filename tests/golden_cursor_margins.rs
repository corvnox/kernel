// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, CellPos, ColorSpec};

use support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn cursor_save_and_restore_restores_position_attributes_and_mode() {
    let config = TerminalConfig::new(6, 4);
    let stream = b"\x1b[?7l\x1b[2;3H\x1b[1;31m\x1b7\x1b[?7h\x1b[0m\x1b[4;1H\x1b8X";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let mut modes = ModeSnapshot::default();
    modes.auto_wrap = false;
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 6,
            rows: 4,
            lines: vec![
                String::new(),
                "  X".into(),
                String::new(),
                String::new(),
            ],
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
    let mut modes = ModeSnapshot::default();
    modes.origin_mode = true;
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

#[test]
fn decslrm_wraps_and_scrolls_only_inside_horizontal_margins() {
    let config = TerminalConfig::new(6, 3);
    let stream = b"\x1b[?69h\x1b[2;5s\x1b[1;2Habcdefghijklm";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let mut modes = ModeSnapshot::default();
    modes.left_right_margin = true;
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 6,
            rows: 3,
            lines: vec![" efgh".into(), " ijkl".into(), " m".into()],
            cursor: CellPos::new(2, 2),
            modes,
            wrapped: vec![true, true, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}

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
