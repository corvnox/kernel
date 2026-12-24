// SPDX-License-Identifier: GPL-3.0-or-later

//! Row-level damage tracking for future renderers.

use alloc::vec;
use alloc::vec::Vec;

/// Tracks which rows changed since the last render.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Damage {
    full: bool,
    rows: Vec<bool>,
}

impl Damage {
    pub(crate) fn new(rows: usize) -> Self {
        Self {
            full: true,
            rows: vec![true; rows],
        }
    }

    pub(crate) fn mark_row(&mut self, row: usize) {
        if let Some(slot) = self.rows.get_mut(row) {
            *slot = true;
        } else {
            self.full = true;
        }
    }

    /// Marks the whole screen dirty.
    pub fn mark_full(&mut self) {
        self.full = true;
    }

    /// Clears all damage after a render pass.
    pub fn clear(&mut self) {
        self.full = false;
        self.rows.fill(false);
    }

    /// Returns `true` when a full redraw is required.
    #[must_use]
    pub fn is_full(&self) -> bool {
        self.full
    }

    /// Returns `true` when `row` is dirty (or when a full redraw is required).
    #[must_use]
    pub fn is_row_dirty(&self, row: usize) -> bool {
        self.full || self.rows.get(row).copied().unwrap_or(false)
    }

    pub(crate) fn resize(&mut self, rows: usize) {
        if self.rows.len() == rows {
            return;
        }
        self.rows.resize(rows, true);
        self.full = true;
    }
}
