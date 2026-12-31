// SPDX-License-Identifier: GPL-3.0-or-later

//! Horizontal tab navigation and tab stops.

use crate::screen::state::Screen;

impl Screen {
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
