// SPDX-License-Identifier: GPL-3.0-or-later

//! Primary grid resize entry and reflow dispatch.

use crate::screen::grid::Grid;
use crate::screen::scrollback::Scrollback;

use super::combined::reflow_combined;

/// Resizes the primary grid and scrollback, reflowing when margins are full.
pub(crate) fn resize_primary(
    mut main: Grid,
    scrollback: &mut Scrollback,
    cols: usize,
    rows: usize,
) -> Grid {
    let new_cols = cols.max(1);
    let new_rows = rows.max(1);
    if (main.cols == new_cols && main.rows == new_rows) || !main.has_full_margins() {
        main.resize(new_cols, new_rows);
        scrollback.resize_cols(new_cols);
        return main;
    }
    let max_lines = scrollback.max_lines();
    let old_sb = scrollback.take_rows();
    reflow_combined(main, old_sb, new_cols, new_rows, max_lines, scrollback)
}
