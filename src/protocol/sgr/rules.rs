// SPDX-License-Identifier: GPL-3.0-or-later

//! SGR simple attribute flags and underline style mapping.

use corvnox_types::{AttrFlags, Attrs, ColorSpec, UnderlineStyle};

use super::color::index_u8;

pub(super) fn apply_simple(attrs: &mut Attrs, code: u32) {
    match code {
        0 => *attrs = Attrs::default(),
        1 => attrs.flags.insert(AttrFlags::BOLD),
        2 => attrs.flags.insert(AttrFlags::DIM),
        3 => attrs.flags.insert(AttrFlags::ITALIC),
        5 | 6 => attrs.flags.insert(AttrFlags::BLINK),
        7 => attrs.flags.insert(AttrFlags::REVERSE),
        8 => attrs.flags.insert(AttrFlags::HIDDEN),
        9 => attrs.flags.insert(AttrFlags::STRIKETHROUGH),
        21 => attrs.underline = UnderlineStyle::Double,
        22 => {
            attrs.flags.remove(AttrFlags::BOLD);
            attrs.flags.remove(AttrFlags::DIM);
        }
        23 => attrs.flags.remove(AttrFlags::ITALIC),
        24 => attrs.underline = UnderlineStyle::None,
        25 => attrs.flags.remove(AttrFlags::BLINK),
        27 => attrs.flags.remove(AttrFlags::REVERSE),
        28 => attrs.flags.remove(AttrFlags::HIDDEN),
        29 => attrs.flags.remove(AttrFlags::STRIKETHROUGH),
        30..=37 => attrs.fg = ColorSpec::Indexed(index_u8(code.saturating_sub(30))),
        39 => attrs.fg = ColorSpec::Default,
        40..=47 => attrs.bg = ColorSpec::Indexed(index_u8(code.saturating_sub(40))),
        49 => attrs.bg = ColorSpec::Default,
        53 => attrs.flags.insert(AttrFlags::OVERLINE),
        55 => attrs.flags.remove(AttrFlags::OVERLINE),
        59 => attrs.underline_color = None,
        90..=97 => attrs.fg = ColorSpec::Indexed(index_u8(code.saturating_sub(82))),
        100..=107 => attrs.bg = ColorSpec::Indexed(index_u8(code.saturating_sub(92))),
        _ => {}
    }
}

pub(super) fn underline_style(value: u32) -> UnderlineStyle {
    match value {
        0 => UnderlineStyle::None,
        1 => UnderlineStyle::Single,
        2 => UnderlineStyle::Double,
        3 => UnderlineStyle::Curly,
        4 => UnderlineStyle::Dotted,
        5 => UnderlineStyle::Dashed,
        _ => UnderlineStyle::Single,
    }
}
