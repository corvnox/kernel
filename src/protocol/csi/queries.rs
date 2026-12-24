// SPDX-License-Identifier: GPL-3.0-or-later

//! Device status, device attributes, DSR and XTVERSION replies.

use alloc::format;
use corvnox_vt::Params;

use crate::engine::Engine;

pub(crate) fn send_da1(engine: &mut Engine) {
    engine.push_reply(b"\x1b[?1;2c".to_vec());
}

pub(crate) fn da1(engine: &mut Engine, params: &Params) {
    if params.is_empty() || params.value(0, 0) == 0 {
        send_da1(engine);
    }
}

pub(crate) fn dispatch_secondary(
    engine: &mut Engine,
    params: &Params,
    intermediates: &[u8],
    final_byte: u8,
) {
    if !intermediates.is_empty() {
        return;
    }
    match final_byte {
        b'c' => engine.push_reply(b"\x1b[>0;100;0c".to_vec()),
        b'q' if params.value(0, 0) == 0 => {
            engine.push_reply(b"\x1bP>|corvnox-kernel(0.1.0)\x1b\\".to_vec());
        }
        _ => {}
    }
}

pub(crate) fn dsr(engine: &mut Engine, params: &Params) {
    match params.value(0, 0) {
        5 => engine.push_reply(b"\x1b[0n".to_vec()),
        6 => {
            let grid = &engine.screen.grid;
            let row = if engine.screen.modes.origin_mode {
                grid.cursor
                    .row
                    .saturating_sub(grid.scroll_top)
                    .saturating_add(1)
            } else {
                grid.cursor.row.saturating_add(1)
            };
            let col = if engine.screen.modes.origin_mode {
                grid.cursor
                    .col
                    .saturating_sub(grid.left_margin)
                    .saturating_add(1)
            } else {
                grid.cursor.col.saturating_add(1)
            };
            let reply = format!("\x1b[{row};{col}R").into_bytes();
            engine.push_reply(reply);
        }
        _ => {}
    }
}
