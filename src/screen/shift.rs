// SPDX-License-Identifier: GPL-3.0-or-later

//! Insert/delete operations and scrolling with scrollback capture.

use alloc::vec::Vec;

use crate::screen::cell::Cell;
use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn insert_chars(&mut self, count: usize) {
        if !self.cursor_in_horizontal_margins() {
            return;
        }
        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        let cols = self.grid.cols;
        let right = self.grid.right_margin.saturating_add(1);
        let shifted = count.min(right.saturating_sub(col));
        if shifted == 0 {
            return;
        }
        let erase = self.erase_attrs();
        let blank = Cell::blank(erase);
        let _ = self.grid.split_wide_seam(row, col, erase);
        let _ = self.grid.split_wide_seam(row, right, erase);
        let Some(row_cells) = self.grid.row_cells(row) else {
            return;
        };
        let mut updated = Vec::with_capacity(cols);
        for c in 0..cols {
            let cell = if c < col || c >= right {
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
        if !self.cursor_in_horizontal_margins() {
            return;
        }
        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        let cols = self.grid.cols;
        let right = self.grid.right_margin.saturating_add(1);
        let shifted = count.min(right.saturating_sub(col));
        if shifted == 0 {
            return;
        }
        let erase = self.erase_attrs();
        let blank = Cell::blank(erase);
        let _ = self.grid.split_wide_seam(row, col, erase);
        let _ = self
            .grid
            .split_wide_seam(row, col.saturating_add(count).min(right), erase);
        let _ = self.grid.split_wide_seam(row, right, erase);
        let Some(row_cells) = self.grid.row_cells(row) else {
            return;
        };
        let mut updated = Vec::with_capacity(cols);
        for c in 0..cols {
            let cell = if c < col || c >= right {
                row_cells.get(c).copied().unwrap_or(blank)
            } else if c.saturating_add(shifted) < right {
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
        if top < self.grid.scroll_top
            || top > self.grid.scroll_bottom
            || !self.cursor_in_horizontal_margins()
        {
            return;
        }
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        if self.has_horizontal_margins() {
            let left = self.grid.left_margin;
            let right = self.grid.right_margin.saturating_add(1);
            self.grid
                .scroll_down_rect(top, bottom, left, right, count, fill);
        } else {
            self.grid.scroll_down(top, bottom, count, fill);
        }
        self.damage.mark_full();
    }

    pub(crate) fn delete_lines(&mut self, count: usize) {
        let top = self.grid.cursor.row;
        if top < self.grid.scroll_top
            || top > self.grid.scroll_bottom
            || !self.cursor_in_horizontal_margins()
        {
            return;
        }
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        if self.has_horizontal_margins() {
            let left = self.grid.left_margin;
            let right = self.grid.right_margin.saturating_add(1);
            self.grid
                .scroll_up_rect(top, bottom, left, right, count, fill);
        } else {
            let _ = self.grid.scroll_up(top, bottom, count, fill);
        }
        self.damage.mark_full();
    }

    pub(crate) fn scroll_up_lines(&mut self, count: usize) {
        let top = self.grid.scroll_top;
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        if self.has_horizontal_margins() {
            let left = self.grid.left_margin;
            let right = self.grid.right_margin.saturating_add(1);
            self.grid
                .scroll_up_rect(top, bottom, left, right, count, fill);
        } else {
            let removed = self.grid.scroll_up(top, bottom, count, fill);
            if !self.alt_active() && top == 0 && bottom == self.grid.rows.saturating_sub(1) {
                for (row, wrapped) in removed {
                    self.scrollback.push_row(row, wrapped);
                }
            }
        }
        self.damage.mark_full();
    }

    pub(crate) fn scroll_down_lines(&mut self, count: usize) {
        let top = self.grid.scroll_top;
        let bottom = self.grid.scroll_bottom;
        let fill = self.erase_attrs();
        if self.has_horizontal_margins() {
            let left = self.grid.left_margin;
            let right = self.grid.right_margin.saturating_add(1);
            self.grid
                .scroll_down_rect(top, bottom, left, right, count, fill);
        } else {
            self.grid.scroll_down(top, bottom, count, fill);
        }
        self.damage.mark_full();
    }

    pub(crate) fn set_scroll_region(&mut self, top: usize, bottom: usize) {
        if top < bottom && bottom < self.grid.rows {
            self.grid.scroll_top = top;
            self.grid.scroll_bottom = bottom;
        } else {
            self.grid.reset_vertical_margins();
        }
        self.home_cursor();
    }

    pub(crate) fn reset_scroll_region(&mut self) {
        self.grid.reset_vertical_margins();
        self.home_cursor();
    }
}
