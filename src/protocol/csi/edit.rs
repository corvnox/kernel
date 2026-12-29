// SPDX-License-Identifier: GPL-3.0-or-later

//! Erase, insert/delete and scrolling CSI handlers.

use corvnox_vt::Params;

use crate::engine::Engine;
use crate::events::{CoreEvent, GraphicsEvent};

use super::param::arg;

pub(crate) fn dispatch_erase(engine: &mut Engine, params: &Params, final_byte: u8) {
    match final_byte {
        b'J' => {
            let mode = params.value(0, 0);
            engine.screen.erase_display(mode);
            if engine.policy.graphics && matches!(mode, 2 | 3) {
                engine
                    .events
                    .push(CoreEvent::Graphics(GraphicsEvent::Clear));
            }
        }
        b'K' => engine.screen.erase_line(params.value(0, 0)),
        b'X' => engine.screen.erase_chars(arg(params, 0, 1).max(1)),
        _ => {}
    }
}

pub(crate) fn dispatch_chars(engine: &mut Engine, params: &Params, final_byte: u8) {
    let count = arg(params, 0, 1).max(1);
    match final_byte {
        b'@' => engine.screen.insert_chars(count),
        b'P' => engine.screen.delete_chars(count),
        _ => {}
    }
}

pub(crate) fn dispatch_lines(engine: &mut Engine, params: &Params, final_byte: u8) {
    let count = arg(params, 0, 1).max(1);
    match final_byte {
        b'L' => engine.screen.insert_lines(count),
        b'M' => engine.screen.delete_lines(count),
        b'S' => engine.screen.scroll_up_lines(count),
        b'T' => engine.screen.scroll_down_lines(count),
        _ => {}
    }
}

pub(crate) fn set_margins(engine: &mut Engine, params: &Params) {
    if params.is_empty() {
        engine.screen.reset_scroll_region();
        return;
    }
    let rows = engine.screen.grid.rows;
    let top = arg(params, 0, 1).max(1).saturating_sub(1);
    let bottom = arg(params, 1, rows)
        .max(1)
        .saturating_sub(1)
        .min(rows.saturating_sub(1));
    engine.screen.set_scroll_region(top, bottom);
}

pub(crate) fn set_horizontal_margins(engine: &mut Engine, params: &Params) {
    let cols = engine.screen.grid.cols;
    let left = arg(params, 0, 1);
    let right = arg(params, 1, cols);
    let _ = engine.screen.set_horizontal_margins(left, right);
}
