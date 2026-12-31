// SPDX-License-Identifier: GPL-3.0-or-later

//! Row slices, bulk writes and margin resets.

use alloc::vec::Vec;

use corvnox_types::Attrs;

use crate::screen::cell::Cell;

use super::grid::Grid;

impl Grid {
    pub(crate) fn row_slice(&self, row: usize) -> Option<&[Cell]> {
        if row >= self.rows {
            return None;
        }
        let start = row.checked_mul(self.cols)?;
        let end = start.checked_add(self.cols)?;
        self.cells.get(start..end)
    }

    pub(crate) fn row_cells(&self, row: usize) -> Option<Vec<Cell>> {
        self.row_slice(row).map(<[Cell]>::to_vec)
    }

    pub(crate) fn set_row(&mut self, row: usize, source: &[Cell]) -> bool {
        if row >= self.rows || source.len() != self.cols {
            return false;
        }
        let Some(start) = row.checked_mul(self.cols) else {
            return false;
        };
        let Some(end) = start.checked_add(self.cols) else {
            return false;
        };
        let Some(destination) = self.cells.get_mut(start..end) else {
            return false;
        };
        destination.copy_from_slice(source);
        true
    }

    pub(crate) fn fill_row(&mut self, row: usize, attrs: Attrs) -> bool {
        if row >= self.rows {
            return false;
        }
        let Some(start) = row.checked_mul(self.cols) else {
            return false;
        };
        let Some(end) = start.checked_add(self.cols) else {
            return false;
        };
        let Some(cells) = self.cells.get_mut(start..end) else {
            return false;
        };
        for cell in cells {
            cell.clear(attrs);
        }
        self.set_wrapped(row, false);
        true
    }

    pub(crate) fn reset_vertical_margins(&mut self) {
        self.scroll_top = 0;
        self.scroll_bottom = self.rows.saturating_sub(1);
    }

    pub(crate) fn reset_horizontal_margins(&mut self) {
        self.left_margin = 0;
        self.right_margin = self.cols.saturating_sub(1);
    }
}
