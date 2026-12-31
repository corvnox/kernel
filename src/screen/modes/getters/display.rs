// SPDX-License-Identifier: GPL-3.0-or-later

//! Display, cursor, keypad and margin mode accessors.

use crate::screen::modes::model::Modes;

impl Modes {
    /// Returns application-cursor-key mode (`?1`).
    #[must_use]
    pub fn application_cursor_keys(&self) -> bool {
        self.application_cursor_keys
    }
    /// Returns application-keypad mode (`ESC =`).
    #[must_use]
    pub fn application_keypad(&self) -> bool {
        self.application_keypad
    }
    /// Returns origin mode (`?6`).
    #[must_use]
    pub fn origin_mode(&self) -> bool {
        self.origin_mode
    }
    /// Returns autowrap mode (`?7`).
    #[must_use]
    pub fn auto_wrap(&self) -> bool {
        self.auto_wrap
    }
    /// Returns insert mode (`SM 4`).
    #[must_use]
    pub fn insert_mode(&self) -> bool {
        self.insert_mode
    }
    /// Returns newline mode (`SM 20`).
    #[must_use]
    pub fn newline_mode(&self) -> bool {
        self.newline_mode
    }
    /// Returns cursor visibility (`?25`).
    #[must_use]
    pub fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }
    /// Returns cursor blink mode (`?12`).
    #[must_use]
    pub fn cursor_blink(&self) -> bool {
        self.cursor_blink
    }
    /// Returns the DECSCUSR cursor style value (0..=6).
    #[must_use]
    pub fn cursor_style(&self) -> u8 {
        self.cursor_style
    }
    /// Returns left/right margin mode (`?69`).
    #[must_use]
    pub fn left_right_margin(&self) -> bool {
        self.left_right_margin
    }
}
