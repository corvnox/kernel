// SPDX-License-Identifier: GPL-3.0-or-later

//! Mode sequence dispatch by intermediate and final byte.

use corvnox_vt::Params;

use crate::engine::Engine;

use super::decrqm::decrqm;
use super::private::{restore_private, save_private, set_private};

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
