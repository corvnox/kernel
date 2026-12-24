// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Cell, CellWidth, Terminal, TerminalConfig};
use corvnox_types::CellPos;

fn term(cols: usize, rows: usize, scrollback_lines: usize) -> Terminal {
    let mut config = TerminalConfig::new(cols, rows);
    config.scrollback_lines = scrollback_lines;
    Terminal::new(config)
}

fn row_text(terminal: &Terminal, row: usize) -> String {
    terminal.screen().row_text(row).trim_end().to_string()
}

fn wrap_flags(terminal: &Terminal) -> Vec<bool> {
    (0..terminal.screen().size().rows)
        .map(|row| terminal.screen().row_wrapped(row))
        .collect()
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
fn reflow_grows_and_shrinks_and_preserves_pending_wrap() {
    let mut terminal = term(5, 3, 10);
    terminal.feed_str("abcdefghij");
    assert_eq!(row_text(&terminal, 0), "abcde");
    assert_eq!(row_text(&terminal, 1), "fghij");
    assert_eq!(wrap_flags(&terminal), vec![true, false, false]);

    terminal.resize(10, 3);
    assert_eq!(row_text(&terminal, 0), "abcdefghij");
    assert_eq!(wrap_flags(&terminal), vec![false, false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 9));

    terminal.feed_str("k");
    assert_eq!(row_text(&terminal, 0), "abcdefghij");
    assert_eq!(row_text(&terminal, 1), "k");
    assert!(terminal.screen().row_wrapped(0));

    terminal.resize(5, 3);
    assert_eq!(row_text(&terminal, 0), "abcde");
    assert_eq!(row_text(&terminal, 1), "fghij");
    assert_eq!(row_text(&terminal, 2), "k");
    assert_eq!(wrap_flags(&terminal), vec![true, true, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(2, 1));
}

#[test]
fn wide_pair_overflow_pads_untouched_blank_and_moves_whole_pair() {
    let mut terminal = term(10, 2, 10);
    terminal.feed_str("abc中");
    terminal.resize(4, 2);
    assert_eq!(row_text(&terminal, 0), "abc");
    assert_eq!(row_text(&terminal, 1), "中");
    assert_eq!(wrap_flags(&terminal), vec![true, false]);
    let pad = terminal.screen().cell(CellPos::new(0, 3)).expect("cell");
    assert_eq!(pad.width(), CellWidth::Narrow);
    assert_eq!(terminal.screen().text_at(CellPos::new(0, 3)), None);
    assert_wide_invariants(&terminal);
}

#[test]
fn narrow_columns_degrade_wide_cluster_without_orphans() {
    let mut terminal = term(4, 4, 10);
    terminal.feed_str("中a");
    terminal.resize(1, 4);
    assert_eq!(terminal.screen().text_at(CellPos::new(0, 0)), Some("中"));
    let cell = terminal.screen().cell(CellPos::new(0, 0)).expect("cell");
    assert_eq!(cell.width(), CellWidth::Narrow);
    assert_eq!(row_text(&terminal, 1), "a");
    assert_eq!(terminal.screen().cursor(), CellPos::new(1, 0));
    assert_wide_invariants(&terminal);
}

#[test]
fn trailing_untouched_blanks_trim_but_written_and_attributed_cells_stay() {
    let mut untouched = term(6, 2, 10);
    untouched.feed_str("abcd");
    untouched.resize(4, 2);
    assert_eq!(row_text(&untouched, 0), "abcd");
    assert_eq!(wrap_flags(&untouched), vec![false, false]);

    let mut written = term(6, 2, 10);
    written.feed_str("abcd ");
    written.resize(4, 2);
    assert_eq!(row_text(&written, 0), "abcd");
    assert_eq!(written.screen().text_at(CellPos::new(1, 0)), Some(" "));
    assert_eq!(wrap_flags(&written), vec![true, false]);

    let mut attributed = term(5, 2, 10);
    attributed.feed(b"abcd\x1b[44m\x1b[1X");
    attributed.resize(4, 2);
    assert_eq!(wrap_flags(&attributed), vec![true, false]);
    let cell = attributed.screen().cell(CellPos::new(1, 0)).expect("cell");
    assert_eq!(cell.attrs().bg, corvnox_types::ColorSpec::Indexed(4));
}

#[test]
fn same_dimensions_and_custom_margins_use_crop_path() {
    let mut margins = term(6, 3, 10);
    margins.feed_str("abcdef");
    margins.feed(b"\x1b[?69h\x1b[2;5s");
    margins.resize(4, 3);
    assert_eq!(row_text(&margins, 0), "abcd");
    assert_eq!(wrap_flags(&margins), vec![false, false, false]);

    let mut rows_only = term(5, 2, 10);
    rows_only.feed_str("abcdefgh");
    rows_only.resize(5, 4);
    assert_eq!(row_text(&rows_only, 0), "abcde");
    assert_eq!(row_text(&rows_only, 1), "fgh");
    assert_eq!(wrap_flags(&rows_only), vec![true, false, false, false]);
}

#[test]
fn autowrap_off_overwrites_last_column_without_setting_wrap_flag() {
    let mut terminal = term(4, 2, 10);
    terminal.feed(b"\x1b[?7l");
    terminal.feed_str("abcde");
    assert_eq!(row_text(&terminal, 0), "abce");
    assert_eq!(wrap_flags(&terminal), vec![false, false]);
    assert_eq!(terminal.screen().cursor(), CellPos::new(0, 3));
}
