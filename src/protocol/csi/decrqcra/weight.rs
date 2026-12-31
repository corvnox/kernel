// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQCRA attribute weights.

use corvnox_types::{AttrFlags, Attrs, UnderlineStyle};

pub(super) fn attribute_weight(attrs: Attrs) -> u16 {
    let mut weight = 0u16;
    if attrs.flags.contains(AttrFlags::HIDDEN) {
        weight = weight.wrapping_add(0x08);
    }
    if attrs.underline != UnderlineStyle::None {
        weight = weight.wrapping_add(0x10);
    }
    if attrs.flags.contains(AttrFlags::REVERSE) {
        weight = weight.wrapping_add(0x20);
    }
    if attrs.flags.contains(AttrFlags::BLINK) {
        weight = weight.wrapping_add(0x40);
    }
    if attrs.flags.contains(AttrFlags::BOLD) {
        weight = weight.wrapping_add(0x80);
    }
    weight
}

pub(super) fn extended(attrs: Attrs) -> bool {
    attrs.flags.contains(AttrFlags::DIM)
        || attrs.flags.contains(AttrFlags::ITALIC)
        || attrs.flags.contains(AttrFlags::STRIKETHROUGH)
        || attrs.underline == UnderlineStyle::Double
}
