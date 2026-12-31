// SPDX-License-Identifier: GPL-3.0-or-later

//! Private mode apply, save and restore operations.

use corvnox_vt::Params;

use crate::engine::Engine;

pub(super) fn set_private(engine: &mut Engine, mode: u32, enabled: bool) {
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

pub(super) fn save_private(engine: &mut Engine, params: &Params) {
    for values in params.iter() {
        if let Some(&mode) = values.first() {
            engine.screen.modes.save_private(mode);
        }
    }
}

pub(super) fn restore_private(engine: &mut Engine, params: &Params) {
    for values in params.iter() {
        if let Some(&mode) = values.first() {
            engine.screen.modes.restore_private(mode);
        }
    }
}
