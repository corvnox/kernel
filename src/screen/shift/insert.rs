// SPDX-License-Identifier: GPL-3.0-or-later

//! Character and line insertion on the active screen.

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
            if top == 0 && bottom == self.grid.rows.saturating_sub(1) {
                let height = bottom.saturating_sub(top).saturating_add(1);
                let moved = i32::try_from(count.min(height)).unwrap_or(i32::MAX);
                self.scroll_delta = self.scroll_delta.saturating_add(moved);
            }
        }
        self.damage.mark_full();
    }
}
