// SPDX-License-Identifier: GPL-3.0-or-later

//! Wide-cell repair helpers for resize and row updates.

use alloc::vec;

use crate::screen::cell::{Cell, CellWidth};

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
