// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor motions, line feeds, reverse index and tab operations.

use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn index_down(&mut self) {
        self.grid.pending_wrap = false;
        if self.grid.cursor.row == self.grid.scroll_bottom {
            if self.cursor_in_horizontal_margins() {
                self.scroll_up_lines(1);
            }
        } else if self.grid.cursor.row.saturating_add(1) < self.grid.rows {
            self.grid.cursor.row = self.grid.cursor.row.saturating_add(1);
        }
    }

    pub(crate) fn line_feed(&mut self) {
        self.index_down();
        if self.modes.newline_mode {
            self.carriage_return();
        }
    }

    pub(crate) fn reverse_index(&mut self) {
        self.grid.pending_wrap = false;
        if self.grid.cursor.row == self.grid.scroll_top {
            if self.cursor_in_horizontal_margins() {
                self.scroll_down_lines(1);
            }
        } else if self.grid.cursor.row > 0 {
            self.grid.cursor.row = self.grid.cursor.row.saturating_sub(1);
        }
    }

    pub(crate) fn carriage_return(&mut self) {
        let left = self.grid.left_margin;
        self.grid.cursor.col = if self.modes.origin_mode || self.grid.cursor.col >= left {
            left
        } else {
            0
        };
        self.grid.pending_wrap = false;
    }

    pub(crate) fn backspace(&mut self) {
        self.grid.pending_wrap = false;
        let limit = self.left_limit();
        if self.grid.cursor.col > limit {
            self.grid.cursor.col = self.grid.cursor.col.saturating_sub(1);
        }
    }

    pub(crate) fn tab_forward(&mut self, count: usize) {
        let limit = self.right_limit().saturating_sub(1);
        let steps = count.min(self.grid.cols);
        for _ in 0..steps {
            if self.grid.cursor.col >= limit {
                break;
            }
            let next = self.grid.next_tab_stop(self.grid.cursor.col).min(limit);
            self.grid.cursor.col = next;
            if next >= limit {
                break;
            }
        }
        self.grid.pending_wrap = false;
    }

    pub(crate) fn tab_backward(&mut self, count: usize) {
        let limit = if self.modes.origin_mode {
            self.grid.left_margin
        } else {
            0
        };
        let steps = count.min(self.grid.cols);
        for _ in 0..steps {
            if self.grid.cursor.col <= limit {
                break;
            }
            self.grid.cursor.col = self.grid.previous_tab_stop(self.grid.cursor.col, limit);
        }
        self.grid.pending_wrap = false;
    }

    pub(crate) fn set_tab_stop(&mut self) {
        let col = self.grid.cursor.col;
        self.grid.set_tab(col);
    }

    pub(crate) fn clear_tab_stop(&mut self, mode: u32) {
        match mode {
            0 => {
                let col = self.grid.cursor.col;
                self.grid.clear_tab(col);
            }
            3 => self.grid.clear_all_tabs(),
            _ => {}
        }
    }
}
