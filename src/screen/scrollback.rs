// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded primary-screen scrollback storage.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::screen::cell::Cell;

/// Ring-like bounded scrollback queue of cell rows.
#[derive(Clone, Debug)]
pub(crate) struct Scrollback {
    lines: VecDeque<Vec<Cell>>,
    max_lines: usize,
}

impl Scrollback {
    pub(crate) fn new(max_lines: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            max_lines,
        }
    }

    pub(crate) fn max_lines(&self) -> usize {
        self.max_lines
    }

    pub(crate) fn push_row(&mut self, row: Vec<Cell>) {
        if self.max_lines == 0 {
            return;
        }
        if self.lines.len() >= self.max_lines {
            let _ = self.lines.pop_front();
        }
        self.lines.push_back(row);
    }

    pub(crate) fn clear(&mut self) {
        self.lines.clear();
    }

    pub(crate) fn len(&self) -> usize {
        self.lines.len()
    }
}
