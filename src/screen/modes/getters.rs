// SPDX-License-Identifier: GPL-3.0-or-later

//! Public mode accessors.

use crate::screen::modes::model::{Modes, MouseMode};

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
    /// Returns focus-event reporting (`?1004`).
    #[must_use]
    pub fn focus_events(&self) -> bool {
        self.focus_events
    }
    /// Returns bracketed-paste mode (`?2004`).
    #[must_use]
    pub fn bracketed_paste(&self) -> bool {
        self.bracketed_paste
    }
    /// Returns synchronized-output mode (`?2026`).
    #[must_use]
    pub fn sync_output(&self) -> bool {
        self.sync_output
    }
    /// Returns grapheme-clustering mode (`?2027`).
    #[must_use]
    pub fn grapheme_clustering(&self) -> bool {
        self.grapheme_clustering
    }
    /// Returns the active mouse tracking mode.
    #[must_use]
    pub fn mouse_mode(&self) -> MouseMode {
        self.mouse_mode
    }
    /// Returns SGR mouse extension state (`?1006`).
    #[must_use]
    pub fn mouse_sgr(&self) -> bool {
        self.mouse_sgr
    }
    /// Returns UTF-8 mouse coordinates state (`?1005`).
    #[must_use]
    pub fn mouse_utf8(&self) -> bool {
        self.mouse_utf8
    }
    /// Returns urxvt mouse state (`?1015`).
    #[must_use]
    pub fn mouse_urxvt(&self) -> bool {
        self.mouse_urxvt
    }
    /// Returns pixel mouse state (`?1016`).
    #[must_use]
    pub fn mouse_pixel(&self) -> bool {
        self.mouse_pixel
    }
    /// Returns left/right margin mode (`?69`).
    #[must_use]
    pub fn left_right_margin(&self) -> bool {
        self.left_right_margin
    }
}
