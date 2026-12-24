// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};

fn enabled(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.policy.decrqcra = true;
    Terminal::new(config)
}

fn query(terminal: &mut Terminal, sequence: &[u8]) -> Vec<Vec<u8>> {
    terminal.feed(sequence);
    terminal.take_replies()
}

#[test]
fn wide_cells_count_both_halves_as_escape() {
    let mut terminal = enabled(4, 1);
    terminal.feed_str("中");
    assert_eq!(
        query(&mut terminal, b"\x1b[1;0;0;0;0;0*y"),
        vec![b"\x1bP1!~FFCA\x1b\\".to_vec()]
    );
}

#[test]
fn dec_eight_bit_mapping_and_interned_charsets() {
    let cases: &[(&str, &[u8])] = &[
        ("a", b"\x1bP0!~FF9F\x1b\\"),
        ("é", b"\x1bP0!~FF97\x1b\\"),
        ("\u{00A1}", b"\x1bP0!~FFDF\x1b\\"),
        ("\u{00FF}", b"\x1bP0!~0000\x1b\\"),
        ("\u{0080}", b"\x1bP0!~0000\x1b\\"),
        ("\u{009F}", b"\x1bP0!~FFE1\x1b\\"),
        ("\u{20AC}", b"\x1bP0!~FFE5\x1b\\"),
        ("\u{2500}", b"\x1bP0!~FFE5\x1b\\"),
        ("\u{00A0}", b"\x1bP0!~FFE5\x1b\\"),
        ("\u{1F600}", b"\x1bP0!~FFCA\x1b\\"),
        ("e\u{0301}", b"\x1bP0!~FF9B\x1b\\"),
    ];
    for (text, expected) in cases {
        let mut terminal = enabled(4, 1);
        terminal.feed_str(text);
        assert_eq!(
            query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
            vec![expected.to_vec()],
            "text {text:?}"
        );
    }
    let mut gfx = enabled(4, 1);
    gfx.feed(b"\x1b(0q");
    assert_eq!(
        query(&mut gfx, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FFE5\x1b\\".to_vec()]
    );
}

#[test]
fn alt_screen_and_scrollback_are_not_leaked() {
    let mut terminal = enabled(4, 2);
    terminal.feed_str("main");
    terminal.feed(b"\x1b[?1049h");
    terminal.feed_str("alt");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FEBF\x1b\\".to_vec()]
    );
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(
        query(&mut terminal, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FE5B\x1b\\".to_vec()]
    );

    let mut history = enabled(3, 2);
    history.feed_str("abc\r\ndef\r\nghi");
    assert_eq!(history.screen().scrollback_len(), 1);
    assert_eq!(
        query(&mut history, b"\x1b[0;0;0;0;0;0*y"),
        vec![b"\x1bP0!~FD99\x1b\\".to_vec()]
    );
}

#[test]
fn omitted_and_zero_parameters_use_defaults_and_clamp() {
    let mut terminal = enabled(4, 2);
    terminal.feed_str("A");
    assert_eq!(
        query(&mut terminal, b"\x1b[3*y"),
        vec![b"\x1bP3!~FFBF\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[3;0;0;0;0;0*y"),
        vec![b"\x1bP3!~FFBF\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[3;7;0;0;0;0*y"),
        vec![b"\x1bP3!~FFBF\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[2;4HZ");
    assert_eq!(
        query(&mut terminal, b"\x1b[4;0;99;99;99;99*y"),
        vec![b"\x1bP4!~FFA6\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[5;0;1;1;1;0*y"),
        vec![b"\x1bP5!~FFBF\x1b\\".to_vec()]
    );
}

#[test]
fn origin_mode_offsets_by_both_margins_and_clamps() {
    let mut terminal = enabled(6, 5);
    for (row, col, ch) in [
        (1, 2, 'a'),
        (2, 1, 'b'),
        (2, 2, 'B'),
        (2, 5, 'x'),
        (2, 6, 'E'),
        (3, 3, 'C'),
        (3, 4, 'D'),
        (5, 6, 'Z'),
    ] {
        terminal.feed(format!("\x1b[{row};{col}H{ch}").as_bytes());
    }
    terminal.feed(b"\x1b[2;4r\x1b[?69h\x1b[2;5s\x1b[?6h");

    assert_eq!(
        query(&mut terminal, b"\x1b[7;0;1;1;2;3*y"),
        vec![b"\x1bP7!~FF37\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[8;0;1;1;1;99*y"),
        vec![b"\x1bP8!~FF01\x1b\\".to_vec()]
    );
    assert_eq!(
        query(&mut terminal, b"\x1b[9;0;99;99;99;99*y"),
        vec![b"\x1bP9!~FFA6\x1b\\".to_vec()]
    );

    terminal.feed(b"\x1b[?6l");
    assert_eq!(
        query(&mut terminal, b"\x1b[10;0;1;1;2;4*y"),
        vec![b"\x1bP10!~FEFB\x1b\\".to_vec()]
    );
}
