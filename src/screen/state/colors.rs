// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette colour getters and initial colour configuration.

use corvnox_types::Rgb8;

use crate::config::TerminalColors;
use crate::screen::state::Screen;

impl Screen {
    /// Returns the current indexed palette colour for `index`.
    #[must_use]
    pub fn palette_color(&self, index: u8) -> Rgb8 {
        self.palette.color(index)
    }

    /// Replaces the palette defaults used after resets (internal constructor helper).
    pub(crate) fn set_initial_colors(&mut self, colors: TerminalColors) {
        self.palette.set_defaults(colors);
    }

    /// Returns the current default foreground colour (OSC 10).
    #[must_use]
    pub fn default_fg(&self) -> Rgb8 {
        self.palette.fg()
    }

    /// Returns the current default background colour (OSC 11).
    #[must_use]
    pub fn default_bg(&self) -> Rgb8 {
        self.palette.bg()
    }

    /// Returns the current cursor colour (OSC 12).
    #[must_use]
    pub fn cursor_color(&self) -> Rgb8 {
        self.palette.cursor()
    }
}
