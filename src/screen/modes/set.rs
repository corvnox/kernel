// SPDX-License-Identifier: GPL-3.0-or-later

//! Mode mutation operations (set/reset, save/restore, soft reset).

use crate::screen::modes::model::{Modes, MouseMode};

impl Modes {
    pub(crate) fn set_ansi(&mut self, mode: u32, enabled: bool) -> bool {
        match mode {
            4 => self.insert_mode = enabled,
            20 => self.newline_mode = enabled,
            _ => return false,
        }
        true
    }

    pub(crate) fn set_private(&mut self, mode: u32, enabled: bool) -> bool {
        match mode {
            1 => self.application_cursor_keys = enabled,
            6 => self.origin_mode = enabled,
            7 => self.auto_wrap = enabled,
            12 => self.cursor_blink = enabled,
            25 => self.cursor_visible = enabled,
            69 => self.left_right_margin = enabled,
            9 => self.set_mouse_mode(enabled, MouseMode::X10),
            1000 => self.set_mouse_mode(enabled, MouseMode::Normal),
            1002 => self.set_mouse_mode(enabled, MouseMode::ButtonEvent),
            1003 => self.set_mouse_mode(enabled, MouseMode::AnyEvent),
            1004 => self.focus_events = enabled,
            1005 => self.mouse_utf8 = enabled,
            1006 => self.mouse_sgr = enabled,
            1015 => self.mouse_urxvt = enabled,
            1016 => self.mouse_pixel = enabled,
            2004 => self.bracketed_paste = enabled,
            2026 => self.sync_output = enabled,
            2027 => self.grapheme_clustering = enabled,
            _ => return false,
        }
        true
    }

    fn set_mouse_mode(&mut self, enabled: bool, mode: MouseMode) {
        if enabled {
            self.mouse_mode = mode;
        } else if self.mouse_mode == mode {
            self.mouse_mode = MouseMode::Off;
        }
    }

    pub(crate) fn save_private(&mut self, mode: u32) {
        if self.saved.len() >= 64 {
            return;
        }
        if let Some(state) = self.private_state(mode) {
            self.saved.insert(mode, state);
        }
    }

    pub(crate) fn restore_private(&mut self, mode: u32) {
        if let Some(&state) = self.saved.get(&mode) {
            let _ = self.set_private(mode, state);
        }
    }

    pub(crate) fn soft_reset(&mut self) {
        self.application_cursor_keys = false;
        self.application_keypad = false;
        self.origin_mode = false;
        self.auto_wrap = true;
        self.insert_mode = false;
        self.newline_mode = false;
        self.cursor_visible = true;
        self.cursor_blink = false;
        self.cursor_style = 0;
        self.focus_events = false;
        self.bracketed_paste = false;
        self.sync_output = false;
        self.grapheme_clustering = false;
        self.left_right_margin = false;
        self.mouse_mode = MouseMode::Off;
        self.mouse_utf8 = false;
        self.mouse_sgr = false;
        self.mouse_urxvt = false;
        self.mouse_pixel = false;
        self.saved.clear();
    }
}
