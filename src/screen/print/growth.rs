// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide-cell continuation growth and cursor advance.

use corvnox_types::CellPos;

use crate::screen::cell::Cell;
use crate::screen::state::Screen;

impl Screen {
    pub(super) fn adjust_width_growth(&mut self, pos: CellPos, old_width: u8, new_width: u8) {
        let limit = self.right_limit_at(pos.col);
        if new_width < 2 || old_width >= 2 || pos.col.saturating_add(1) >= limit {
            return;
        }
        let attrs = self
            .grid
            .cell(pos.row, pos.col)
            .map(Cell::attrs)
            .unwrap_or_default();
        let _ = self.grid.set_cell(
            pos.row,
            pos.col.saturating_add(1),
            Cell::continuation(attrs),
        );
        if self.grid.cursor.row == pos.row
            && self.grid.cursor.col == pos.col.saturating_add(1)
            && !self.grid.pending_wrap
        {
            let next = pos.col.saturating_add(2);
            if next >= limit {
                self.grid.cursor.col = limit.saturating_sub(1);
                self.grid.pending_wrap = true;
            } else {
                self.grid.cursor.col = next;
                self.grid.pending_wrap = false;
            }
        }
    }
}
