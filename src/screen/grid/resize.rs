// SPDX-License-Identifier: GPL-3.0-or-later

//! Grid resize preserving the top-left region and repairing wide cells.

use alloc::vec;

use corvnox_types::Attrs;

use crate::screen::cell::{Cell, CellWidth};
use crate::screen::grid::model::Grid;

/// Clears orphan leading wide cells and orphan continuation cells in `cells`.
pub(crate) fn repair_cells(cells: &mut [Cell]) -> bool {
    let len = cells.len();
    let mut valid = vec![false; len];
    for col in 0..len {
        let Some(cell) = cells.get(col) else {
            continue;
        };
        if cell.width() == CellWidth::Wide
            && cells
                .get(col.saturating_add(1))
                .map(|next| next.width() == CellWidth::Continuation)
                .unwrap_or(false)
        {
            if let Some(flag) = valid.get_mut(col) {
                *flag = true;
            }
            if let Some(flag) = valid.get_mut(col.saturating_add(1)) {
                *flag = true;
            }
        }
    }
    let mut changed = false;
    for col in 0..len {
        let Some(cell) = cells.get(col).copied() else {
            continue;
        };
        let width = cell.width();
        let orphan_wide = matches!(width, CellWidth::Wide | CellWidth::Continuation)
            && !valid.get(col).copied().unwrap_or(false);
        if orphan_wide {
            changed = true;
            if let Some(slot) = cells.get_mut(col) {
                *slot = Cell::blank(cell.attrs());
            }
        }
    }
    changed
}

impl Grid {
    pub(crate) fn resize(&mut self, cols: usize, rows: usize) {
        let new_cols = cols.max(1);
        let new_rows = rows.max(1);
        let old_cursor = self.cursor;
        let mut replacement = Self::new(new_cols, new_rows);
        let copy_rows = self.rows.min(new_rows);
        let copy_cols = self.cols.min(new_cols);
        for row in 0..copy_rows {
            for col in 0..copy_cols {
                if let Some(cell) = self.cell(row, col).copied() {
                    let _ = replacement.set_cell(row, col, cell);
                }
            }
            replacement.set_wrapped(row, self.row_wrapped(row));
        }
        replacement.cursor.row = old_cursor.row.min(new_rows.saturating_sub(1));
        replacement.cursor.col = old_cursor.col.min(new_cols.saturating_sub(1));
        replacement.pending_wrap = false;
        replacement.repair_wide_pairs();
        *self = replacement;
    }

    /// Clears orphan leading wide cells and orphan continuation cells.
    pub(crate) fn repair_row(&mut self, row: usize) -> bool {
        let Some(mut cells) = self.row_cells(row) else {
            return false;
        };
        let changed = repair_cells(&mut cells);
        if changed {
            let _ = self.set_row(row, &cells);
        }
        changed
    }

    /// Blanks the two cells of a wide pair crossing `boundary`.
    pub(crate) fn split_wide_seam(&mut self, row: usize, boundary: usize, attrs: Attrs) -> bool {
        if boundary == 0 || boundary >= self.cols {
            return false;
        }
        let pair = self
            .cell(row, boundary.saturating_sub(1))
            .zip(self.cell(row, boundary))
            .map(|(lead, continuation)| {
                lead.width() == CellWidth::Wide && continuation.width() == CellWidth::Continuation
            })
            .unwrap_or(false);
        if !pair {
            return false;
        }
        let blank = Cell::blank(attrs);
        let _ = self.set_cell(row, boundary.saturating_sub(1), blank);
        let _ = self.set_cell(row, boundary, blank);
        true
    }

    pub(crate) fn repair_wide_pairs(&mut self) {
        for row in 0..self.rows {
            let _ = self.repair_row(row);
        }
    }
}
