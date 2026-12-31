// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide-pair and narrow-column reflow tests.

use corvnox_kernel::CellWidth;
use corvnox_types::CellPos;

use super::fixture::{assert_wide_invariants, row_text, term, wrap_flags};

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
