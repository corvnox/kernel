// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, CellPos, ColorSpec, Rgb8, UnderlineStyle};

use support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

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

#[test]
fn decrqcra_off_emits_nothing_and_on_negates_sum() {
    let off_config = TerminalConfig::new(8, 2);
    let off_stream = b"\x1b[1;31mA B\x1b[0m\x1b[1;1;1;1;1;1*y\x1b[0;0;0;0;0;0*y";
    assert_chunk_invariant(&off_config, off_stream);
    let mut off = Terminal::new(off_config);
    off.feed(off_stream);
    assert_eq!(
        snapshot(&mut off),
        Snapshot {
            cols: 8,
            rows: 2,
            lines: vec!["A B".into(), String::new()],
            cursor: CellPos::new(0, 3),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![],
        }
    );

    let mut on_config = TerminalConfig::new(4, 1);
    on_config.policy.decrqcra = true;
    let on_stream = b"AB\x1b[42;0;0;0;0;0*y";
    assert_chunk_invariant(&on_config, on_stream);
    let mut on = Terminal::new(on_config);
    on.feed(on_stream);
    assert_eq!(
        snapshot(&mut on),
        Snapshot {
            cols: 4,
            rows: 1,
            lines: vec!["AB".into()],
            cursor: CellPos::new(0, 2),
            modes: ModeSnapshot::default(),
            wrapped: vec![false],
            scrollback_len: 0,
            events: vec![],
            replies: vec![b"\x1bP42!~FF7D\x1b\\".to_vec()],
        }
    );
}
