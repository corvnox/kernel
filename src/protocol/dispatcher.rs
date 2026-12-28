// SPDX-License-Identifier: GPL-3.0-or-later

//! VT parser sink implementation for the kernel engine.

use corvnox_vt::{Params, Perform};

use crate::engine::Engine;
use crate::events::{CoreEvent, GraphicsEvent};
use crate::protocol::{control, csi, dcs, esc, osc};

impl Perform for Engine {
    fn print(&mut self, ch: char) {
        self.screen.print_char(ch);
        self.flush_scroll();
    }

    fn execute(&mut self, byte: u8) {
        control::execute(self, byte);
        self.flush_scroll();
    }

    fn csi_dispatch(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        csi::dispatch(self, params, intermediates, private, final_byte);
        self.flush_scroll();
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], final_byte: u8) {
        esc::dispatch(self, intermediates, final_byte);
        self.flush_scroll();
    }

    fn osc_dispatch(&mut self, number: u32, payload: &[u8]) {
        osc::dispatch(self, number, payload);
    }

    fn dcs_hook(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        dcs::hook(self, params, intermediates, private, final_byte);
    }

    fn dcs_put(&mut self, byte: u8) {
        dcs::put(self, byte);
    }

    fn dcs_unhook(&mut self) {
        dcs::unhook(self);
        self.flush_scroll();
    }

    fn dcs_abort(&mut self) {
        dcs::abort(self);
    }

    fn apc_start(&mut self) {
        self.apc
            .start(self.policy.graphics, self.policy.max_graphics_bytes);
    }

    fn apc_put(&mut self, byte: u8) {
        self.apc.put(byte);
    }

    fn apc_end(&mut self) {
        let Some(payload) = self.apc.finish() else {
            return;
        };
        let cursor = self.screen.cursor();
        self.events.push(CoreEvent::Graphics(GraphicsEvent::Kitty {
            payload,
            cursor,
        }));
    }

    fn apc_abort(&mut self) {
        self.apc.abort();
    }
}
