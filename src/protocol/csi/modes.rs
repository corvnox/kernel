// SPDX-License-Identifier: GPL-3.0-or-later

//! DEC/ANSI mode set/reset, mode save/restore and DECRQM replies.

use alloc::format;
use corvnox_vt::Params;

use crate::engine::Engine;

pub(crate) fn dispatch_private(
    engine: &mut Engine,
    params: &Params,
    intermediates: &[u8],
    final_byte: u8,
) {
    if intermediates == b"$" && final_byte == b'p' {
        decrqm(engine, params);
        return;
    }
    if !intermediates.is_empty() {
        return;
    }
    match final_byte {
        b'h' => apply_private(engine, params, true),
        b'l' => apply_private(engine, params, false),
        b's' => save_private(engine, params),
        b'r' => restore_private(engine, params),
        _ => {}
    }
}

pub(crate) fn dispatch_ansi(engine: &mut Engine, params: &Params, enabled: bool) {
    for values in params.iter() {
        if let Some(&mode) = values.first() {
            let _ = engine.screen.modes.set_ansi(mode, enabled);
        }
    }
}

fn apply_private(engine: &mut Engine, params: &Params, enabled: bool) {
    for values in params.iter() {
        if let Some(&mode) = values.first() {
            set_private(engine, mode, enabled);
        }
    }
}

fn set_private(engine: &mut Engine, mode: u32, enabled: bool) {
    match mode {
        47 | 1047 => {
            if enabled {
                engine.screen.enter_alt(false);
            } else {
                engine.screen.exit_alt();
            }
        }
        1048 => {
            if enabled {
                engine.screen.save_cursor();
            } else {
                engine.screen.restore_cursor();
            }
        }
        1049 => {
            if enabled {
                engine.screen.enter_alt(true);
            } else {
                engine.screen.exit_alt();
                engine.screen.restore_cursor();
            }
        }
        6 => {
            if engine.screen.modes.origin_mode() != enabled {
                let _ = engine.screen.modes.set_private(6, enabled);
                engine.screen.home_cursor();
            }
        }
        69 => {
            if !enabled {
                engine.screen.reset_horizontal_margins();
            }
            let _ = engine.screen.modes.set_private(69, enabled);
        }
        _ => {
            let _ = engine.screen.modes.set_private(mode, enabled);
        }
    }
}

fn save_private(engine: &mut Engine, params: &Params) {
    for values in params.iter() {
        if let Some(&mode) = values.first() {
            engine.screen.modes.save_private(mode);
        }
    }
}

fn restore_private(engine: &mut Engine, params: &Params) {
    for values in params.iter() {
        if let Some(&mode) = values.first() {
            engine.screen.modes.restore_private(mode);
        }
    }
}

fn decrqm(engine: &mut Engine, params: &Params) {
    for values in params.iter().take(8) {
        let Some(&mode) = values.first() else {
            continue;
        };
        let pm = match mode_state(engine, mode) {
            Some(true) => 1,
            Some(false) => 2,
            None => 0,
        };
        let reply = format!("\x1b[?{mode};{pm}$y").into_bytes();
        engine.push_reply(reply);
    }
}

fn mode_state(engine: &Engine, mode: u32) -> Option<bool> {
    match mode {
        47 | 1047 | 1049 => Some(engine.screen.alt_active()),
        1048 => Some(engine.screen.saved_cursor_present()),
        _ => engine.screen.modes.private_state(mode),
    }
}
