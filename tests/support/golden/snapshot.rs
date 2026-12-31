// SPDX-License-Identifier: GPL-3.0-or-later

//! Comparable terminal state snapshot capture.

use corvnox_kernel::{CoreEvent, Terminal};
use corvnox_types::CellPos;

use super::modes::ModeSnapshot;

/// Complete comparable terminal state; queues are drained into the snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub cols: usize,
    pub rows: usize,
    pub lines: Vec<String>,
    pub cursor: CellPos,
    pub modes: ModeSnapshot,
    pub wrapped: Vec<bool>,
    pub scrollback_len: usize,
    pub events: Vec<CoreEvent>,
    pub replies: Vec<Vec<u8>>,
}

/// Captures screen/modes/scrollback plus and drains events and replies.
pub fn snapshot(terminal: &mut Terminal) -> Snapshot {
    let (cols, rows, lines, cursor, modes, wrapped, scrollback_len) = {
        let screen = terminal.screen();
        let size = screen.size();
        let lines = (0..size.rows)
            .map(|row| screen.row_text(row).trim_end().to_string())
            .collect();
        let wrapped = (0..size.rows).map(|row| screen.row_wrapped(row)).collect();
        (
            size.cols,
            size.rows,
            lines,
            screen.cursor(),
            ModeSnapshot::from(terminal.modes()),
            wrapped,
            screen.scrollback_len(),
        )
    };
    Snapshot {
        cols,
        rows,
        lines,
        cursor,
        modes,
        wrapped,
        scrollback_len,
        events: terminal.take_events(),
        replies: terminal.take_replies(),
    }
}
