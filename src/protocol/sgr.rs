// SPDX-License-Identifier: GPL-3.0-or-later

//! Select Graphic Rendition (SGR) parsing and attribute updates.

use corvnox_types::{AttrFlags, Attrs, ColorSpec, Rgb8, UnderlineStyle};
use corvnox_vt::Params;

use crate::engine::Engine;

pub(crate) fn apply(engine: &mut Engine, params: &Params) {
    let attrs = &mut engine.screen.attrs;
    let mut index = 0;
    while index < params.len() {
        let Some(values) = params.get(index) else {
            break;
        };
        let code = values.first().copied().unwrap_or(0);
        match code {
            38 | 48 | 58 => {
                let (spec, consumed) = if values.len() > 1 {
                    (parse_colon_color(values), 1)
                } else {
                    parse_semicolon_color(params, index)
                };
                if let Some(spec) = spec {
                    match code {
                        38 => attrs.fg = spec,
                        48 => attrs.bg = spec,
                        58 => attrs.underline_color = Some(spec),
                        _ => {}
                    }
                }
                index = index.saturating_add(consumed.max(1));
            }
            4 => {
                attrs.underline = underline_style(values.get(1).copied().unwrap_or(1));
                index = index.saturating_add(1);
            }
            _ => {
                apply_simple(attrs, code);
                index = index.saturating_add(1);
            }
        }
    }
}

fn apply_simple(attrs: &mut Attrs, code: u32) {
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

fn underline_style(value: u32) -> UnderlineStyle {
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

fn parse_colon_color(values: &[u32]) -> Option<ColorSpec> {
    let mode = *values.get(1)?;
    match mode {
        5 => values
            .get(2)
            .map(|value| ColorSpec::Indexed(index_u8(*value))),
        2 => {
            if values.len() >= 6 {
                Some(rgb_at(values, 3, 4, 5))
            } else if values.len() >= 5 {
                Some(rgb_at(values, 2, 3, 4))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_semicolon_color(params: &Params, index: usize) -> (Option<ColorSpec>, usize) {
    let mode = params.value(index.saturating_add(1), 0);
    match mode {
        5 => {
            let value = params.value(index.saturating_add(2), 0);
            (Some(ColorSpec::Indexed(index_u8(value))), 3)
        }
        2 => {
            let r = params.value(index.saturating_add(2), 0);
            let g = params.value(index.saturating_add(3), 0);
            let b = params.value(index.saturating_add(4), 0);
            (
                Some(ColorSpec::Rgb(Rgb8::new(
                    channel(r),
                    channel(g),
                    channel(b),
                ))),
                5,
            )
        }
        _ => (None, 1),
    }
}

fn rgb_at(values: &[u32], r: usize, g: usize, b: usize) -> ColorSpec {
    let red = values.get(r).copied().unwrap_or(0);
    let green = values.get(g).copied().unwrap_or(0);
    let blue = values.get(b).copied().unwrap_or(0);
    ColorSpec::Rgb(Rgb8::new(channel(red), channel(green), channel(blue)))
}

fn channel(value: u32) -> u8 {
    u8::try_from(value.min(255)).unwrap_or(255)
}

fn index_u8(value: u32) -> u8 {
    u8::try_from(value.min(255)).unwrap_or(0)
}
