// SPDX-License-Identifier: GPL-3.0-or-later

//! Erase, clear-range and alignment-fill operations on the active grid.

use corvnox_text::Cluster;
use corvnox_types::Attrs;

use crate::screen::cell::{Cell, CellWidth};
use crate::screen::state::{MAX_CLUSTER_ENTRIES, Screen};

impl Screen {
    pub(crate) fn erase_display(&mut self, mode: u32) {
        let attrs = self.erase_attrs();
        let rows = self.grid.rows;
        let cols = self.grid.cols;
        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        match mode {
            0 => {
                self.clear_range(row, col, cols, attrs);
                if col == 0 {
                    self.grid.set_wrapped(row, false);
                }
                for r in row.saturating_add(1)..rows {
                    let _ = self.grid.fill_row(r, attrs);
                }
                self.damage.mark_full();
            }
            1 => {
                for r in 0..row {
                    let _ = self.grid.fill_row(r, attrs);
                }
                let end = col.saturating_add(1).min(cols);
                self.clear_range(row, 0, end, attrs);
                if end >= cols {
                    self.grid.set_wrapped(row, false);
                }
                self.damage.mark_full();
            }
            2 => {
                for r in 0..rows {
                    let _ = self.grid.fill_row(r, attrs);
                }
                self.damage.mark_full();
            }
            3 if !self.alt_active() => self.scrollback.clear(),
            _ => {}
        }
    }

    pub(crate) fn erase_line(&mut self, mode: u32) {
        let attrs = self.erase_attrs();
        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        let cols = self.grid.cols;
        let (start, end) = match mode {
            0 => (col.min(cols), cols),
            1 => (0, col.saturating_add(1).min(cols)),
            2 => (0, cols),
            _ => return,
        };
        self.clear_range(row, start, end, attrs);
        if start == 0 && end >= cols {
            self.grid.set_wrapped(row, false);
        }
        self.damage.mark_row(row);
    }

    pub(crate) fn erase_chars(&mut self, count: usize) {
        let attrs = self.erase_attrs();
        let row = self.grid.cursor.row;
        let start = self.grid.cursor.col;
        let cols = self.grid.cols;
        let end = start.saturating_add(count).min(cols);
        self.clear_range(row, start, end, attrs);
        if start == 0 && end >= cols {
            self.grid.set_wrapped(row, false);
        }
        self.damage.mark_row(row);
    }

    pub(crate) fn clear_range(
        &mut self,
        row: usize,
        start_col: usize,
        end_col: usize,
        attrs: Attrs,
    ) {
        let cols = self.grid.cols;
        let start = start_col.min(cols);
        let end = end_col.min(cols);
        for col in start..end {
            self.clear_cell_with_orphan(row, col, attrs);
        }
    }

    pub(crate) fn clear_cell_with_orphan(&mut self, row: usize, col: usize, attrs: Attrs) {
        if col >= self.grid.cols || row >= self.grid.rows {
            return;
        }
        let width = self.grid.cell(row, col).map(Cell::width);
        let _ = self.grid.set_cell(row, col, Cell::blank(attrs));
        match width {
            Some(CellWidth::Wide) => {
                let _ = self
                    .grid
                    .set_cell(row, col.saturating_add(1), Cell::blank(attrs));
            }
            Some(CellWidth::Continuation) => {
                if let Some(leader) = col.checked_sub(1) {
                    let _ = self.grid.set_cell(row, leader, Cell::blank(attrs));
                }
            }
            _ => {}
        }
    }

    pub(crate) fn clear_wide_overlap(&mut self, row: usize, col: usize, width: usize) {
        let attrs = self.erase_attrs();
        let end = col.saturating_add(width.max(1)).min(self.grid.cols);
        for offset_col in col..end {
            self.clear_cell_with_orphan(row, offset_col, attrs);
        }
    }

    pub(crate) fn fill_alignment(&mut self) {
        let rows = self.grid.rows;
        let cols = self.grid.cols;
        let attrs = self.attrs;
        let cluster_id = if self.clusters.len() >= MAX_CLUSTER_ENTRIES {
            self.fallback_cluster
        } else {
            match self.clusters.try_intern(Cluster::new('E')) {
                Ok(id) => id,
                Err(_) => self.fallback_cluster,
            }
        };
        for row in 0..rows {
            for col in 0..cols {
                let _ =
                    self.grid
                        .set_cell(row, col, Cell::new(cluster_id, CellWidth::Narrow, attrs));
            }
        }
        self.grid.cursor.row = 0;
        self.grid.cursor.col = 0;
        self.grid.pending_wrap = false;
        self.grid.clear_wrapped();
        self.damage.mark_full();
    }
}
