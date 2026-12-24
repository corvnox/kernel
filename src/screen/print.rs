// SPDX-License-Identifier: GPL-3.0-or-later

//! Printing graphemes, wrapping, cursor motions and line feeds.

use corvnox_text::{Cluster, char_width};
use corvnox_types::CellPos;

use crate::screen::cell::{Cell, CellWidth};
use crate::screen::state::{MAX_CLUSTER_ENTRIES, Screen};

impl Screen {
    pub(crate) fn print_char(&mut self, ch: char) {
        // Display-level grapheme joining is always applied; `?2027` is tracked
        // separately in Modes for applications negotiating cluster semantics.
        let mapped = self.charsets.map(ch);
        if self.attach_to_previous(mapped) {
            return;
        }
        let raw_width = char_width(mapped);
        let mut width = if raw_width == 0 { 1 } else { raw_width };
        let cols = self.grid.cols;
        if width > 2 {
            width = 2;
        }
        if cols <= 1 && width == 2 {
            width = 1;
        }
        let cluster = Cluster::new(mapped);
        let (cluster_id, width) = if self.clusters.len() >= MAX_CLUSTER_ENTRIES {
            (self.fallback_cluster, 1_u8)
        } else {
            match self.clusters.try_intern(cluster) {
                Ok(id) => (id, width),
                Err(_) => (self.fallback_cluster, 1_u8),
            }
        };

        if self.grid.pending_wrap {
            self.wrap_next_line();
        }
        let mut right = self.right_limit();
        if width == 2 && self.grid.cursor.col.saturating_add(1) >= right {
            if self.modes.auto_wrap {
                self.write_print_placeholder();
                self.wrap_next_line();
                right = self.right_limit();
            } else {
                return;
            }
        }
        if width == 2 && self.grid.cursor.col.saturating_add(1) >= right {
            return;
        }

        if self.modes.insert_mode {
            self.insert_chars(usize::from(width));
        }

        let row = self.grid.cursor.row;
        let col = self.grid.cursor.col;
        let attrs = self.attrs;
        self.clear_wide_overlap(row, col, usize::from(width));

        let cell_width = if width == 2 {
            CellWidth::Wide
        } else {
            CellWidth::Narrow
        };
        let _ = self
            .grid
            .set_cell(row, col, Cell::new(cluster_id, cell_width, attrs));
        if width == 2 {
            let _ = self
                .grid
                .set_cell(row, col.saturating_add(1), Cell::continuation(attrs));
        }
        self.damage.mark_row(row);

        let next = col.saturating_add(usize::from(width));
        if next >= right {
            self.grid.cursor.col = right.saturating_sub(1);
            self.grid.pending_wrap = self.modes.auto_wrap;
        } else {
            self.grid.cursor.col = next;
            self.grid.pending_wrap = false;
        }
    }

    fn attach_to_previous(&mut self, ch: char) -> bool {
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

    fn adjust_width_growth(&mut self, pos: CellPos, old_width: u8, new_width: u8) {
        let limit = self.right_limit_at(pos.col);
        if new_width < 2 || old_width >= 2 || pos.col.saturating_add(1) >= limit {
            return;
        }
        let attrs = self
            .grid
            .cell(pos.row, pos.col)
            .map(Cell::attrs)
            .unwrap_or_default();
        let _ = self.grid.set_cell(
            pos.row,
            pos.col.saturating_add(1),
            Cell::continuation(attrs),
        );
        if self.grid.cursor.row == pos.row
            && self.grid.cursor.col == pos.col.saturating_add(1)
            && !self.grid.pending_wrap
        {
            let next = pos.col.saturating_add(2);
            if next >= limit {
                self.grid.cursor.col = limit.saturating_sub(1);
                self.grid.pending_wrap = true;
            } else {
                self.grid.cursor.col = next;
                self.grid.pending_wrap = false;
            }
        }
    }

    fn wrap_next_line(&mut self) {
        let row = self.grid.cursor.row;
        self.grid.set_wrapped(row, true);
        self.index_down();
        self.grid.cursor.col = self.grid.left_margin;
        self.grid.pending_wrap = false;
    }
}
