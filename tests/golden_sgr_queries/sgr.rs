// SPDX-License-Identifier: GPL-3.0-or-later

//! SGR attributes and canonical DECRQSS snapshot test.

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, CellPos, ColorSpec, Rgb8, UnderlineStyle};

use crate::support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

#[test]
fn sgr_attributes_and_canonical_decrqss_snapshot() {
    let config = TerminalConfig::new(8, 2);
    let stream = b"\x1b[1;2;3;4:3;5;7;8;9;53;31;44mX\x1bP$qm\x1b\\\
                   \x1b[0;4:5;38;2;10;20;30;48;2;1;2;3;58;2;4;5;6mY\x1bP$qm\x1b\\\
                   \x1b[0;32;101mZ\x1bP$qm\x1b\\";
    assert_chunk_invariant(&config, stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(stream);
    let expected_replies = vec![
        b"\x1bP1$r1;2;3;4:3;5;7;8;9;53;31;44m\x1b\\".to_vec(),
        b"\x1bP1$r4:5;38:2::10:20:30;48:2::1:2:3;58:2::4:5:6m\x1b\\".to_vec(),
        b"\x1bP1$r32;101m\x1b\\".to_vec(),
    ];
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 2,
            lines: vec!["XYZ".into(), String::new()],
            cursor: CellPos::new(0, 3),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: expected_replies,
        }
    );
    let x = terminal
        .screen()
        .cell(CellPos::new(0, 0))
        .map(|cell| cell.attrs());
    let x = x.unwrap_or_default();
    assert!(x.flags.contains(AttrFlags::BOLD));
    assert!(x.flags.contains(AttrFlags::OVERLINE));
    assert_eq!(x.underline, UnderlineStyle::Curly);
    assert_eq!(x.fg, ColorSpec::Indexed(1));
    assert_eq!(x.bg, ColorSpec::Indexed(4));
    let y = terminal
        .screen()
        .cell(CellPos::new(0, 1))
        .map(|cell| cell.attrs());
    assert_eq!(
        y.map(|attrs| attrs.underline_color),
        Some(Some(ColorSpec::Rgb(Rgb8::new(4, 5, 6))))
    );
}
