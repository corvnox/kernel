// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard and soft reset operations.

use corvnox_text::Cluster;
use corvnox_types::Attrs;

use crate::screen::charset::Charsets;
use crate::screen::damage::Damage;
use crate::screen::grid::Grid;
use crate::screen::modes::Modes;
use crate::screen::scrollback::Scrollback;
use crate::screen::state::Screen;

impl Screen {
    pub(crate) fn reset_hard(&mut self) {
        let cols = self.grid.cols;
        let rows = self.grid.rows;
        let scrollback_lines = self.scrollback.max_lines();
        self.grid = Grid::new(cols, rows);
        self.saved_main = None;
        self.attrs = Attrs::default();
        self.saved_cursor = None;
        self.charsets = Charsets::default();
        self.clusters = corvnox_text::ClusterTable::new();
        self.fallback_cluster = self
            .clusters
            .try_intern(Cluster::new('\u{FFFD}'))
            .unwrap_or_default();
        self.scrollback = Scrollback::new(scrollback_lines);
        self.damage = Damage::new(rows);
        self.modes = Modes::default();
        self.palette.reset();
        self.scroll_delta = 0;
    }

    pub(crate) fn soft_reset(&mut self) {
        self.attrs = Attrs::default();
        self.saved_cursor = None;
        self.charsets = Charsets::default();
        self.grid.reset_vertical_margins();
        self.grid.reset_horizontal_margins();
        self.grid.reset_tabs();
        self.grid.clear_wrapped();
        self.grid.pending_wrap = false;
        self.modes.soft_reset();
        self.damage.mark_full();
    }
}
