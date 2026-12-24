// SPDX-License-Identifier: GPL-3.0-or-later

//! C0 control byte execution.

use crate::engine::Engine;
use crate::events::CoreEvent;

pub(crate) fn execute(engine: &mut Engine, byte: u8) {
    match byte {
        0x07 => engine.events.push(CoreEvent::Bell),
        0x08 => engine.screen.backspace(),
        0x09 => engine.screen.tab_forward(1),
        0x0A..=0x0C => engine.screen.line_feed(),
        0x0D => engine.screen.carriage_return(),
        0x0E => engine.screen.charsets.shift_g1 = true,
        0x0F => engine.screen.charsets.shift_g1 = false,
        _ => {}
    }
}
