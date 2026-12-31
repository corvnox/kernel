// SPDX-License-Identifier: GPL-3.0-or-later

//! DECALN alignment fill.

use corvnox_text::Cluster;

use crate::screen::cell::{Cell, CellWidth};
use crate::screen::state::{MAX_CLUSTER_ENTRIES, Screen};

impl Screen {
    pub(crate) fn fill_alignment(&mut self) {
        let rows = self.grid.rows;
        let cols = self.grid.cols;
        let attrs = self.attrs;
        let cluster_id = if self.clusters.len() >= MAX_CLUSTER_ENTRIES {
            self.fallback_cluster
        } else {
            match self.clusters.try_intern(Cluster::new('E')) {
                Ok(id) => id,
                Err(_) => self.fallback_cluster,
            }
        };
        for row in 0..rows {
            for col in 0..cols {
                let _ =
                    self.grid
                        .set_cell(row, col, Cell::new(cluster_id, CellWidth::Narrow, attrs));
            }
        }
        self.grid.cursor.row = 0;
        self.grid.cursor.col = 0;
        self.grid.pending_wrap = false;
        self.grid.clear_wrapped();
        self.damage.mark_full();
    }
}
