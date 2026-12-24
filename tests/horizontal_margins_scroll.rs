// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

fn row(terminal: &Terminal, index: usize) -> String {
    terminal.screen().row_text(index).trim_end().to_string()
}

fn reqss(terminal: &mut Terminal) -> Vec<Vec<u8>> {
    terminal.feed(b"\x1bP$qs\x1b\\");
    terminal.take_replies()
}

fn assert_wide_invariants(terminal: &Terminal) {
    let size = terminal.screen().size();
    for row in 0..size.rows {
        for col in 0..size.cols {
            let Some(cell) = terminal.screen().cell(CellPos::new(row, col)) else {
                continue;
            };
            match cell.width() {
                CellWidth::Wide => {
                    let next = terminal
                        .screen()
                        .cell(CellPos::new(row, col + 1))
                        .map(Cell::width);
                    assert_eq!(next, Some(CellWidth::Continuation));
                }
                CellWidth::Continuation => {
                    let prev = col.checked_sub(1).and_then(|prev| {
                        terminal
                            .screen()
                            .cell(CellPos::new(row, prev))
                            .map(Cell::width)
                    });
                    assert_eq!(prev, Some(CellWidth::Wide));
                }
                CellWidth::Narrow => {}
            }
        }
    }
}

#[test]
fn ich_and_dch_respect_horizontal_margins_and_cursor_gate() {
    let mut insert = term(8, 1);
    insert.feed_str("abcdefgh");
    insert.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;5H\x1b[2@");
    assert_eq!(row(&insert, 0), "abcd  gh");
    assert_eq!(insert.screen().cursor(), CellPos::new(0, 4));

    let mut delete = term(8, 1);
    delete.feed_str("abcdefgh");
    delete.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;3H\x1b[2P");
    assert_eq!(row(&delete, 0), "abef  gh");

    let mut outside = term(8, 1);
    outside.feed_str("abcdefgh");
    outside.feed(b"\x1b[?69h\x1b[3;6s\x1b[1;2H\x1b[2@\x1b[1;8H\x1b[2P");
    assert_eq!(row(&outside, 0), "abcdefgh");
}

#[test]
fn insert_lines_and_delete_lines_scroll_only_the_margin_rectangle() {
    let mut terminal = term(6, 3);
    terminal.feed_str("ABCDEF\r\nGHIJKL\r\nMNOPQR");
    terminal.feed(b"\x1b[?69h\x1b[2;4s\x1b[2;3H");

    terminal.feed(b"\x1b[L");
    assert_eq!(row(&terminal, 0), "ABCDEF");
    assert_eq!(row(&terminal, 1), "G   KL");
    assert_eq!(row(&terminal, 2), "MHIJQR");

    terminal.feed(b"\x1b[M");
    assert_eq!(row(&terminal, 1), "GHIJKL");
    assert_eq!(row(&terminal, 2), "M   QR");

    terminal.feed(b"\x1b[1;1H\x1b[L\x1b[M");
    assert_eq!(row(&terminal, 0), "ABCDEF");
    assert_eq!(row(&terminal, 1), "GHIJKL");
    assert_eq!(row(&terminal, 2), "M   QR");
}

#[test]
fn su_and_sd_scroll_rectangles_without_scrollback() {
    let mut terminal = term(6, 2);
    terminal.feed_str("abcdef\r\nghijkl");
    terminal.feed(b"\x1b[?69h\x1b[2;5s\x1b[1;1H");

    terminal.feed(b"\x1b[S");
    assert_eq!(row(&terminal, 0), "ahijkf");
    assert_eq!(row(&terminal, 1), "g    l");
    assert_eq!(terminal.screen().scrollback_len(), 0);

    terminal.feed(b"\x1b[T");
    assert_eq!(row(&terminal, 0), "a    f");
    assert_eq!(row(&terminal, 1), "ghijkl");
    assert_eq!(terminal.screen().scrollback_len(), 0);
}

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

#[test]
fn soft_hard_reset_resize_and_alt_screen_margin_lifecycle() {
    let mut terminal = term(8, 3);
    terminal.feed(b"\x1b[?69h\x1b[2;5s");
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r2;5s\x1b\\".to_vec()]);
    terminal.feed(b"\x1b[!p");
    assert!(!terminal.modes().left_right_margin());
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP0$r\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[?69h\x1b[2;5s");
    terminal.resize(10, 4);
    assert!(terminal.modes().left_right_margin());
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r1;10s\x1b\\".to_vec()]);

    terminal.feed(b"\x1b[2;5s\x1bc\x1b[?69h");
    assert_eq!(reqss(&mut terminal), vec![b"\x1bP1$r1;10s\x1b\\".to_vec()]);

    let mut alt = term(8, 2);
    alt.feed(b"\x1b[?69h\x1b[2;5s\x1b[?1049h");
    assert!(alt.screen().alt_active());
    assert_eq!(reqss(&mut alt), vec![b"\x1bP1$r1;8s\x1b\\".to_vec()]);
    alt.feed(b"\x1b[3;6s");
    assert_eq!(reqss(&mut alt), vec![b"\x1bP1$r3;6s\x1b\\".to_vec()]);
    alt.feed(b"\x1b[?1049l");
    assert!(!alt.screen().alt_active());
    assert_eq!(reqss(&mut alt), vec![b"\x1bP1$r2;5s\x1b\\".to_vec()]);
}
