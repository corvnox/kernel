// SPDX-License-Identifier: GPL-3.0-or-later

//! Insert/delete operations and scrolling with scrollback capture.

use alloc::vec::Vec;

use crate::screen::cell::Cell;
use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn insert_chars(&mut self, count: usize) {
        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        let cols = self.grid.cols;
        let shifted = count.min(cols.saturating_sub(col));
        if shifted == 0 {
            return;
        }
        let Some(row_cells) = self.grid.row_cells(row) else {
            return;
        };
        let blank = Cell::blank(self.erase_attrs());
        let mut updated = Vec::with_capacity(cols);
        for c in 0..cols {
            let cell = if c < col {
                row_cells.get(c).copied().unwrap_or(blank)
            } else if c < col.saturating_add(shifted) {
                blank
            } else {
                row_cells
                    .get(c.saturating_sub(shifted))
                    .copied()
                    .unwrap_or(blank)
            };
            updated.push(cell);
        }
        let _ = self.grid.set_row(row, &updated);
        let _ = self.grid.repair_row(row);
        self.damage.mark_row(row);
    }

    pub(crate) fn delete_chars(&mut self, count: usize) {
        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        let cols = self.grid.cols;
        let shifted = count.min(cols.saturating_sub(col));
        if shifted == 0 {
            return;
        }
        let Some(row_cells) = self.grid.row_cells(row) else {
            return;
        };
        let blank = Cell::blank(self.erase_attrs());
        let mut updated = Vec::with_capacity(cols);
        for c in 0..cols {
            let cell = if c < col {
                row_cells.get(c).copied().unwrap_or(blank)
            } else if c.saturating_add(shifted) < cols {
                row_cells
                    .get(c.saturating_add(shifted))
                    .copied()
                    .unwrap_or(blank)
            } else {
                blank
            };
            updated.push(cell);
        }
        let _ = self.grid.set_row(row, &updated);
        let _ = self.grid.repair_row(row);
        self.damage.mark_row(row);
    }

    pub(crate) fn insert_lines(&mut self, count: usize) {
        let top = self.grid.cursor.row;
        if top < self.grid.scroll_top || top > self.grid.scroll_bottom {
            return;
        }
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        self.grid.scroll_down(top, bottom, count, fill);
        self.damage.mark_full();
    }

    pub(crate) fn delete_lines(&mut self, count: usize) {
        let top = self.grid.cursor.row;
        if top < self.grid.scroll_top || top > self.grid.scroll_bottom {
            return;
        }
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        let _ = self.grid.scroll_up(top, bottom, count, fill);
        self.damage.mark_full();
    }

    pub(crate) fn scroll_up_lines(&mut self, count: usize) {
        let top = self.grid.scroll_top;
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        let removed = self.grid.scroll_up(top, bottom, count, fill);
        if !self.alt_active() && top == 0 && bottom == self.grid.rows.saturating_sub(1) {
            for row in removed {
                self.scrollback.push_row(row);
            }
        }
        self.damage.mark_full();
    }

    pub(crate) fn scroll_down_lines(&mut self, count: usize) {
        let top = self.grid.scroll_top;
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        self.grid.scroll_down(top, bottom, count, fill);
        self.damage.mark_full();
    }

    pub(crate) fn set_scroll_region(&mut self, top: usize, bottom: usize) {
        if top < bottom && bottom < self.grid.rows {
            self.grid.scroll_top = top;
            self.grid.scroll_bottom = bottom;
        } else {
            self.grid.reset_margins();
        }
        self.grid.pending_wrap = false;
        let home_row = if self.modes.origin_mode {
            self.grid.scroll_top
        } else {
            0
        };
        self.grid.cursor.row = home_row.min(self.grid.rows.saturating_sub(1));
        self.grid.cursor.col = 0;
    }

    pub(crate) fn reset_scroll_region(&mut self) {
        self.grid.reset_margins();
    }
}
