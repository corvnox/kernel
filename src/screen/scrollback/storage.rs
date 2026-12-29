// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded primary-screen scrollback storage.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use corvnox_types::Attrs;

use crate::screen::cell::Cell;
use crate::screen::grid::repair_cells;

/// One stored scrollback row plus its soft-wrap flag.
#[derive(Clone, Debug)]
pub(crate) struct ScrollRow {
    pub(crate) cells: Vec<Cell>,
    pub(crate) wrapped: bool,
}

/// Ring-like bounded scrollback queue of cell rows.
#[derive(Clone, Debug)]
pub(crate) struct Scrollback {
    lines: VecDeque<ScrollRow>,
    max_lines: usize,
}

impl Scrollback {
    pub(crate) fn new(max_lines: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            max_lines,
        }
    }

    pub(crate) fn max_lines(&self) -> usize {
        self.max_lines
    }

    pub(crate) fn push_row(&mut self, row: Vec<Cell>, wrapped: bool) {
        if self.max_lines == 0 {
            return;
        }
        if self.lines.len() >= self.max_lines {
            let _ = self.lines.pop_front();
        }
        self.lines.push_back(ScrollRow {
            cells: row,
            wrapped,
        });
    }

    pub(crate) fn clear(&mut self) {
        self.lines.clear();
    }

    pub(crate) fn len(&self) -> usize {
        self.lines.len()
    }

    pub(crate) fn row(&self, row: usize) -> Option<&ScrollRow> {
        self.lines.get(row)
    }

    pub(crate) fn cell(&self, row: usize, col: usize) -> Option<&Cell> {
        self.row(row)?.cells.get(col)
    }

    pub(crate) fn row_wrapped(&self, row: usize) -> bool {
        self.row(row).is_some_and(|row| row.wrapped)
    }

    pub(crate) fn take_rows(&mut self) -> VecDeque<ScrollRow> {
        core::mem::take(&mut self.lines)
    }

    pub(crate) fn replace_rows(&mut self, mut rows: VecDeque<ScrollRow>) {
        while rows.len() > self.max_lines {
            let _ = rows.pop_front();
        }
        self.lines = rows;
    }

    pub(crate) fn resize_cols(&mut self, cols: usize) {
        let cols = cols.max(1);
        for row in &mut self.lines {
            if row.cells.len() == cols {
                continue;
            }
            let mut updated = Vec::with_capacity(cols);
            for col in 0..cols {
                let cell = row
                    .cells
                    .get(col)
                    .copied()
                    .unwrap_or_else(|| Cell::blank(Attrs::default()));
                updated.push(cell);
            }
            let _ = repair_cells(&mut updated);
            row.cells = updated;
        }
    }
}
