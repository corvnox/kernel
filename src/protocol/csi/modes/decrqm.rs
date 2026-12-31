// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQM mode-status replies.

use alloc::format;
use corvnox_vt::Params;

use crate::engine::Engine;

pub(super) fn decrqm(engine: &mut Engine, params: &Params) {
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
