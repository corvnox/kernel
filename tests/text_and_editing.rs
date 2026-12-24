// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = 2;
    Terminal::new(config)
}

fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

#[test]
fn prints_ascii_and_handles_controls() {
    let mut terminal = term(16, 4);
    terminal.feed_str("ab");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 2));
    terminal.feed(b"\x08");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 1));
    terminal.feed(b"\r");
    terminal.feed(b"\t");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 8));
    terminal.feed_str("b");
    assert_eq!(row_text(&terminal, 0), "ab      b");
    terminal.feed(b"\x07");
    assert!(
        terminal
            .take_events()
            .iter()
            .any(|event| matches!(event, corvnox_kernel::CoreEvent::Bell))
    );
}

#[test]
fn wraps_with_pending_wrap_and_newline() {
    let mut terminal = term(5, 3);
    terminal.feed_str("hello");
    assert_eq!(row_text(&terminal, 0), "hello");
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 4));
    terminal.feed_str("x");
    assert_eq!(row_text(&terminal, 0), "hello");
    assert_eq!(row_text(&terminal, 1), "x");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 1));
    terminal.feed_str("\r\ny");
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
    assert_eq!(row_text(&terminal, 2), "y");
}

#[test]
fn wide_combining_and_zwj_clusters() {
    let mut terminal = term(6, 2);
    terminal.feed_str("中a");
    let screen = terminal.screen();
    assert_eq!(screen.text_at(CellPos::new(0, 0)), Some("中"));
    assert_eq!(
        screen
            .cell(CellPos::new(0, 0))
            .map(corvnox_kernel::Cell::width),
        Some(CellWidth::Wide)
    );
    assert_eq!(screen.text_at(CellPos::new(0, 1)), None);
    assert_eq!(screen.text_at(CellPos::new(0, 2)), Some("a"));
    assert_eq!(row_text(&terminal, 0), "中a");
    assert_eq!(screen.cursor(), CellPos::new(0, 3));

    let mut combining = term(4, 1);
    combining.feed_str("e\u{0301}");
    assert_eq!(
        combining.screen().text_at(CellPos::new(0, 0)),
        Some("e\u{0301}")
    );
    assert_eq!(combining.screen().cursor(), CellPos::new(0, 1));

    let mut emoji = term(6, 1);
    emoji.feed_str("👨\u{200D}👩");
    assert_eq!(
        emoji.screen().text_at(CellPos::new(0, 0)),
        Some("👨\u{200D}👩")
    );
    assert_eq!(
        emoji
            .screen()
            .cell(CellPos::new(0, 0))
            .map(corvnox_kernel::Cell::width),
        Some(CellWidth::Wide)
    );
    assert_eq!(
        emoji
            .screen()
            .cell(CellPos::new(0, 1))
            .map(corvnox_kernel::Cell::width),
        Some(CellWidth::Continuation)
    );
}

#[test]
fn dec_special_graphics_charset() {
    let mut terminal = term(4, 1);
    terminal.feed(b"\x1b(0");
    terminal.feed_str("qx");
    terminal.feed(b"\x1b(B");
    assert_eq!(row_text(&terminal, 0), "─│");
}

#[test]
fn erase_insert_delete_and_bce() {
    let mut terminal = term(8, 2);
    terminal.feed_str("abcdef");
    terminal.feed(b"\x1b[1;3H\x1b[2@"); // insert 2 blanks at col 3
    assert_eq!(row_text(&terminal, 0), "ab  cdef");
    terminal.feed(b"\x1b[1;3H\x1b[2P"); // delete 2 blanks
    assert_eq!(row_text(&terminal, 0), "abcdef");
    terminal.feed(b"\x1b[1;3H\x1b[K"); // erase to right
    assert_eq!(row_text(&terminal, 0), "ab");
    terminal.feed(b"\x1b[1;1H\x1b[2J"); // erase all
    assert_eq!(row_text(&terminal, 0), "");
    terminal.feed(b"\x1b[44mX\x1b[K");
    let cell = terminal.screen().cell(CellPos::new(0, 1)).expect("cell");
    assert_eq!(cell.attrs().bg, corvnox_types::ColorSpec::Indexed(4));
}

#[test]
fn scroll_margins_and_scrollback_cap() {
    let mut terminal = term(4, 3);
    terminal.feed(b"\x1b[2J");
    terminal.feed_str("r0\r\nr1\r\nr2\r\nr3\r\nr4");
    assert!(terminal.screen().scrollback_len() <= 2);
    assert_eq!(row_text(&terminal, 2), "r4");
    let mut region = term(4, 3);
    region.feed_str("a\r\nb\r\nc");
    region.feed(b"\x1b[2;3r"); // margins rows 2..3
    region.feed(b"\x1b[3;1H"); // row 3
    region.feed_str("\nX");
    assert_eq!(row_text(&region, 0), "a");
    assert_eq!(row_text(&region, 1), "c");
    assert_eq!(row_text(&region, 2), "X");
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
                    let prev = if col == 0 {
                        None
                    } else {
                        terminal
                            .screen()
                            .cell(CellPos::new(row, col - 1))
                            .map(Cell::width)
                    };
                    assert_eq!(prev, Some(CellWidth::Wide));
                }
                CellWidth::Narrow => {}
            }
        }
    }
}

#[test]
fn insert_delete_and_resize_preserve_wide_invariants() {
    let mut terminal = term(6, 2);
    terminal.feed_str("中");
    terminal.feed(b"\x1b[1;2H\x1b[@");
    assert_wide_invariants(&terminal);
    terminal.feed(b"\x1b[1;2H\x1b[P");
    assert_wide_invariants(&terminal);

    let mut insert_mode = term(6, 2);
    insert_mode.feed_str("中");
    insert_mode.feed(b"\x1b[1;2H\x1b[4hX");
    assert_wide_invariants(&insert_mode);

    let mut boundary = term(3, 1);
    boundary.feed_str("a中");
    boundary.resize(2, 1);
    assert_wide_invariants(&boundary);
}

#[test]
fn join_at_last_column_does_not_create_orphan_wide() {
    let mut terminal = term(4, 2);
    terminal.feed_str("abcd");
    terminal.feed_str("\u{FE0F}");
    assert_wide_invariants(&terminal);
    let last = terminal
        .screen()
        .cell(CellPos::new(0, 3))
        .expect("last cell");
    assert_eq!(last.width(), CellWidth::Narrow);
}
