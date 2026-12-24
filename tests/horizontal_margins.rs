// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn row(terminal: &Terminal, index: usize) -> String {
    terminal.screen().row_text(index).trim_end().to_string()
}

fn cursor(terminal: &Terminal) -> CellPos {
    terminal.screen().cursor()
}

fn reqss(terminal: &mut Terminal) -> Vec<Vec<u8>> {
    terminal.feed(b"\x1bP$qs\x1b\\");
    terminal.take_replies()
}

fn width(terminal: &Terminal, row: usize, col: usize) -> Option<CellWidth> {
    terminal
        .screen()
        .cell(CellPos::new(row, col))
        .map(Cell::width)
}

#[test]
fn mode_gating_margins_and_decrqss() {
    let mut terminal = term(8, 3);
    terminal.feed(b"\x1b[2;2H\x1b[2;4s\x1b[1;1H\x1b[u");
    assert_eq!(cursor(&terminal), CellPos::new(1, 1));

    terminal.feed(b"\x1b[?69h\x1b[?69$p");
    assert!(terminal.modes().left_right_margin());
    assert_eq!(terminal.take_replies(), vec![b"\x1b[?69;1$y".to_vec()]);

    terminal.feed(b"\x1b[3;5H\x1b[2;2s\x1b[9;3s\x1b[0;1s");
    assert_eq!(cursor(&terminal), CellPos::new(2, 4));
    terminal.feed(b"\x1b[2;5s");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r2;5s\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[?6h");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    terminal.feed(b"\x1b[1;1H");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    terminal.feed(b"\x1b[s");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r1;8s\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[2;5s");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    terminal.feed(b"\x1b[?69l");
    assert_eq!(cursor(&terminal), CellPos::new(0, 1));
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP0$r\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[2;3H\x1b[2;6s\x1b[1;1H\x1b[u");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
}

#[test]
fn origin_addressing_and_dsr_use_both_margins() {
    let mut terminal = term(10, 5);
    terminal.feed(b"\x1b[?69h\x1b[3;7s\x1b[2;4r\x1b[?6h");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));

    terminal.feed(b"\x1b[1;1H\x1b[2;3H");
    assert_eq!(cursor(&terminal), CellPos::new(2, 4));
    terminal.feed(b"\x1b[99;99H");
    assert_eq!(cursor(&terminal), CellPos::new(3, 6));
    terminal.feed(b"\x1b[1G");
    assert_eq!(cursor(&terminal), CellPos::new(3, 2));
    terminal.feed(b"\x1b[1d");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
    terminal.feed(b"\x1b[6n");
    assert_eq!(terminal.take_replies(), vec![b"\x1b[1;1R".to_vec()]);

    terminal.feed(b"\x1b[?6l\x1b[2;3H\x1b[6n");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
    assert_eq!(terminal.take_replies(), vec![b"\x1b[2;3R".to_vec()]);
    terminal.feed(b"\x1b[?6h");
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
}

#[test]
fn cursor_motions_cr_bs_and_tabs_stop_at_margins() {
    let mut terminal = term(20, 3);
    terminal.feed(b"\x1b[?69h\x1b[3;7s");

    terminal.feed(b"\x1b[1;8H\x1b[99C");
    assert_eq!(cursor(&terminal), CellPos::new(0, 19));
    terminal.feed(b"\x1b[1;7H\x1b[99C");
    assert_eq!(cursor(&terminal), CellPos::new(0, 6));
    terminal.feed(b"\x1b[1;8H\x1b[99D");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
    terminal.feed(b"\x1b[1;2H\x1b[99D");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));

    terminal.feed(b"\x1b[1;7H\r");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
    terminal.feed(b"\x1b[1;2H\r");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    terminal.feed(b"\x1b[1;4H\x08\x08\x08");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
    terminal.feed(b"\x1b[1;2H\x08");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));

    terminal.feed(b"\x1b[1;3H\t");
    assert_eq!(cursor(&terminal), CellPos::new(0, 6));
    terminal.feed(b"\t\x1b[2I");
    assert_eq!(cursor(&terminal), CellPos::new(0, 6));
    terminal.feed(b"\x1b[1;8H\t");
    assert_eq!(cursor(&terminal), CellPos::new(0, 8));

    terminal.feed(b"\x1b[1;6H\x1b[Z");
    assert_eq!(cursor(&terminal), CellPos::new(0, 0));
    terminal.feed(b"\x1b[?6h\x1b[3C\x1b[Z");
    assert_eq!(cursor(&terminal), CellPos::new(0, 2));
}

#[test]
fn printing_wraps_at_and_from_outside_the_right_margin() {
    let mut terminal = term(8, 3);
    terminal.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;3Habcd");
    assert_eq!(row(&terminal, 0), "  abcd");
    assert_eq!(cursor(&terminal), CellPos::new(0, 5));
    terminal.feed_str("e");
    assert_eq!(row(&terminal, 0), "  abcd");
    assert_eq!(row(&terminal, 1), "  e");
    assert_eq!(cursor(&terminal), CellPos::new(1, 3));

    let mut outside = term(8, 3);
    outside.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;8HXYZ");
    assert_eq!(row(&outside, 0), "       X");
    assert_eq!(row(&outside, 1), "  YZ");
    assert_eq!(cursor(&outside), CellPos::new(1, 4));
}

#[test]
fn wide_at_right_margin_uses_placeholder_and_wraps_to_left_margin() {
    let mut terminal = term(6, 2);
    terminal.feed_str("abcdef\r\nghijkl");
    terminal.feed(b"\x1b[?69h\x1b[1;4s\x1b[1;4H");
    terminal.feed_str("界");
    assert_eq!(row(&terminal, 0), "abc ef");
    assert_eq!(row(&terminal, 1), "界ijkl");
    assert_eq!(width(&terminal, 0, 3), Some(CellWidth::Narrow));
    assert_eq!(width(&terminal, 1, 0), Some(CellWidth::Wide));
    assert_eq!(width(&terminal, 1, 1), Some(CellWidth::Continuation));
    assert_eq!(cursor(&terminal), CellPos::new(1, 2));
    assert_eq!(terminal.screen().text_at(CellPos::new(0, 3)), Some(" "));
}

#[test]
fn wide_without_autowrap_at_margin_is_dropped() {
    let mut terminal = term(6, 2);
    terminal.feed_str("abcdef\r\nghijkl");
    terminal.feed(b"\x1b[?69h\x1b[1;4s\x1b[?7l\x1b[1;4H");
    terminal.feed_str("界");
    assert_eq!(row(&terminal, 0), "abcdef");
    assert_eq!(cursor(&terminal), CellPos::new(0, 3));
    terminal.feed_str("Z");
    assert_eq!(row(&terminal, 0), "abcZef");
    assert_eq!(width(&terminal, 0, 3), Some(CellWidth::Narrow));
}
