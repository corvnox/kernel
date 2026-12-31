// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen resize with primary-screen reflow and alternate-screen crop.

use crate::screen::grid::Grid;
use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn resize(&mut self, cols: usize, rows: usize) {
        let cols = cols.max(1);
        let rows = rows.max(1);
        if let Some(main) = self.saved_main.take() {
            let resized =
                crate::screen::reflow::resize_primary(main, &mut self.scrollback, cols, rows);
            self.saved_main = Some(resized);
            self.grid.resize(cols, rows);
        } else {
            let main = core::mem::replace(&mut self.grid, Grid::new(1, 1));
            self.grid =
                crate::screen::reflow::resize_primary(main, &mut self.scrollback, cols, rows);
        }
        self.damage.resize(rows);
        self.damage.mark_full();
    }
}
