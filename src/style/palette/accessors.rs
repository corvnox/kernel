// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette colour accessors and resets for special colours.

use corvnox_types::Rgb8;

use super::defaults::{DEFAULT_BG, DEFAULT_CURSOR, DEFAULT_FG};
use super::model::Palette;

impl Palette {
    pub(crate) fn fg(&self) -> Rgb8 {
        self.fg
    }

    pub(crate) fn bg(&self) -> Rgb8 {
        self.bg
    }

    pub(crate) fn cursor(&self) -> Rgb8 {
        self.cursor
    }

    pub(crate) fn set_fg(&mut self, color: Rgb8) {
        self.fg = color;
    }

    pub(crate) fn set_bg(&mut self, color: Rgb8) {
        self.bg = color;
    }

    pub(crate) fn set_cursor(&mut self, color: Rgb8) {
        self.cursor = color;
    }

    pub(crate) fn reset_fg(&mut self) {
        self.fg = self.defaults.foreground.unwrap_or(DEFAULT_FG);
    }

    pub(crate) fn reset_bg(&mut self) {
        self.bg = self.defaults.background.unwrap_or(DEFAULT_BG);
    }

    pub(crate) fn reset_cursor(&mut self) {
        self.cursor = self.defaults.cursor.unwrap_or(DEFAULT_CURSOR);
    }
}
