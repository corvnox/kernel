// SPDX-License-Identifier: GPL-3.0-or-later

//! Canonical SGR serialization used by DECRQSS `m` replies.

use alloc::format;
use alloc::string::String;

use corvnox_types::{AttrFlags, Attrs, ColorSpec, UnderlineStyle};

pub(crate) fn serialize(attrs: &Attrs) -> String {
    if *attrs == Attrs::default() {
        return String::from("0");
    }
    let mut out = String::new();
    if attrs.flags.contains(AttrFlags::BOLD) {
        push_param(&mut out, "1");
    }
    if attrs.flags.contains(AttrFlags::DIM) {
        push_param(&mut out, "2");
    }
    if attrs.flags.contains(AttrFlags::ITALIC) {
        push_param(&mut out, "3");
    }
    if attrs.underline != UnderlineStyle::None {
        push_param(&mut out, underline_code(attrs.underline));
    }
    if attrs.flags.contains(AttrFlags::BLINK) {
        push_param(&mut out, "5");
    }
    if attrs.flags.contains(AttrFlags::REVERSE) {
        push_param(&mut out, "7");
    }
    if attrs.flags.contains(AttrFlags::HIDDEN) {
        push_param(&mut out, "8");
    }
    if attrs.flags.contains(AttrFlags::STRIKETHROUGH) {
        push_param(&mut out, "9");
    }
    if attrs.flags.contains(AttrFlags::OVERLINE) {
        push_param(&mut out, "53");
    }
    push_color(&mut out, attrs.fg, 30, 90, 38);
    push_color(&mut out, attrs.bg, 40, 100, 48);
    if let Some(color) = attrs.underline_color {
        push_underline_color(&mut out, color);
    }
    if out.is_empty() {
        out.push('0');
    }
    out
}

fn push_param(out: &mut String, value: &str) {
    if !out.is_empty() {
        out.push(';');
    }
    out.push_str(value);
}

fn underline_code(style: UnderlineStyle) -> &'static str {
    match style {
        UnderlineStyle::None => "",
        UnderlineStyle::Single => "4:1",
        UnderlineStyle::Double => "4:2",
        UnderlineStyle::Curly => "4:3",
        UnderlineStyle::Dotted => "4:4",
        UnderlineStyle::Dashed => "4:5",
    }
}

fn push_color(out: &mut String, color: ColorSpec, normal: u16, bright: u16, extended: u16) {
    match color {
        ColorSpec::Default => {}
        ColorSpec::Indexed(index) if index < 8 => {
            let code = normal + u16::from(index);
            push_param(out, &format!("{code}"));
        }
        ColorSpec::Indexed(index) if index < 16 => {
            let code = bright + u16::from(index.saturating_sub(8));
            push_param(out, &format!("{code}"));
        }
        ColorSpec::Indexed(index) => {
            push_param(out, &format!("{extended}:5:{index}"));
        }
        ColorSpec::Rgb(rgb) => {
            push_param(out, &format!("{extended}:2::{}:{}:{}", rgb.r, rgb.g, rgb.b));
        }
    }
}

fn push_underline_color(out: &mut String, color: ColorSpec) {
    match color {
        ColorSpec::Default => {}
        ColorSpec::Indexed(index) => push_param(out, &format!("58:5:{index}")),
        ColorSpec::Rgb(rgb) => {
            push_param(out, &format!("58:2::{}:{}:{}", rgb.r, rgb.g, rgb.b));
        }
    }
}
