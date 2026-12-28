// SPDX-License-Identifier: GPL-3.0-or-later

//! ESC sequence handlers.

use crate::engine::Engine;
use crate::events::{CoreEvent, GraphicsEvent};

pub(crate) fn dispatch(engine: &mut Engine, intermediates: &[u8], final_byte: u8) {
    if intermediates.is_empty() {
        match final_byte {
            b'7' => engine.screen.save_cursor(),
            b'8' => engine.screen.restore_cursor(),
            b'D' => engine.screen.index_down(),
            b'E' => {
                engine.screen.index_down();
                engine.screen.carriage_return();
            }
            b'H' => engine.screen.set_tab_stop(),
            b'M' => engine.screen.reverse_index(),
            b'c' => {
                engine.screen.reset_hard();
                if engine.policy.graphics {
                    engine
                        .events
                        .push(CoreEvent::Graphics(GraphicsEvent::Clear));
                }
            }
            b'=' => engine.screen.modes.application_keypad = true,
            b'>' => engine.screen.modes.application_keypad = false,
            b'Z' => crate::protocol::csi::send_da1(engine),
            _ => {}
        }
        return;
    }
    match intermediates {
        b"(" => engine.screen.charsets.set_g0(final_byte),
        b")" => engine.screen.charsets.set_g1(final_byte),
        b"#" if final_byte == b'8' => engine.screen.fill_alignment(),
        _ => {}
    }
}
