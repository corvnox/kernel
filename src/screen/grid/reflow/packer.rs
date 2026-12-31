// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded row deque and cursor mapping state for reflow packing.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::screen::cell::Cell;

use super::cells::pad_row;

/// One packed row of the reflowed output.
#[derive(Clone, Debug)]
pub(crate) struct ReflowRow {
    pub(crate) cells: Vec<Cell>,
    pub(crate) wrapped: bool,
}

/// Absolute reflowed cursor position.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CursorMap {
    pub(crate) row: usize,
    pub(crate) col: usize,
    pub(crate) pending: bool,
}

/// Packs logical lines into bounded rows while tracking the cursor.
pub(crate) struct Packer {
    pub(super) cols: usize,
    pub(super) cap: usize,
    pub(super) rows: VecDeque<ReflowRow>,
    pub(super) total: usize,
    pub(super) old_pending: bool,
    pub(super) cursor: Option<CursorMap>,
}

impl Packer {
    pub(crate) fn new(cols: usize, cap: usize, old_pending: bool) -> Self {
        Self {
            cols: cols.max(1),
            cap: cap.max(1),
            rows: VecDeque::new(),
            total: 0,
            old_pending,
            cursor: None,
        }
    }

    pub(super) fn push_row(&mut self, mut row: Vec<Cell>, wrapped: bool) {
        pad_row(&mut row, self.cols);
        self.rows.push_back(ReflowRow {
            cells: row,
            wrapped,
        });
        if self.rows.len() > self.cap {
            let _ = self.rows.pop_front();
        }
        self.total = self.total.saturating_add(1);
    }

    pub(super) fn flush(&mut self, current: &mut Vec<Cell>, wrapped: bool) {
        let row = core::mem::take(current);
        self.push_row(row, wrapped);
    }

    pub(super) fn place_cursor(mapped: &mut Option<(usize, usize, bool)>, row: usize, col: usize) {
        if mapped.is_none() {
            *mapped = Some((row, col, false));
        }
    }

    pub(crate) fn finish(self) -> (VecDeque<ReflowRow>, usize, Option<CursorMap>) {
        (self.rows, self.total, self.cursor)
    }
}
