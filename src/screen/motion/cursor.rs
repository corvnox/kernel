// SPDX-License-Identifier: GPL-3.0-or-later

//! Carriage return and backspace.

use crate::screen::state::Screen;

impl Screen {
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
}
