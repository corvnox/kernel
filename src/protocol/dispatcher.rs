// SPDX-License-Identifier: GPL-3.0-or-later

//! VT parser sink implementation for the kernel engine.

use corvnox_vt::{Params, Perform};

use crate::engine::Engine;
use crate::protocol::{control, csi, esc, osc};

impl Perform for Engine {
    fn print(&mut self, ch: char) {
        self.screen.print_char(ch);
    }

    fn execute(&mut self, byte: u8) {
        control::execute(self, byte);
    }

    fn csi_dispatch(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        csi::dispatch(self, params, intermediates, private, final_byte);
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], final_byte: u8) {
        esc::dispatch(self, intermediates, final_byte);
    }

    fn osc_dispatch(&mut self, number: u32, payload: &[u8]) {
        osc::dispatch(self, number, payload);
    }
}
