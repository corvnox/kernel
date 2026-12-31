// SPDX-License-Identifier: GPL-3.0-or-later

//! Grid structure, construction and cell indexing.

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
            tabs: crate::screen::grid::tabs::default_tabs(cols),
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
}
