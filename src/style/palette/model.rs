// SPDX-License-Identifier: GPL-3.0-or-later

//! Mutable palette model and resets.

use corvnox_types::Rgb8;

use crate::config::TerminalColors;

use super::defaults::{DEFAULT_BG, DEFAULT_CURSOR, DEFAULT_FG, configured_indexed};

/// Mutable palette state for one screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Palette {
    indexed: [Rgb8; 256],
    pub(super) fg: Rgb8,
    pub(super) bg: Rgb8,
    pub(super) cursor: Rgb8,
    pub(super) defaults: TerminalColors,
}

impl Default for Palette {
    fn default() -> Self {
        let mut palette = Self {
            indexed: [Rgb8::default(); 256],
            fg: DEFAULT_FG,
            bg: DEFAULT_BG,
            cursor: DEFAULT_CURSOR,
            defaults: TerminalColors::default(),
        };
        palette.reset_all_indexed();
        palette
    }
}

impl Palette {
    pub(crate) fn set_defaults(&mut self, colors: TerminalColors) {
        self.defaults = colors;
        self.reset_all_indexed();
        self.reset_fg();
        self.reset_bg();
        self.reset_cursor();
    }

    pub(crate) fn reset(&mut self) {
        self.reset_all_indexed();
        self.reset_fg();
        self.reset_bg();
        self.reset_cursor();
    }

    pub(crate) fn color(&self, index: u8) -> Rgb8 {
        self.indexed
            .get(usize::from(index))
            .copied()
            .unwrap_or_default()
    }

    pub(crate) fn set_index(&mut self, index: u8, color: Rgb8) {
        if let Some(slot) = self.indexed.get_mut(usize::from(index)) {
            *slot = color;
        }
    }

    pub(crate) fn reset_index(&mut self, index: u8) {
        let default = configured_indexed(&self.defaults.ansi, index);
        self.set_index(index, default);
    }

    pub(crate) fn reset_all_indexed(&mut self) {
        for (index, slot) in self.indexed.iter_mut().enumerate() {
            let Ok(index) = u8::try_from(index) else {
                continue;
            };
            *slot = configured_indexed(&self.defaults.ansi, index);
        }
    }
}
