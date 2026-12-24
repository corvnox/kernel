// SPDX-License-Identifier: GPL-3.0-or-later

//! DECRQSS (`DCS $ q <setting> ST`) dispatch.

use alloc::format;

use crate::engine::Engine;

use super::sgr;

pub(crate) fn dispatch(engine: &mut Engine, payload: &[u8]) {
    let reply = if payload == b"m" {
        let serialized = sgr::serialize(&engine.screen.attrs);
        format!("\x1bP1$r{serialized}m\x1b\\").into_bytes()
    } else if payload == b"r" {
        let grid = &engine.screen.grid;
        let top = grid.scroll_top.saturating_add(1);
        let bottom = grid.scroll_bottom.saturating_add(1);
        format!("\x1bP1$r{top};{bottom}r\x1b\\").into_bytes()
    } else if payload == b" q" {
        let style = engine.screen.modes.cursor_style();
        format!("\x1bP1$r{style} q\x1b\\").into_bytes()
    } else if payload == b"s" {
        if engine.screen.modes.left_right_margin() {
            let grid = &engine.screen.grid;
            let left = grid.left_margin.saturating_add(1);
            let right = grid.right_margin.saturating_add(1);
            format!("\x1bP1$r{left};{right}s\x1b\\").into_bytes()
        } else {
            b"\x1bP0$r\x1b\\".to_vec()
        }
    } else {
        b"\x1bP0$r\x1b\\".to_vec()
    };
    engine.push_reply(reply);
}
