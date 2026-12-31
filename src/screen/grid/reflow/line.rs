// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical-line rewrap feeding the packed row queue.

use alloc::vec::Vec;

use crate::screen::cell::{Cell, CellWidth};

use super::cells::{narrow_from, pad_row};
use super::packer::{CursorMap, Packer};

impl Packer {
    pub(crate) fn push_line(&mut self, cells: &[Cell], cursor_offset: Option<usize>) {
        let cols = self.cols;
        let mut current: Vec<Cell> = Vec::new();
        let mut logical = 0usize;
        let mut mapped: Option<(usize, usize, bool)> = None;
        let mut index = 0usize;
        while index < cells.len() {
            let Some(&raw) = cells.get(index) else {
                break;
            };
            let continuation = cells
                .get(index.saturating_add(1))
                .copied()
                .filter(|_| raw.width() == CellWidth::Wide)
                .filter(|next| next.width() == CellWidth::Continuation);
            let is_pair = continuation.is_some();
            let cell =
                if matches!(raw.width(), CellWidth::Wide | CellWidth::Continuation) && !is_pair {
                    narrow_from(raw)
                } else {
                    raw
                };
            let unit_width = if is_pair { 2usize } else { 1usize };
            let fits_pair = is_pair && cols >= 2;

            if current.len() >= cols {
                self.flush(&mut current, true);
            }
            if fits_pair && current.len().saturating_add(2) > cols {
                pad_row(&mut current, cols);
                self.flush(&mut current, true);
            }

            let col = current.len();
            let abs_row = self.total;
            if fits_pair {
                current.push(cell);
                if let Some(next) = continuation {
                    current.push(next);
                }
                if let Some(offset) = cursor_offset {
                    if offset == logical {
                        Self::place_cursor(&mut mapped, abs_row, col);
                    } else if offset == logical.saturating_add(1) {
                        Self::place_cursor(&mut mapped, abs_row, col.saturating_add(1));
                    }
                }
            } else {
                let placed = if is_pair { narrow_from(cell) } else { cell };
                current.push(placed);
                if let Some(offset) = cursor_offset
                    && (offset == logical || (is_pair && offset == logical.saturating_add(1)))
                {
                    Self::place_cursor(&mut mapped, abs_row, col);
                }
            }
            logical = logical.saturating_add(unit_width);
            index = index.saturating_add(if is_pair { 2 } else { 1 });
        }

        if let Some(offset) = cursor_offset
            && mapped.is_none()
        {
            let used = current.len();
            let (col, pending) = if logical == 0 {
                (0, false)
            } else if used >= cols {
                (
                    cols.saturating_sub(1),
                    self.old_pending && offset >= logical,
                )
            } else {
                (used.min(cols.saturating_sub(1)), false)
            };
            mapped = Some((self.total, col, pending));
        }
        self.flush(&mut current, false);
        if let Some((row, col, pending)) = mapped
            && cursor_offset.is_some()
        {
            self.cursor = Some(CursorMap { row, col, pending });
        }
    }
}
