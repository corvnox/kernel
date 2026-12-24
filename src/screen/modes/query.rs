// SPDX-License-Identifier: GPL-3.0-or-later

//! Mode state queries.

use crate::screen::modes::model::{Modes, MouseMode};

impl Modes {
    pub(crate) fn private_state(&self, mode: u32) -> Option<bool> {
        match mode {
            1 => Some(self.application_cursor_keys),
            6 => Some(self.origin_mode),
            7 => Some(self.auto_wrap),
            12 => Some(self.cursor_blink),
            25 => Some(self.cursor_visible),
            69 => Some(self.left_right_margin),
            9 => Some(self.mouse_mode == MouseMode::X10),
            1000 => Some(self.mouse_mode == MouseMode::Normal),
            1002 => Some(self.mouse_mode == MouseMode::ButtonEvent),
            1003 => Some(self.mouse_mode == MouseMode::AnyEvent),
            1004 => Some(self.focus_events),
            1005 => Some(self.mouse_utf8),
            1006 => Some(self.mouse_sgr),
            1015 => Some(self.mouse_urxvt),
            1016 => Some(self.mouse_pixel),
            2004 => Some(self.bracketed_paste),
            2026 => Some(self.sync_output),
            2027 => Some(self.grapheme_clustering),
            _ => None,
        }
    }
}
