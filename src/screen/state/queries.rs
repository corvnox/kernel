// SPDX-License-Identifier: GPL-3.0-or-later

//! Screen read accessors and palette queries.

use alloc::string::String;

use corvnox_types::{CellPos, CellSize};

use crate::screen::cell::Cell;
use crate::screen::damage::Damage;
use crate::screen::state::Screen;

impl Screen {
    /// Returns the grid dimensions in cells.
    #[must_use]
    pub fn size(&self) -> CellSize {
        CellSize::new(self.grid.rows, self.grid.cols)
    }

    /// Returns the current cursor position (zero-based).
    #[must_use]
    pub fn cursor(&self) -> CellPos {
        self.grid.cursor.pos()
    }

    /// Returns the cluster text at `pos` for a leading/narrow printed cell.
    #[must_use]
    pub fn text_at(&self, pos: CellPos) -> Option<&str> {
        let cell = self.grid.cell(pos.row, pos.col)?;
        let cluster = cell.cluster_id()?;
        self.clusters.get(cluster).map(corvnox_text::Cluster::text)
    }

    /// Returns a row's text: blank cells become spaces, continuations are skipped.
    #[must_use]
    pub fn row_text(&self, row: usize) -> String {
        let mut output = String::new();
        if row >= self.grid.rows {
            return output;
        }
        for col in 0..self.grid.cols {
            let Some(cell) = self.grid.cell(row, col) else {
                continue;
            };
            match cell.width() {
                crate::screen::CellWidth::Continuation => {}
                _ => match cell.cluster_id().and_then(|id| self.clusters.get(id)) {
                    Some(cluster) => output.push_str(cluster.text()),
                    None => output.push(' '),
                },
            }
        }
        output
    }

    /// Returns `true` when `row` is soft-wrapped into the following row.
    #[must_use]
    pub fn row_wrapped(&self, row: usize) -> bool {
        self.grid.row_wrapped(row)
    }

    /// Returns the cell at `pos`, if within the active grid.
    #[must_use]
    pub fn cell(&self, pos: CellPos) -> Option<&Cell> {
        self.grid.cell(pos.row, pos.col)
    }

    /// Returns `true` while the alternate screen is active.
    #[must_use]
    pub fn alt_active(&self) -> bool {
        self.saved_main.is_some()
    }

    /// Returns current row damage information.
    #[must_use]
    pub fn damage(&self) -> &Damage {
        &self.damage
    }
}
