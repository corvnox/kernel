// SPDX-License-Identifier: GPL-3.0-or-later

//! Alternate-screen enter and exit.

use crate::screen::grid::Grid;
use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn enter_alt(&mut self, save_cursor: bool) {
        if self.saved_main.is_some() {
            return;
        }
        if save_cursor {
            self.save_cursor();
        }
        let alt = Grid::new(self.grid.cols, self.grid.rows);
        let main = core::mem::replace(&mut self.grid, alt);
        self.saved_main = Some(main);
        self.grid.pending_wrap = false;
        self.damage.mark_full();
    }

    pub(crate) fn exit_alt(&mut self) {
        if let Some(main) = self.saved_main.take() {
            self.grid = main;
            self.damage.mark_full();
        }
    }
}
