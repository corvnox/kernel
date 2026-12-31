// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC colour query and update dispatch.

use alloc::string::String;

use corvnox_types::Rgb8;

use crate::engine::Engine;

use super::parse::{parse_color_spec, parse_decimal_u8};

const MAX_COLOR_ENTRIES: usize = 16;

pub(crate) fn dispatch(engine: &mut Engine, number: u32, payload: &[u8]) {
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
