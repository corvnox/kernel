// SPDX-License-Identifier: GPL-3.0-or-later

//! Row trimming and cell padding helpers for reflow.

use alloc::vec::Vec;

use corvnox_types::Attrs;

use crate::screen::cell::{Cell, CellWidth};

/// Returns `true` for a cell that carries no content or attributes.
pub(crate) fn is_untouched_blank(cell: &Cell) -> bool {
    cell.cluster_id().is_none()
        && cell.width() != CellWidth::Continuation
        && cell.attrs() == Attrs::default()
}

/// Length of `cells` after trimming trailing untouched blanks.
pub(crate) fn trimmed_len(cells: &[Cell]) -> usize {
    let mut len = cells.len();
    while len > 0 {
        let keep = cells.get(len - 1).map(|cell| !is_untouched_blank(cell));
        if keep.unwrap_or(false) {
            break;
        }
        len -= 1;
    }
    len
}

pub(super) fn narrow_from(cell: Cell) -> Cell {
    match cell.cluster_id() {
        Some(id) => Cell::new(id, CellWidth::Narrow, cell.attrs()),
        None => Cell::blank(cell.attrs()),
    }
}

pub(super) fn pad_row(row: &mut Vec<Cell>, cols: usize) {
    while row.len() < cols {
        row.push(Cell::blank(Attrs::default()));
    }
}
