// SPDX-License-Identifier: GPL-3.0-or-later

//! Line-feed, margin-seam and scrollback capture behavior.

use corvnox_kernel::CellWidth;
use corvnox_types::CellPos;

use super::fixtures::{assert_wide_invariants, row, term};

#[test]
fn lf_and_ri_outside_horizontal_margins_neither_move_nor_scroll() {
    let mut terminal = term(4, 2);
    terminal.feed_str("abcd\r\nefgh");
    terminal.feed(b"\x1b[?69h\x1b[2;3s\x1b[2;1H\n");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 0));
    assert_eq!(row(&terminal, 0), "abcd");
    assert_eq!(row(&terminal, 1), "efgh");

    terminal.feed(b"\x1b[?69l\x1b[?69h\x1b[2;3s\x1b[2;2H\n");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 1));
    assert_eq!(row(&terminal, 0), "afgd");
    assert_eq!(row(&terminal, 1), "e  h");

    terminal.feed(b"\x1b[?69l\x1b[?69h\x1b[2;3s\x1b[1;1H\x1bM");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 0));
    assert_eq!(row(&terminal, 0), "afgd");
    assert_eq!(row(&terminal, 1), "e  h");
}

#[test]
fn wide_chars_split_by_margin_seams_are_blanked() {
    let mut terminal = term(6, 2);
    terminal.feed_str("界xy界\r\n123456");
    terminal.feed(b"\x1b[?69h\x1b[2;5s\x1b[S");
    assert_eq!(row(&terminal, 0), " 2345");
    assert_eq!(row(&terminal, 1), "1    6");
    assert_wide_invariants(&terminal);
    let has_wide = (0..2).any(|row| {
        (0..6).any(|col| {
            terminal
                .screen()
                .cell(CellPos::new(row, col))
                .map(|cell| cell.width() != CellWidth::Narrow)
                .unwrap_or(false)
        })
    });
    assert!(!has_wide);
}

#[test]
fn scrollback_capture_resumes_only_for_full_width_margins() {
    let mut terminal = term(4, 2);
    terminal.feed_str("aaaa\r\nbbbb");
    terminal.feed(b"\x1b[?69h\x1b[2;3s\x1b[S");
    assert_eq!(terminal.screen().scrollback_len(), 0);
    terminal.feed(b"\x1b[?69l\x1b[S");
    assert_eq!(terminal.screen().scrollback_len(), 1);
}
