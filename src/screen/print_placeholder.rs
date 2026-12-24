// SPDX-License-Identifier: GPL-3.0-or-later

//! Narrow placeholder written when a wide glyph wraps at a margin.

use corvnox_text::Cluster;

use crate::screen::cell::{Cell, CellWidth};
use crate::screen::state::{MAX_CLUSTER_ENTRIES, Screen};

impl Screen {
    pub(crate) fn write_print_placeholder(&mut self) {
        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        let attrs = self.attrs;
        let cluster_id = if self.clusters.len() >= MAX_CLUSTER_ENTRIES {
            self.fallback_cluster
        } else {
            match self.clusters.try_intern(Cluster::new(' ')) {
                Ok(id) => id,
                Err(_) => self.fallback_cluster,
            }
        };
        self.clear_wide_overlap(row, col, 1);
        let _ = self
            .grid
            .set_cell(row, col, Cell::new(cluster_id, CellWidth::Narrow, attrs));
        self.damage.mark_row(row);
    }
}
