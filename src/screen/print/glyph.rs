// SPDX-License-Identifier: GPL-3.0-or-later

//! Grapheme printing and cursor advance.

use corvnox_text::{Cluster, char_width};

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
}
