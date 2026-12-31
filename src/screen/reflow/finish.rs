// SPDX-License-Identifier: GPL-3.0-or-later

//! Emitting packed reflow rows into the grid and scrollback.

use alloc::collections::VecDeque;

use crate::screen::cursor::Cursor;
use crate::screen::grid::{CursorMap, Grid, ReflowRow, trimmed_len};
use crate::screen::scrollback::{ScrollRow, Scrollback};

pub(super) fn materialize(
    mut kept: VecDeque<ReflowRow>,
    mut produced_total: usize,
    cursor_map: Option<CursorMap>,
    old_cursor: Cursor,
    new_cols: usize,
    new_rows: usize,
    scrollback: &mut Scrollback,
) -> Grid {
    while produced_total > new_rows {
        let trailing_blank = kept
            .back()
            .map(|row| trimmed_len(&row.cells) == 0)
            .unwrap_or(false);
        if !trailing_blank {
            break;
        }
        let _ = kept.pop_back();
        produced_total = produced_total.saturating_sub(1);
    }
    let scroll_count = kept.len().saturating_sub(new_rows);
    let grid_start_abs = scroll_count;
    let mut new_lines: VecDeque<ScrollRow> = VecDeque::new();
    let mut saw_content = false;
    for _ in 0..scroll_count {
        let Some(row) = kept.pop_front() else {
            break;
        };
        let blank = trimmed_len(&row.cells) == 0;
        if !blank {
            saw_content = true;
        }
        if saw_content || !blank {
            new_lines.push_back(ScrollRow {
                cells: row.cells,
                wrapped: row.wrapped,
            });
        }
    }
    let mut grid = Grid::new(new_cols, new_rows);
    for row_index in 0..new_rows {
        let Some(row) = kept.pop_front() else {
            break;
        };
        let _ = grid.set_row(row_index, &row.cells);
        grid.set_wrapped(row_index, row.wrapped);
    }
    apply_cursor(
        &mut grid,
        old_cursor,
        new_rows,
        new_cols,
        cursor_map,
        grid_start_abs,
    );
    scrollback.replace_rows(new_lines);
    grid
}

fn apply_cursor(
    grid: &mut Grid,
    old_cursor: Cursor,
    new_rows: usize,
    new_cols: usize,
    cursor_map: Option<CursorMap>,
    grid_start_abs: usize,
) {
    if let Some(mapped) = cursor_map {
        let row = mapped.row.saturating_sub(grid_start_abs);
        grid.cursor.row = row.min(new_rows.saturating_sub(1));
        grid.cursor.col = mapped.col.min(new_cols.saturating_sub(1));
        grid.pending_wrap = mapped.pending && grid.cursor.col == new_cols.saturating_sub(1);
    } else {
        grid.cursor.row = old_cursor.row.min(new_rows.saturating_sub(1));
        grid.cursor.col = old_cursor.col.min(new_cols.saturating_sub(1));
        grid.pending_wrap = false;
    }
}
