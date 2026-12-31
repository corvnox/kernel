// SPDX-License-Identifier: GPL-3.0-or-later

//! Joining scrollback and grid rows into logical lines for reflow.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::screen::cell::Cell;
use crate::screen::grid::{Grid, Packer, trimmed_len};
use crate::screen::scrollback::{ScrollRow, Scrollback};

use super::finish::materialize;

pub(super) fn reflow_combined(
    main: Grid,
    old_sb: VecDeque<ScrollRow>,
    new_cols: usize,
    new_rows: usize,
    max_lines: usize,
    scrollback: &mut Scrollback,
) -> Grid {
    let old_rows = main.rows;
    let old_cursor = main.cursor;
    let old_pending = main.pending_wrap;
    let sb_len = old_sb.len();
    let cursor_row = sb_len.saturating_add(old_cursor.row);
    let cap = new_rows.saturating_add(max_lines);
    let mut packer = Packer::new(new_cols, cap, old_pending);
    let mut line: Vec<Cell> = Vec::new();
    let mut line_index = 0usize;
    let mut cursor_line: Option<usize> = None;
    let mut cursor_offset: Option<usize> = None;
    let mut open = false;

    let total_rows = sb_len.saturating_add(old_rows);
    for row_index in 0..total_rows {
        let (cells, wrapped): (&[Cell], bool) = if row_index < sb_len {
            match old_sb.get(row_index) {
                Some(row) => (row.cells.as_slice(), row.wrapped),
                None => (&[], false),
            }
        } else {
            let grid_row = row_index.saturating_sub(sb_len);
            match main.row_slice(grid_row) {
                Some(cells) => (cells, main.row_wrapped(grid_row)),
                None => (&[], false),
            }
        };
        let end = trimmed_len(cells);
        let segment = cells.get(..end).unwrap_or(&[]);
        if row_index == cursor_row {
            let start = line.len();
            let adjusted = if old_pending {
                old_cursor.col.saturating_add(1)
            } else {
                old_cursor.col
            };
            let within = adjusted.min(end);
            cursor_offset = Some(start.saturating_add(within));
            cursor_line = Some(line_index);
        }
        line.extend_from_slice(segment);
        open = true;
        if !wrapped {
            let offset = if cursor_line == Some(line_index) {
                cursor_offset
            } else {
                None
            };
            packer.push_line(&line, offset);
            line.clear();
            line_index = line_index.saturating_add(1);
            open = false;
        }
    }
    if open {
        let offset = if cursor_line == Some(line_index) {
            cursor_offset
        } else {
            None
        };
        packer.push_line(&line, offset);
    }

    let (kept, produced_total, cursor_map) = packer.finish();
    materialize(
        kept,
        produced_total,
        cursor_map,
        main.cursor,
        new_cols,
        new_rows,
        scrollback,
    )
}
