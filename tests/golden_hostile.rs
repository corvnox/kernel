// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::{CellPos, ColorSpec};

use support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn truncated_utf8_before_escape_is_lossy_and_safe() {
    let config = TerminalConfig::new(4, 2);
    let stream = b"\xe4\xb8\x1b[31mX";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 4,
            rows: 2,
            lines: vec!["\u{FFFD}X".into(), String::new()],
            cursor: CellPos::new(0, 2),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
    let fg = terminal
        .screen()
        .cell(CellPos::new(0, 1))
        .map(|cell| cell.attrs().fg);
    assert_eq!(fg, Some(ColorSpec::Indexed(1)));
}

#[test]
fn malformed_csi_unknown_mode_and_truncated_osc_are_noops() {
    let config = TerminalConfig::new(4, 3);
    let stream = b"\x1b[999;999H\x1b[?99999h\
                   \x1b[999999999999999999999m\x1b]2;unterminated";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 4,
            rows: 3,
            lines: vec![String::new(), String::new(), String::new()],
            cursor: CellPos::new(2, 3),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}

#[test]
fn oversized_osc_and_dcs_payloads_are_discarded() {
    let mut osc_config = TerminalConfig::new(4, 2);
    osc_config.parser_limits.max_osc_bytes = 16;
    let mut osc = Terminal::new(osc_config);
    osc.feed(b"\x1b]52;c;QUFBQUFBQUFBQUFBQUFBQUFBQUFB\x07");
    assert!(osc.take_events().is_empty());
    assert!(osc.take_replies().is_empty());

    let mut dcs = Terminal::new(TerminalConfig::new(8, 2));
    let mut oversized = b"\x1bP+q".to_vec();
    oversized.extend_from_slice(&vec![b'4'; 4097]);
    oversized.extend_from_slice(b"\x1b\\");
    dcs.feed(&oversized);
    assert!(dcs.take_events().is_empty());
    assert!(dcs.take_replies().is_empty());
    assert_eq!(
        snapshot(&mut dcs),
        Snapshot {
            cols: 8,
            rows: 2,
            lines: vec![String::new(), String::new()],
            cursor: CellPos::new(0, 0),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );
}
