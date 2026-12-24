// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell grid storage, cursor position and row access.

use alloc::vec;
use alloc::vec::Vec;

use corvnox_types::Attrs;

use crate::screen::cell::Cell;
use crate::screen::cursor::Cursor;

/// A rectangular cell grid plus cursor and scrolling state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Grid {
    pub(crate) cols: usize,
    pub(crate) rows: usize,
    pub(crate) cells: Vec<Cell>,
    pub(crate) cursor: Cursor,
    pub(crate) scroll_top: usize,
    pub(crate) scroll_bottom: usize,
    pub(crate) left_margin: usize,
    pub(crate) right_margin: usize,
    pub(crate) pending_wrap: bool,
    pub(crate) wrapped: Vec<bool>,
    pub(crate) tabs: Vec<bool>,
}

impl Grid {
    pub(crate) fn new(cols: usize, rows: usize) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let blank = Cell::blank(Attrs::default());
        Self {
            cols,
            rows,
            cells: vec![blank; cols.saturating_mul(rows)],
            cursor: Cursor::default(),
            scroll_top: 0,
            scroll_bottom: rows - 1,
            left_margin: 0,
            right_margin: cols - 1,
            pending_wrap: false,
            wrapped: vec![false; rows],
            tabs: super::tabs::default_tabs(cols),
        }
    }

    fn index(&self, row: usize, col: usize) -> Option<usize> {
        if row >= self.rows || col >= self.cols {
            return None;
        }
        row.checked_mul(self.cols)?.checked_add(col)
    }

    pub(crate) fn cell(&self, row: usize, col: usize) -> Option<&Cell> {
        self.cells.get(self.index(row, col)?)
    }

    pub(crate) fn cell_mut(&mut self, row: usize, col: usize) -> Option<&mut Cell> {
        let index = self.index(row, col)?;
        self.cells.get_mut(index)
    }

    pub(crate) fn set_cell(&mut self, row: usize, col: usize, cell: Cell) -> bool {
        let Some(slot) = self.cell_mut(row, col) else {
            return false;
        };
        *slot = cell;
        true
    }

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
