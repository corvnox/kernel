// SPDX-License-Identifier: GPL-3.0-or-later

//! Rectangle checksum computation for DECRQCRA.

use alloc::format;
use corvnox_vt::Params;

use crate::engine::Engine;
use crate::screen::{Cell, CellWidth, Screen};

use super::weight::{attribute_weight, extended};

pub(crate) fn dispatch(engine: &mut Engine, params: &Params) {
    let raw_id = params.value(0, 0);
    let id = u16::try_from(raw_id).unwrap_or(u16::MAX);
    let sum = checksum(&engine.screen, params);
    let value = 0u16.wrapping_sub(sum);
    let reply = format!("\x1bP{id}!~{value:04X}\x1b\\").into_bytes();
    engine.push_reply(reply);
}

fn checksum(screen: &Screen, params: &Params) -> u16 {
    let rows = screen.grid.rows;
    let cols = screen.grid.cols;
    if rows == 0 || cols == 0 {
        return 0;
    }
    let origin = screen.modes.origin_mode;
    let top_margin = if origin { screen.grid.scroll_top } else { 0 };
    let left_margin = if origin { screen.grid.left_margin } else { 0 };
    let top = limit(params.value(2, 0), 1, top_margin, rows);
    let bottom = limit(params.value(4, 0), rows, top_margin, rows);
    let left = limit(params.value(3, 0), 1, left_margin, cols);
    let right = limit(params.value(5, 0), cols, left_margin, cols);
    if top > bottom || left > right {
        return 0;
    }
    sum_rectangle(
        screen,
        top.saturating_sub(1),
        left.saturating_sub(1),
        bottom.saturating_sub(1),
        right.saturating_sub(1),
    )
}

fn limit(value: u32, default: usize, margin: usize, max: usize) -> usize {
    let base = if value == 0 {
        default
    } else {
        usize::try_from(value).unwrap_or(usize::MAX)
    };
    base.saturating_add(margin).min(max).max(1)
}

fn sum_rectangle(screen: &Screen, top: usize, left: usize, bottom: usize, right: usize) -> u16 {
    let mut sum = 0u16;
    let mut first = true;
    for row in top..=bottom {
        for col in left..=right {
            let Some(cell) = screen.grid.cell(row, col) else {
                continue;
            };
            let Some(base) = base_value(screen, cell) else {
                continue;
            };
            let attrs = cell.attrs();
            let value = base.wrapping_add(attribute_weight(attrs));
            if first || value != u16::from(b' ') || extended(attrs) {
                sum = sum.wrapping_add(value);
            }
            first = false;
        }
        first = false;
    }
    sum
}

fn base_value(screen: &Screen, cell: &Cell) -> Option<u16> {
    if cell.width() == CellWidth::Continuation {
        return Some(0x1B);
    }
    let id = cell.cluster_id()?;
    let Some(cluster) = screen.clusters.get(id) else {
        return Some(0x1B);
    };
    let Some(ch) = cluster.text().chars().next() else {
        return Some(0x1B);
    };
    Some(dec_value(ch))
}

fn dec_value(ch: char) -> u16 {
    let cp = ch as u32;
    match cp {
        0x7F | 0xFF => 0,
        0x20..=0x7E | 0x80..=0x9F | 0xA1..=0xFE => u16::try_from(cp & 0x7F).unwrap_or(0x1B),
        _ => 0x1B,
    }
}
