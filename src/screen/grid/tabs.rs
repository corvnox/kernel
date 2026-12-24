// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab stop operations.

use alloc::vec::Vec;

use crate::screen::grid::model::Grid;

pub(crate) fn default_tabs(cols: usize) -> Vec<bool> {
    (0..cols).map(|col| col > 0 && col % 8 == 0).collect()
}

impl Grid {
    pub(crate) fn reset_tabs(&mut self) {
        self.tabs = default_tabs(self.cols);
    }

    pub(crate) fn set_tab(&mut self, col: usize) {
        if let Some(stop) = self.tabs.get_mut(col) {
            *stop = true;
        }
    }

    pub(crate) fn clear_tab(&mut self, col: usize) {
        if let Some(stop) = self.tabs.get_mut(col) {
            *stop = false;
        }
    }

    pub(crate) fn clear_all_tabs(&mut self) {
        self.tabs.fill(false);
    }

    pub(crate) fn next_tab_stop(&self, col: usize) -> usize {
        let mut current = col.saturating_add(1);
        while current < self.cols {
            if self.tabs.get(current).copied().unwrap_or(false) {
                return current;
            }
            current = current.saturating_add(1);
        }
        self.cols.saturating_sub(1)
    }

    pub(crate) fn previous_tab_stop(&self, col: usize, limit: usize) -> usize {
        let mut current = col.min(self.cols);
        let floor = limit.min(current);
        while current > floor {
            current -= 1;
            if self.tabs.get(current).copied().unwrap_or(false) {
                return current;
            }
        }
        floor
    }
}
