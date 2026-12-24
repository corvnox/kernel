// SPDX-License-Identifier: GPL-3.0-or-later

//! Left and right margins, origin-relative positioning and limit queries.

use corvnox_types::CellPos;

use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn left_limit(&self) -> usize {
        if self.grid.cursor.col >= self.grid.left_margin {
            self.grid.left_margin
        } else {
            0
        }
    }

    pub(crate) fn right_limit_at(&self, col: usize) -> usize {
        if col < self.grid.right_margin.saturating_add(1) {
            self.grid.right_margin.saturating_add(1)
        } else {
            self.grid.cols
        }
    }

    pub(crate) fn right_limit(&self) -> usize {
        self.right_limit_at(self.grid.cursor.col)
    }

    pub(crate) fn cursor_in_horizontal_margins(&self) -> bool {
        self.grid.cursor.col >= self.grid.left_margin
            && self.grid.cursor.col <= self.grid.right_margin
    }

    pub(crate) fn has_horizontal_margins(&self) -> bool {
        self.grid.left_margin != 0 || self.grid.right_margin != self.grid.cols.saturating_sub(1)
    }

    pub(crate) fn set_horizontal_margins(&mut self, left: usize, right: usize) -> bool {
        let cols = self.grid.cols;
        let left = left.max(1);
        let right = if right == 0 { cols } else { right.min(cols) };
        if left >= right {
            return false;
        }
        self.grid.left_margin = left - 1;
        self.grid.right_margin = right - 1;
        self.home_cursor();
        true
    }

    pub(crate) fn reset_horizontal_margins(&mut self) {
        self.grid.reset_horizontal_margins();
        self.grid.pending_wrap = false;
    }

    pub(crate) fn home_cursor(&mut self) {
        let (row, col) = if self.modes.origin_mode {
            (self.grid.scroll_top, self.grid.left_margin)
        } else {
            (0, 0)
        };
        self.set_cursor(CellPos::new(row, col));
    }

    pub(crate) fn set_indexed_cursor(&mut self, row: Option<usize>, col: Option<usize>) {
        let (row_offset, max_row, col_offset, max_col) = if self.modes.origin_mode {
            (
                self.grid.scroll_top,
                self.grid.scroll_bottom,
                self.grid.left_margin,
                self.grid.right_margin,
            )
        } else {
            (
                0,
                self.grid.rows.saturating_sub(1),
                0,
                self.grid.cols.saturating_sub(1),
            )
        };
        if let Some(row) = row {
            self.grid.cursor.row = row.saturating_add(row_offset).min(max_row);
        }
        if let Some(col) = col {
            self.grid.cursor.col = col.saturating_add(col_offset).min(max_col);
        }
        self.grid.pending_wrap = false;
    }
}
