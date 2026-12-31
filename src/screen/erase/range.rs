// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell-range clearing and wide-pair orphan handling.

use corvnox_types::Attrs;

use crate::screen::cell::{Cell, CellWidth};
use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn clear_range(
        &mut self,
        row: usize,
        start_col: usize,
        end_col: usize,
        attrs: Attrs,
    ) {
        let cols = self.grid.cols;
        let start = start_col.min(cols);
        let end = end_col.min(cols);
        for col in start..end {
            self.clear_cell_with_orphan(row, col, attrs);
        }
    }

    pub(crate) fn clear_cell_with_orphan(&mut self, row: usize, col: usize, attrs: Attrs) {
        if col >= self.grid.cols || row >= self.grid.rows {
            return;
        }
        let width = self.grid.cell(row, col).map(Cell::width);
        let _ = self.grid.set_cell(row, col, Cell::blank(attrs));
        match width {
            Some(CellWidth::Wide) => {
                let _ = self
                    .grid
                    .set_cell(row, col.saturating_add(1), Cell::blank(attrs));
            }
            Some(CellWidth::Continuation) => {
                if let Some(leader) = col.checked_sub(1) {
                    let _ = self.grid.set_cell(row, leader, Cell::blank(attrs));
                }
            }
            _ => {}
        }
    }

    pub(crate) fn clear_wide_overlap(&mut self, row: usize, col: usize, width: usize) {
        let attrs = self.erase_attrs();
        let end = col.saturating_add(width.max(1)).min(self.grid.cols);
        for offset_col in col..end {
            self.clear_cell_with_orphan(row, offset_col, attrs);
        }
    }
}
