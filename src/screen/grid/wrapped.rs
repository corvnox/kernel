// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-row soft-wrap flags and margin predicates.

use crate::screen::grid::model::Grid;

impl Grid {
    pub(crate) fn row_wrapped(&self, row: usize) -> bool {
        self.wrapped.get(row).copied().unwrap_or(false)
    }

    pub(crate) fn set_wrapped(&mut self, row: usize, value: bool) {
        if let Some(slot) = self.wrapped.get_mut(row) {
            *slot = value;
        }
    }

    pub(crate) fn clear_wrapped(&mut self) {
        self.wrapped.fill(false);
    }

    pub(crate) fn has_full_margins(&self) -> bool {
        self.scroll_top == 0
            && self.scroll_bottom == self.rows.saturating_sub(1)
            && self.left_margin == 0
            && self.right_margin == self.cols.saturating_sub(1)
    }
}
