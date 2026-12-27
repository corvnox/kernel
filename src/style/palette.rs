// SPDX-License-Identifier: GPL-3.0-or-later

//! Default 256-colour palette and dynamic special colours (OSC 4/10/11/12).

use corvnox_types::Rgb8;

const ANSI: [Rgb8; 16] = [
    Rgb8::new(0x00, 0x00, 0x00),
    Rgb8::new(0xcd, 0x00, 0x00),
    Rgb8::new(0x00, 0xcd, 0x00),
    Rgb8::new(0xcd, 0xcd, 0x00),
    Rgb8::new(0x00, 0x00, 0xee),
    Rgb8::new(0xcd, 0x00, 0xcd),
    Rgb8::new(0x00, 0xcd, 0xcd),
    Rgb8::new(0xe5, 0xe5, 0xe5),
    Rgb8::new(0x7f, 0x7f, 0x7f),
    Rgb8::new(0xff, 0x00, 0x00),
    Rgb8::new(0x00, 0xff, 0x00),
    Rgb8::new(0xff, 0xff, 0x00),
    Rgb8::new(0x5c, 0x5c, 0xff),
    Rgb8::new(0xff, 0x00, 0xff),
    Rgb8::new(0x00, 0xff, 0xff),
    Rgb8::new(0xff, 0xff, 0xff),
];

const DEFAULT_FG: Rgb8 = Rgb8::new(0xd0, 0xd0, 0xd0);
const DEFAULT_BG: Rgb8 = Rgb8::new(0x00, 0x00, 0x00);
const DEFAULT_CURSOR: Rgb8 = Rgb8::new(0xff, 0xff, 0xff);
const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// Mutable palette state for one screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Palette {
    indexed: [Rgb8; 256],
    fg: Rgb8,
    bg: Rgb8,
    cursor: Rgb8,
    defaults: crate::config::TerminalColors,
}

impl Default for Palette {
    fn default() -> Self {
        let mut palette = Self {
            indexed: [Rgb8::default(); 256],
            fg: DEFAULT_FG,
            bg: DEFAULT_BG,
            cursor: DEFAULT_CURSOR,
            defaults: crate::config::TerminalColors::default(),
        };
        palette.reset_all_indexed();
        palette
    }
}

impl Palette {
    pub(crate) fn set_defaults(&mut self, colors: crate::config::TerminalColors) {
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

fn configured_indexed(ansi: &[Option<Rgb8>; 16], index: u8) -> Rgb8 {
    ansi.get(usize::from(index))
        .copied()
        .flatten()
        .unwrap_or_else(|| default_indexed(index))
}

fn default_indexed(index: u8) -> Rgb8 {
    match index {
        0..=15 => ANSI.get(usize::from(index)).copied().unwrap_or_default(),
        16..=231 => {
            let offset = index - 16;
            let r = CUBE_LEVELS
                .get(usize::from(offset / 36) % 6)
                .copied()
                .unwrap_or(0);
            let g = CUBE_LEVELS
                .get(usize::from((offset / 6) % 6))
                .copied()
                .unwrap_or(0);
            let b = CUBE_LEVELS
                .get(usize::from(offset % 6))
                .copied()
                .unwrap_or(0);
            Rgb8::new(r, g, b)
        }
        232..=255 => {
            let gray = 8_u16.saturating_add(10 * u16::from(index - 232));
            let value = u8::try_from(gray.min(255)).unwrap_or(255);
            Rgb8::new(value, value, value)
        }
    }
}

#[cfg(test)]
mod ansi_theme_tests {
    use super::*;
    use crate::config::TerminalColors;

    #[test]
    fn custom_ansi_preserves_other_colors() {
        let custom = Rgb8::new(138, 169, 255);
        let original = Palette::default();
        let mut palette = Palette::default();

        palette.set_defaults(TerminalColors {
            ansi: [Some(custom); 16],
            ..TerminalColors::default()
        });

        for index in 0..16 {
            assert_eq!(palette.color(index), custom);
        }

        for index in 16..=255 {
            assert_eq!(palette.color(index), original.color(index));
        }
    }

    #[test]
    fn configured_ansi_survives_resets() {
        let blue = Rgb8::new(138, 169, 255);
        let temporary = Rgb8::new(255, 0, 0);
        let mut palette = Palette::default();

        palette.set_defaults(TerminalColors {
            ansi: core::array::from_fn(|i| (i == 4).then_some(blue)),
            ..TerminalColors::default()
        });

        palette.set_index(4, temporary);
        palette.reset_index(4);
        assert_eq!(palette.color(4), blue);

        palette.set_index(4, temporary);
        palette.reset_all_indexed();
        assert_eq!(palette.color(4), blue);

        palette.set_index(4, temporary);
        palette.reset();
        assert_eq!(palette.color(4), blue);
    }
}
