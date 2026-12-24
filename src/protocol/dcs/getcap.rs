// SPDX-License-Identifier: GPL-3.0-or-later

//! XTGETTCAP (`DCS + q <hex-name>[;<hex-name>...] ST`) dispatch.

use alloc::vec::Vec;

use crate::engine::Engine;

enum Capability {
    Value(&'static [u8]),
    Boolean,
}

pub(crate) fn dispatch(engine: &mut Engine, payload: &[u8]) {
    let mut pairs = Vec::new();
    let mut valid = !payload.is_empty();
    if valid {
        for segment in payload.split(|byte| *byte == b';') {
            let Some(name) = decode_hex(segment) else {
                valid = false;
                break;
            };
            let Some(capability) = lookup(&name) else {
                valid = false;
                break;
            };
            if !pairs.is_empty() {
                pairs.push(b';');
            }
            pairs.extend_from_slice(segment);
            if let Capability::Value(value) = capability {
                pairs.push(b'=');
                append_hex_upper(&mut pairs, value);
            }
        }
    }

    let mut reply = Vec::new();
    reply.extend_from_slice(if valid { b"\x1bP1+r" } else { b"\x1bP0+r" });
    reply.extend_from_slice(&pairs);
    reply.extend_from_slice(b"\x1b\\");
    engine.push_reply(reply);
}

fn lookup(name: &[u8]) -> Option<Capability> {
    if name == b"TN" || name == b"name" {
        Some(Capability::Value(b"corvnox"))
    } else if name == b"Co" || name == b"colors" {
        Some(Capability::Value(b"256"))
    } else if name == b"RGB" {
        Some(Capability::Value(b"8/8/8"))
    } else if name == b"Tc" {
        Some(Capability::Boolean)
    } else if name == b"Smulx" {
        Some(Capability::Value(b"\\E[4:%p1%dm"))
    } else {
        None
    }
}

fn decode_hex(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.is_empty() || !bytes.len().is_multiple_of(2) {
        return None;
    }
    let mut decoded = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let [high_byte, low_byte] = *pair;
        let high = hex_digit(high_byte)?;
        let low = hex_digit(low_byte)?;
        decoded.push((high << 4) | low);
    }
    Some(decoded)
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn append_hex_upper(out: &mut Vec<u8>, bytes: &[u8]) {
    for &byte in bytes {
        out.push(hex_char(byte >> 4));
        out.push(hex_char(byte & 0x0f));
    }
}

fn hex_char(nibble: u8) -> u8 {
    if nibble < 10 {
        b'0' + nibble
    } else {
        b'A' + (nibble - 10)
    }
}
