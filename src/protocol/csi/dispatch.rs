// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level CSI dispatch by private marker/intermediates/final byte.

use corvnox_vt::Params;

use crate::engine::Engine;

use super::param::arg;
use super::{cursor, decrqcra, edit, modes, queries};

pub(crate) fn dispatch(
    engine: &mut Engine,
    params: &Params,
    intermediates: &[u8],
    private: Option<u8>,
    final_byte: u8,
) {
    match private {
        Some(b'?') => modes::dispatch_private(engine, params, intermediates, final_byte),
        Some(b'>') => queries::dispatch_secondary(engine, params, intermediates, final_byte),
        Some(_) => {}
        None => dispatch_standard(engine, params, intermediates, final_byte),
    }
}

fn dispatch_standard(engine: &mut Engine, params: &Params, intermediates: &[u8], final_byte: u8) {
    if intermediates == b" " && final_byte == b'q' {
        cursor::set_cursor_style(engine, params);
        return;
    }
    if intermediates == b"!" && final_byte == b'p' {
        engine.screen.soft_reset();
        return;
    }
    if intermediates == b"*" && final_byte == b'y' {
        if engine.policy.decrqcra && !engine.reply_budget_exhausted() {
            decrqcra::dispatch(engine, params);
        }
        return;
    }
    if !intermediates.is_empty() {
        return;
    }
    match final_byte {
        b'A' | b'B' | b'C' | b'D' | b'E' | b'F' | b'G' | b'`' | b'd' | b'H' | b'f' => {
            cursor::dispatch(engine, params, final_byte);
        }
        b'J' | b'K' | b'X' => edit::dispatch_erase(engine, params, final_byte),
        b'@' | b'P' => edit::dispatch_chars(engine, params, final_byte),
        b'L' | b'M' | b'S' | b'T' => edit::dispatch_lines(engine, params, final_byte),
        b'r' => edit::set_margins(engine, params),
        b's' => {
            if engine.screen.modes.left_right_margin() {
                edit::set_horizontal_margins(engine, params);
            } else {
                engine.screen.save_cursor();
            }
        }
        b'u' => engine.screen.restore_cursor(),
        b'g' => engine.screen.clear_tab_stop(params.value(0, 0)),
        b'I' => engine.screen.tab_forward(arg(params, 0, 1).max(1)),
        b'Z' => engine.screen.tab_backward(arg(params, 0, 1).max(1)),
        b'm' => crate::protocol::sgr::apply(engine, params),
        b'h' | b'l' => modes::dispatch_ansi(engine, params, final_byte == b'h'),
        b'c' => queries::da1(engine, params),
        b'n' => queries::dsr(engine, params),
        _ => {}
    }
}
