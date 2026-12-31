// SPDX-License-Identifier: GPL-3.0-or-later

//! Row-span copy and fill helpers for rectangle scrolling.

use corvnox_types::Attrs;

use crate::screen::grid::model::Grid;

impl Grid {
    pub(super) fn copy_row_span(&mut self, src: usize, dst: usize, left: usize, right: usize) {
        let len = right - left;
        let Some(src_start) = src.checked_mul(self.cols).and_then(|v| v.checked_add(left)) else {
            return;
        };
        let Some(dst_start) = dst.checked_mul(self.cols).and_then(|v| v.checked_add(left)) else {
            return;
        };
        let (Some(src_end), Some(dst_end)) =
            (src_start.checked_add(len), dst_start.checked_add(len))
        else {
            return;
        };
        if src_end > self.cells.len() || dst_end > self.cells.len() {
            return;
        }
        self.cells.copy_within(src_start..src_end, dst_start);
    }

    pub(super) fn fill_row_span(&mut self, row: usize, left: usize, right: usize, attrs: Attrs) {
        for col in left..right {
            if let Some(cell) = self.cell_mut(row, col) {
                cell.clear(attrs);
            }
        }
    }
}
