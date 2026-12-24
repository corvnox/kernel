// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical-line packing for resize reflow.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use corvnox_types::Attrs;

use crate::screen::cell::{Cell, CellWidth};

/// Returns `true` for a cell that carries no content or attributes.
pub(crate) fn is_untouched_blank(cell: &Cell) -> bool {
    cell.cluster_id().is_none()
        && cell.width() != CellWidth::Continuation
        && cell.attrs() == Attrs::default()
}

/// Length of `cells` after trimming trailing untouched blanks.
pub(crate) fn trimmed_len(cells: &[Cell]) -> usize {
    let mut len = cells.len();
    while len > 0 {
        let keep = cells.get(len - 1).map(|cell| !is_untouched_blank(cell));
        if keep.unwrap_or(false) {
            break;
        }
        len -= 1;
    }
    len
}

fn narrow_from(cell: Cell) -> Cell {
    match cell.cluster_id() {
        Some(id) => Cell::new(id, CellWidth::Narrow, cell.attrs()),
        None => Cell::blank(cell.attrs()),
    }
}

fn pad_row(row: &mut Vec<Cell>, cols: usize) {
    while row.len() < cols {
        row.push(Cell::blank(Attrs::default()));
    }
}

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
    cols: usize,
    cap: usize,
    rows: VecDeque<ReflowRow>,
    total: usize,
    old_pending: bool,
    cursor: Option<CursorMap>,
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

    fn push_row(&mut self, mut row: Vec<Cell>, wrapped: bool) {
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

    fn flush(&mut self, current: &mut Vec<Cell>, wrapped: bool) {
        let row = core::mem::take(current);
        self.push_row(row, wrapped);
    }

    fn place_cursor(mapped: &mut Option<(usize, usize, bool)>, row: usize, col: usize) {
        if mapped.is_none() {
            *mapped = Some((row, col, false));
        }
    }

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

    pub(crate) fn finish(self) -> (VecDeque<ReflowRow>, usize, Option<CursorMap>) {
        (self.rows, self.total, self.cursor)
    }
}
