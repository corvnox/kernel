// SPDX-License-Identifier: GPL-3.0-or-later

//! Input-tracking and reporting mode accessors.

use crate::screen::modes::model::{Modes, MouseMode};

impl Modes {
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
}
