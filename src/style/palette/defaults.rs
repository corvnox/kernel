// SPDX-License-Identifier: GPL-3.0-or-later

//! Indexed-colour defaults and xterm cube mapping.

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

pub(super) const DEFAULT_FG: Rgb8 = Rgb8::new(0xd0, 0xd0, 0xd0);
pub(super) const DEFAULT_BG: Rgb8 = Rgb8::new(0x00, 0x00, 0x00);
pub(super) const DEFAULT_CURSOR: Rgb8 = Rgb8::new(0xff, 0xff, 0xff);
const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

pub(super) fn configured_indexed(ansi: &[Option<Rgb8>; 16], index: u8) -> Rgb8 {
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
