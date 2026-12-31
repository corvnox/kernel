// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal and graphics-event capture fixtures.

use corvnox_kernel::{CoreEvent, GraphicsEvent, Terminal, TerminalConfig};
use corvnox_types::CellPos;

pub(super) fn term(cols: usize, rows: usize) -> Terminal {
    Terminal::new(TerminalConfig::new(cols, rows))
}

pub(super) fn graphics(terminal: &mut Terminal) -> Vec<GraphicsEvent> {
    terminal
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            CoreEvent::Graphics(graphics) => Some(graphics),
            _ => None,
        })
        .collect()
}

pub(super) fn snapshot(
    terminal: &mut Terminal,
) -> (Vec<String>, CellPos, Vec<CoreEvent>, Vec<Vec<u8>>) {
    let rows = terminal.screen().size().rows;
    let lines = (0..rows)
        .map(|row| terminal.screen().row_text(row))
        .collect();
    let cursor = terminal.screen().cursor();
    let events = terminal.take_events();
    let replies = terminal.take_replies();
    (lines, cursor, events, replies)
}

pub(super) fn bounded_terminal(limit: usize) -> Terminal {
    let mut config = TerminalConfig::new(8, 2);
    config.policy.max_graphics_bytes = limit;
    Terminal::new(config)
}
