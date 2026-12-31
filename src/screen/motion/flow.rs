// SPDX-License-Identifier: GPL-3.0-or-later

//! Index, line feed and reverse index.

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
}
