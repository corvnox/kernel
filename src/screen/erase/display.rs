// SPDX-License-Identifier: GPL-3.0-or-later

//! Display, line and character erase commands.

use crate::screen::state::Screen;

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
}
