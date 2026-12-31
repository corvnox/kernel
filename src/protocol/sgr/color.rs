// SPDX-License-Identifier: GPL-3.0-or-later

//! SGR colon and semicolon colour parameter parsing.

use corvnox_types::{ColorSpec, Rgb8};
use corvnox_vt::Params;

pub(super) fn parse_colon_color(values: &[u32]) -> Option<ColorSpec> {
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

pub(super) fn parse_semicolon_color(params: &Params, index: usize) -> (Option<ColorSpec>, usize) {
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

pub(super) fn index_u8(value: u32) -> u8 {
    u8::try_from(value.min(255)).unwrap_or(0)
}
