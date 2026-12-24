// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 4/10/11/12/104/110/111/112 colour handling.

use alloc::string::String;

use corvnox_types::Rgb8;

use crate::engine::Engine;

const MAX_COLOR_ENTRIES: usize = 16;

pub(super) fn dispatch(engine: &mut Engine, number: u32, payload: &[u8]) {
    match number {
        4 => handle_indexed(engine, payload),
        10..=12 => handle_special(engine, number, payload),
        104 => handle_reset_indexed(engine, payload),
        105 => {}
        110 => engine.screen.palette.reset_fg(),
        111 => engine.screen.palette.reset_bg(),
        112 => engine.screen.palette.reset_cursor(),
        _ => {}
    }
}

fn handle_indexed(engine: &mut Engine, payload: &[u8]) {
    let mut fields = payload.split(|byte| *byte == b';');
    let mut processed = 0;
    while let Some(index_bytes) = fields.next() {
        let Some(spec) = fields.next() else {
            break;
        };
        if processed >= MAX_COLOR_ENTRIES {
            break;
        }
        processed += 1;
        let Some(index) = parse_decimal_u8(index_bytes) else {
            continue;
        };
        if spec == b"?" {
            let color = engine.screen.palette.color(index);
            let reply = color_reply(4, Some(index), color);
            engine.push_reply(reply.into_bytes());
        } else if let Some(color) = parse_color_spec(spec) {
            engine.screen.palette.set_index(index, color);
        }
    }
}

fn handle_special(engine: &mut Engine, number: u32, payload: &[u8]) {
    if payload == b"?" {
        let color = match number {
            10 => engine.screen.palette.fg(),
            11 => engine.screen.palette.bg(),
            _ => engine.screen.palette.cursor(),
        };
        let reply = color_reply(number, None, color);
        engine.push_reply(reply.into_bytes());
        return;
    }
    let Some(color) = parse_color_spec(payload) else {
        return;
    };
    match number {
        10 => engine.screen.palette.set_fg(color),
        11 => engine.screen.palette.set_bg(color),
        12 => engine.screen.palette.set_cursor(color),
        _ => {}
    }
}

fn handle_reset_indexed(engine: &mut Engine, payload: &[u8]) {
    if payload.is_empty() {
        engine.screen.palette.reset_all_indexed();
        return;
    }
    for index_bytes in payload.split(|byte| *byte == b';').take(MAX_COLOR_ENTRIES) {
        if let Some(index) = parse_decimal_u8(index_bytes) {
            engine.screen.palette.reset_index(index);
        }
    }
}

fn color_reply(number: u32, index: Option<u8>, color: Rgb8) -> String {
    let r = u32::from(color.r) * 0x101;
    let g = u32::from(color.g) * 0x101;
    let b = u32::from(color.b) * 0x101;
    match index {
        Some(index) => alloc::format!("\x1b]{number};{index};rgb:{r:04x}/{g:04x}/{b:04x}\x1b\\"),
        None => alloc::format!("\x1b]{number};rgb:{r:04x}/{g:04x}/{b:04x}\x1b\\"),
    }
}

fn parse_decimal_u8(bytes: &[u8]) -> Option<u8> {
    core::str::from_utf8(bytes).ok()?.parse::<u8>().ok()
}

fn parse_color_spec(bytes: &[u8]) -> Option<Rgb8> {
    if let Some(hex) = bytes.strip_prefix(b"#") {
        if hex.len() == 6 {
            let r = parse_hex_pair(hex.get(0..2)?)?;
            let g = parse_hex_pair(hex.get(2..4)?)?;
            let b = parse_hex_pair(hex.get(4..6)?)?;
            return Some(Rgb8::new(r, g, b));
        }
        return None;
    }
    let rest = bytes.strip_prefix(b"rgb:")?;
    let mut parts = rest.split(|byte| *byte == b'/');
    let r = parse_hex_component(parts.next()?)?;
    let g = parse_hex_component(parts.next()?)?;
    let b = parse_hex_component(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some(Rgb8::new(r, g, b))
}

fn parse_hex_pair(bytes: &[u8]) -> Option<u8> {
    let high = hex_digit(*bytes.first()?)?;
    let low = hex_digit(*bytes.get(1)?)?;
    u8::try_from(high * 16 + low).ok()
}

fn parse_hex_component(bytes: &[u8]) -> Option<u8> {
    if bytes.is_empty() || bytes.len() > 4 {
        return None;
    }
    let mut value = 0_u32;
    for byte in bytes {
        value = value.checked_mul(16)?.checked_add(hex_digit(*byte)?)?;
    }
    let digits = u32::try_from(bytes.len()).ok()?;
    let max = (1_u32 << (4 * digits)).saturating_sub(1);
    let scaled = value.saturating_mul(255).saturating_add(max / 2) / max;
    u8::try_from(scaled.min(255)).ok()
}

fn hex_digit(byte: u8) -> Option<u32> {
    match byte {
        b'0'..=b'9' => Some(u32::from(byte - b'0')),
        b'a'..=b'f' => Some(u32::from(byte - b'a') + 10),
        b'A'..=b'F' => Some(u32::from(byte - b'A') + 10),
        _ => None,
    }
}
