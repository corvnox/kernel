// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only scrollback row access for hosts and renderers.
//!
//! Rows are zero-based from the oldest retained history row (`0`) to the row
//! just above the active grid (`scrollback_len() - 1`). Lookups are bounded,
//! borrow stored cells without allocation, and never mutate scrollback or the
//! active grid. The kernel keeps no viewport/scroll-offset state; consumers
//! combine these rows with active `Screen` rows as needed.

use alloc::string::String;

use crate::screen::cell::{Cell, CellWidth};
use crate::screen::state::Screen;

impl Screen {
    /// Returns the number of stored scrollback rows.
    ///
    /// Row `0` is the oldest retained row; `scrollback_len() - 1` is the newest
    /// row directly above active row `0`. Scrollback is bounded by the
    /// configured line cap and FIFO-evicted from the oldest row.
    #[must_use]
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }

    /// Returns the stored cell at scrollback `(row, col)`, if in bounds.
    ///
    /// `row` is zero-based from the oldest retained history row. The returned
    /// cell preserves its attributes, width class (`Narrow`, `Wide`, or
    /// `Continuation`), and interned cluster reference; no allocation happens.
    #[must_use]
    pub fn scrollback_cell(&self, row: usize, col: usize) -> Option<&Cell> {
        self.scrollback.cell(row, col)
    }

    /// Returns the cluster text at scrollback `(row, col)`, if it holds one.
    ///
    /// Mirrors [`Screen::text_at`]: blank cells, continuation cells, and
    /// out-of-bounds coordinates return `None`.
    #[must_use]
    pub fn scrollback_text_at(&self, row: usize, col: usize) -> Option<&str> {
        let cell = self.scrollback.cell(row, col)?;
        let cluster = cell.cluster_id()?;
        self.clusters.get(cluster).map(corvnox_text::Cluster::text)
    }

    /// Returns `true` when scrollback `row` is soft-wrapped into the next row.
    ///
    /// Out-of-bounds rows return `false`.
    #[must_use]
    pub fn scrollback_row_wrapped(&self, row: usize) -> bool {
        self.scrollback.row_wrapped(row)
    }

    /// Returns one scrollback row's text: blanks become spaces, continuations
    /// are skipped, and out-of-bounds rows return an empty string.
    ///
    /// Mirrors [`Screen::row_text`] for history rows and allocates only the
    /// returned string; cell lookups use [`Screen::scrollback_cell`].
    #[must_use]
    pub fn scrollback_row_text(&self, row: usize) -> String {
        let mut output = String::new();
        let Some(line) = self.scrollback.row(row) else {
            return output;
        };
        for cell in &line.cells {
            match cell.width() {
                CellWidth::Continuation => {}
                _ => match cell.cluster_id().and_then(|id| self.clusters.get(id)) {
                    Some(cluster) => output.push_str(cluster.text()),
                    None => output.push(' '),
                },
            }
        }
        output
    }
}
