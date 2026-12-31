// SPDX-License-Identifier: GPL-3.0-or-later

//! Cluster attachment to the previously printed cell.

use corvnox_types::CellPos;

use crate::screen::cell::CellWidth;
use crate::screen::state::{MAX_CLUSTER_ENTRIES, Screen};

impl Screen {
    pub(super) fn attach_to_previous(&mut self, ch: char) -> bool {
        let Some(pos) = self.previous_cell_pos() else {
            return false;
        };
        let Some(cell) = self.grid.cell(pos.row, pos.col).copied() else {
            return false;
        };
        let Some(cluster_id) = cell.cluster_id() else {
            return false;
        };
        let Some(cluster) = self.clusters.get(cluster_id).cloned() else {
            return false;
        };
        if self.clusters.len() >= MAX_CLUSTER_ENTRIES {
            return false;
        }
        let old_width = cluster.width();
        let mut updated = cluster;
        if !updated.try_push(ch) {
            return false;
        }
        let new_width = updated.width();
        if new_width >= 2
            && old_width < 2
            && pos.col.saturating_add(1) >= self.right_limit_at(pos.col)
        {
            return false;
        }
        let Ok(new_id) = self.clusters.try_intern(updated) else {
            return false;
        };
        if let Some(target) = self.grid.cell_mut(pos.row, pos.col) {
            target.set_cluster(new_id);
            target.set_width(if new_width >= 2 {
                CellWidth::Wide
            } else {
                CellWidth::Narrow
            });
        }
        if new_width != old_width {
            self.adjust_width_growth(pos, old_width, new_width);
        }
        self.damage.mark_row(pos.row);
        true
    }

    fn previous_cell_pos(&self) -> Option<CellPos> {
        let row = self.grid.cursor.row;
        let base_col = if self.grid.pending_wrap {
            self.grid.cursor.col
        } else if self.grid.cursor.col > 0 {
            self.grid.cursor.col - 1
        } else {
            return None;
        };
        let is_continuation = self
            .grid
            .cell(row, base_col)
            .map(|cell| cell.width() == CellWidth::Continuation)
            .unwrap_or(false);
        let col = if is_continuation {
            base_col.checked_sub(1)?
        } else {
            base_col
        };
        Some(CellPos::new(row, col))
    }
}
