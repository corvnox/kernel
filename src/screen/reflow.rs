// SPDX-License-Identifier: GPL-3.0-or-later

//! Primary-screen reflow on resize: join wrapped rows, rewrap and repack.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use crate::screen::cell::Cell;
use crate::screen::grid::{Grid, Packer, trimmed_len};
use crate::screen::scrollback::{ScrollRow, Scrollback};

/// Resizes the primary grid and scrollback, reflowing when margins are full.
pub(crate) fn resize_primary(
    mut main: Grid,
    scrollback: &mut Scrollback,
    cols: usize,
    rows: usize,
) -> Grid {
    let new_cols = cols.max(1);
    let new_rows = rows.max(1);
    if (main.cols == new_cols && main.rows == new_rows) || !main.has_full_margins() {
        main.resize(new_cols, new_rows);
        scrollback.resize_cols(new_cols);
        return main;
    }
    let max_lines = scrollback.max_lines();
    let old_sb = scrollback.take_rows();
    reflow_combined(main, old_sb, new_cols, new_rows, max_lines, scrollback)
}

fn reflow_combined(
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
    let mut grid_has_content = false;
    for row in 0..old_rows {
        if main
            .row_slice(row)
            .map(|cells| trimmed_len(cells) > 0)
            .unwrap_or(false)
        {
            grid_has_content = true;
            break;
        }
    }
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

    let (mut kept, mut produced_total, cursor_map) = packer.finish();
    if grid_has_content {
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
    }
    let grid_start_abs = produced_total.saturating_sub(new_rows);
    let scroll_count = kept.len().saturating_sub(new_rows);
    let mut new_lines: VecDeque<ScrollRow> = VecDeque::new();
    for _ in 0..scroll_count {
        if let Some(row) = kept.pop_front() {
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
    old_cursor: crate::screen::cursor::Cursor,
    new_rows: usize,
    new_cols: usize,
    cursor_map: Option<crate::screen::grid::CursorMap>,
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
