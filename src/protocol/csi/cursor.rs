// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor positioning and DECSCUSR handlers.

use corvnox_vt::Params;

use crate::engine::Engine;

use super::param::arg;

pub(crate) fn dispatch(engine: &mut Engine, params: &Params, final_byte: u8) {
    match final_byte {
        b'A' => move_up(engine, arg(params, 0, 1).max(1)),
        b'B' => move_down(engine, arg(params, 0, 1).max(1)),
        b'C' => move_right(engine, arg(params, 0, 1).max(1)),
        b'D' => move_left(engine, arg(params, 0, 1).max(1)),
        b'E' => {
            move_down(engine, arg(params, 0, 1).max(1));
            engine.screen.carriage_return();
        }
        b'F' => {
            move_up(engine, arg(params, 0, 1).max(1));
            engine.screen.carriage_return();
        }
        b'G' | b'`' => set_column(engine, arg(params, 0, 1).max(1)),
        b'd' => set_row(engine, arg(params, 0, 1).max(1)),
        b'H' | b'f' => set_position(engine, params),
        _ => {}
    }
}

pub(crate) fn set_cursor_style(engine: &mut Engine, params: &Params) {
    let value = params.value(0, 0);
    engine.screen.modes.cursor_style = if value <= 6 {
        u8::try_from(value).unwrap_or(0)
    } else {
        0
    };
}

fn move_up(engine: &mut Engine, count: usize) {
    let grid = &mut engine.screen.grid;
    let row = grid.cursor.row;
    let top = if row >= grid.scroll_top {
        grid.scroll_top
    } else {
        0
    };
    grid.cursor.row = row.saturating_sub(count).max(top);
    grid.pending_wrap = false;
}

fn move_down(engine: &mut Engine, count: usize) {
    let grid = &mut engine.screen.grid;
    let row = grid.cursor.row;
    let bottom = if row <= grid.scroll_bottom {
        grid.scroll_bottom
    } else {
        grid.rows.saturating_sub(1)
    };
    grid.cursor.row = row.saturating_add(count).min(bottom);
    grid.pending_wrap = false;
}

fn move_right(engine: &mut Engine, count: usize) {
    let last = engine.screen.right_limit().saturating_sub(1);
    let grid = &mut engine.screen.grid;
    grid.cursor.col = grid.cursor.col.saturating_add(count).min(last);
    grid.pending_wrap = false;
}

fn move_left(engine: &mut Engine, count: usize) {
    let limit = engine.screen.left_limit();
    let grid = &mut engine.screen.grid;
    grid.cursor.col = grid.cursor.col.saturating_sub(count).max(limit);
    grid.pending_wrap = false;
}

fn set_column(engine: &mut Engine, column: usize) {
    engine
        .screen
        .set_indexed_cursor(None, Some(column.saturating_sub(1)));
}

fn set_row(engine: &mut Engine, row: usize) {
    engine
        .screen
        .set_indexed_cursor(Some(row.saturating_sub(1)), None);
}

fn set_position(engine: &mut Engine, params: &Params) {
    let row = arg(params, 0, 1).max(1).saturating_sub(1);
    let col = arg(params, 1, 1).max(1).saturating_sub(1);
    engine.screen.set_indexed_cursor(Some(row), Some(col));
}
