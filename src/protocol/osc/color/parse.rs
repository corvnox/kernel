// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC colour-spec parsing (`#rrggbb` and `rgb:...`).

use corvnox_types::Rgb8;

pub(super) fn parse_decimal_u8(bytes: &[u8]) -> Option<u8> {
    core::str::from_utf8(bytes).ok()?.parse::<u8>().ok()
}

pub(super) fn parse_color_spec(bytes: &[u8]) -> Option<Rgb8> {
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
