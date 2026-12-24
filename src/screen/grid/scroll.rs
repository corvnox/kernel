// SPDX-License-Identifier: GPL-3.0-or-later

//! Grid scrolling operations with row capture and wrap-flag maintenance.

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
    ) -> Vec<(Vec<Cell>, bool)> {
        let mut removed = Vec::new();
        if top > bottom || bottom >= self.rows || count == 0 {
            return removed;
        }
        let height = bottom - top + 1;
        let moved = count.min(height);
        for offset in 0..moved {
            let row = top.saturating_add(offset);
            if let Some(cells) = self.row_cells(row) {
                removed.push((cells, self.row_wrapped(row)));
            }
        }
        for row in top..=bottom {
            let source_row = row.saturating_add(moved);
            if source_row <= bottom {
                if let Some(source) = self.row_cells(source_row) {
                    let wrapped = self.row_wrapped(source_row);
                    let _ = self.set_row(row, &source);
                    self.set_wrapped(row, wrapped);
                }
            } else {
                let _ = self.fill_row(row, fill);
            }
        }
        if top > 0 {
            self.set_wrapped(top.saturating_sub(1), false);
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
                let source_row = row.saturating_sub(moved);
                if let Some(source) = self.row_cells(source_row) {
                    let wrapped = self.row_wrapped(source_row);
                    let _ = self.set_row(row, &source);
                    self.set_wrapped(row, wrapped);
                }
            } else {
                let _ = self.fill_row(row, fill);
            }
        }
        if top > 0 {
            self.set_wrapped(top.saturating_sub(1), false);
        }
        if moved < height {
            self.set_wrapped(bottom, false);
        }
    }
}
