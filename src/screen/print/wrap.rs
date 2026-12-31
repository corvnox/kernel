// SPDX-License-Identifier: GPL-3.0-or-later

//! Soft-wrap line advancement.

use crate::screen::state::Screen;

impl Screen {
    pub(super) fn wrap_next_line(&mut self) {
        let row = self.grid.cursor.row;
        self.grid.set_wrapped(row, true);
        self.index_down();
        self.grid.cursor.col = self.grid.left_margin;
        self.grid.pending_wrap = false;
    }
}
