// SPDX-License-Identifier: GPL-3.0-or-later

//! Grid scrolling operations with row capture.

use alloc::vec::Vec;

use corvnox_types::Attrs;

use crate::screen::cell::Cell;
use crate::screen::grid::model::Grid;

impl Grid {
    pub(crate) fn scroll_up(
        &mut self,
        top: usize,
        bottom: usize,
        count: usize,
        fill: Attrs,
    ) -> Vec<Vec<Cell>> {
        let mut removed = Vec::new();
        if top > bottom || bottom >= self.rows || count == 0 {
            return removed;
        }
        let height = bottom - top + 1;
        let moved = count.min(height);
        for offset in 0..moved {
            if let Some(row) = self.row_cells(top + offset) {
                removed.push(row);
            }
        }
        for row in top..=bottom {
            if row.saturating_add(moved) <= bottom {
                if let Some(source) = self.row_cells(row + moved) {
                    let _ = self.set_row(row, &source);
                }
            } else {
                let _ = self.fill_row(row, fill);
            }
        }
        removed
    }

    pub(crate) fn scroll_down(&mut self, top: usize, bottom: usize, count: usize, fill: Attrs) {
        if top > bottom || bottom >= self.rows || count == 0 {
            return;
        }
        let height = bottom - top + 1;
        let moved = count.min(height);
        for row in (top..=bottom).rev() {
            if row >= top.saturating_add(moved) {
                if let Some(source) = self.row_cells(row - moved) {
                    let _ = self.set_row(row, &source);
                }
            } else {
                let _ = self.fill_row(row, fill);
            }
        }
    }
}
