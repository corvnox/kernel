// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvnox_kernel::{CoreEvent, GraphicsEvent, Terminal, TerminalConfig};
use corvnox_types::{AttrFlags, CellPos, ColorSpec, Rgb8};

use support::{ModeSnapshot, Snapshot, assert_chunk_invariant, snapshot};

const PRELUDE: &[u8] = b"a\r\nb\r\nc\r\nd\r\n\x1b[?69h\x1b[2;5s\x1b[2;3r\x1b[?6h\
    \x1b[?7l\x1b[4h\x1b[20h\x1b[?25l\x1b[?1000h\x1b[?2004h\
    \x1b]4;1;#010203\x07\x1b[1;31;44mX";
const QUERIES: &[u8] = b"\x1bP$qr\x1b\\\x1bP$qs\x1b\\";

fn with_reset(reset: &[u8]) -> Vec<u8> {
    let mut stream = PRELUDE.to_vec();
    stream.extend_from_slice(reset);
    stream.extend_from_slice(QUERIES);
    stream
}

fn default_config() -> TerminalConfig {
    let mut config = TerminalConfig::new(8, 3);
    config.scrollback_lines = 10;
    config
}

fn expected_replies() -> Vec<Vec<u8>> {
    vec![b"\x1bP1$r1;3r\x1b\\".to_vec(), b"\x1bP0$r\x1b\\".to_vec()]
}

#[test]
fn ris_resets_screen_scrollback_modes_and_palette() {
    let config = default_config();
    let stream = with_reset(b"\x1bc");
    assert_chunk_invariant(&config, &stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(&stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 3,
            lines: vec![String::new(), String::new(), String::new()],
            cursor: CellPos::new(0, 0),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false, false],
            scrollback_len: 0,
            events: vec![CoreEvent::Graphics(GraphicsEvent::Clear)],
            replies: expected_replies(),
        }
    );
    assert_eq!(terminal.screen().palette_color(1), Rgb8::new(0xcd, 0, 0));
}

#[test]
fn decstr_keeps_content_cursor_scrollback_and_palette_but_resets_modes() {
    let config = default_config();
    let stream = with_reset(b"\x1b[!p");
    assert_chunk_invariant(&config, &stream);

    let mut terminal = Terminal::new(config);
    terminal.feed(&stream);
    assert_eq!(
        snapshot(&mut terminal),
        Snapshot {
            cols: 8,
            rows: 3,
            lines: vec!["c".into(), "dX".into(), String::new()],
            cursor: CellPos::new(1, 2),
            modes: ModeSnapshot::default(),
            wrapped: vec![false, false, false],
            scrollback_len: 2,
            events: vec![],
            replies: expected_replies(),
        }
    );
    assert_eq!(terminal.screen().palette_color(1), Rgb8::new(1, 2, 3));
    let attrs = terminal
        .screen()
        .cell(CellPos::new(1, 1))
        .map(|cell| cell.attrs())
        .unwrap_or_default();
    assert!(attrs.flags.contains(AttrFlags::BOLD));
    assert_eq!(attrs.fg, ColorSpec::Indexed(1));
    assert_eq!(attrs.bg, ColorSpec::Indexed(4));
}
